//! loader — Summoner's Rift 맵 엔진(core-N.dll)을 「템플릿 공유 + 쓰기 시 복사(COW) 뷰」로 올리는 수동 로더 (2026-12-02).
//!
//! 배경(실측 · mods_report `_외부모드_summoners_rift_0.7.4.md` §3u·§3v): 엔진 = 코드 0.23MB + 전역 `.data` 22MB.
//! 원작은 세계마다 dll 파일을 복사해 LoadLibrary 하므로 22MB 가 사본마다 따로 잡힌다(167개 = 3.7GB).
//! 사본끼리 내용은 97.7% 가 처음 파일 그대로라, 한 번 만든 템플릿을 공유하고 쓴 페이지만 사본별로 갖게 하면 실제 메모리가 크게 준다.
//!
//! 전제(엔진 구조 확인 2026-12-02): 진입점 없음(Entry=0) · 가져오기 없음 · TLS 없음 · 재배치 187개 전부 `.rdata`(8쪽) ·
//! `.data` 에 재배치 없음 → `.data` 는 어느 주소에 올려도 처음 내용이 같다 → 통째로 공유 가능.
//! 한계: COW 뷰는 커밋(가상 할당 한도)을 뷰 크기만큼 미리 잡는다 → 「커밋」 은 그대로, 「실제 메모리(작업 집합)」 만 준다.
#![allow(dead_code)]
use std::collections::HashMap;

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileMappingW(file: isize, attr: *const u8, protect: u32, size_hi: u32, size_lo: u32, name: *const u16) -> isize;
    fn MapViewOfFileEx(map: isize, access: u32, off_hi: u32, off_lo: u32, size: usize, base: *mut u8) -> *mut u8;
    fn MapViewOfFile(map: isize, access: u32, off_hi: u32, off_lo: u32, size: usize) -> *mut u8;
    fn UnmapViewOfFile(base: *const u8) -> i32;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(proc_: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
    fn CloseHandle(h: isize) -> i32;
    fn GetLastError() -> u32;
}
#[link(name = "ntdll")]
extern "system" {
    fn RtlAddFunctionTable(table: *const u8, count: u32, base: u64) -> u8;
    fn RtlDeleteFunctionTable(table: *const u8) -> u8;
}

const PAGE_READONLY: u32 = 0x02;
const PAGE_WRITECOPY: u32 = 0x08;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const FILE_MAP_COPY: u32 = 0x01;
const FILE_MAP_WRITE: u32 = 0x02;
const FILE_MAP_EXECUTE: u32 = 0x20;

#[derive(Clone, Debug)]
pub struct Sec { pub name: String, pub va: usize, pub vsize: usize, pub chars: u32 }

/// 한 번 만드는 템플릿(페이지파일 공유 섹션에 엔진 이미지를 펼쳐 둔 것).
pub struct Template {
    pub map: isize,
    pub image_size: usize,
    pub image_base: u64,
    pub header_size: usize,
    pub secs: Vec<Sec>,
    pub relocs: Vec<u32>,           // DIR64 재배치 RVA
    pub exports: HashMap<String, u32>,
    pub pdata: (u32, u32),          // (RVA, 항목 수)
    pub file_hash: u64,
    pub file_len: usize,
}
unsafe impl Send for Template {}
unsafe impl Sync for Template {}

pub fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for c in b.chunks(8) {
        let mut w = [0u8; 8]; w[..c.len()].copy_from_slice(c);
        h = (h.rotate_left(5) ^ u64::from_le_bytes(w)).wrapping_mul(0x517cc1b727220a95);
    }
    h ^ b.len() as u64
}
fn u16at(b: &[u8], o: usize) -> Option<u16> { b.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]])) }
fn u32at(b: &[u8], o: usize) -> Option<u32> { b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])) }
fn u64at(b: &[u8], o: usize) -> Option<u64> { b.get(o..o + 8).map(|x| u64::from_le_bytes(x.try_into().unwrap_or([0; 8]))) }

/// 파일(바이트)로 템플릿을 만든다. 엔진 구조가 전제(가져오기·TLS 없음, x64)와 다르면 Err → 호출자는 원래 LoadLibrary 로 돌아간다.
pub fn build(file: &[u8]) -> Result<Template, String> {
    let pe = u32at(file, 0x3c).ok_or("e_lfanew")? as usize;
    if file.get(pe..pe + 4) != Some(b"PE\0\0") { return Err("PE 서명 아님".into()); }
    if u16at(file, pe + 4) != Some(0x8664) { return Err("x64 아님".into()); }
    let nsec = u16at(file, pe + 6).ok_or("nsec")? as usize;
    let opt_size = u16at(file, pe + 20).ok_or("opt")? as usize;
    let opt = pe + 24;
    if u16at(file, opt) != Some(0x20b) { return Err("PE32+ 아님".into()); }
    let entry = u32at(file, opt + 16).ok_or("entry")?;
    let image_base = u64at(file, opt + 24).ok_or("base")?;
    let image_size = u32at(file, opt + 56).ok_or("size")? as usize;
    let header_size = u32at(file, opt + 60).ok_or("hdr")? as usize;
    let dd = |i: usize| -> (u32, u32) { (u32at(file, opt + 112 + i * 8).unwrap_or(0), u32at(file, opt + 112 + i * 8 + 4).unwrap_or(0)) };
    if entry != 0 { return Err(format!("진입점 있음 {:x}", entry)); }
    if dd(1).1 != 0 { return Err("가져오기 있음".into()); }
    if dd(9).1 != 0 { return Err("TLS 있음".into()); }
    if dd(13).1 != 0 { return Err("지연 가져오기 있음".into()); }
    let mut secs = Vec::new();
    let mut raw: Vec<(usize, usize, usize)> = Vec::new(); // (va, file off, raw size)
    for s in 0..nsec {
        let o = opt + opt_size + s * 40;
        let name = String::from_utf8_lossy(file.get(o..o + 8).ok_or("sec")?).trim_end_matches('\0').to_string();
        let vsize = u32at(file, o + 8).ok_or("vs")? as usize; let va = u32at(file, o + 12).ok_or("va")? as usize;
        let rsz = u32at(file, o + 16).ok_or("rs")? as usize; let rptr = u32at(file, o + 20).ok_or("rp")? as usize;
        let chars = u32at(file, o + 36).ok_or("ch")?;
        if va + vsize.max(rsz) > image_size { return Err("섹션이 이미지 밖".into()); }
        if rsz != 0 && rptr + rsz > file.len() { return Err("섹션이 파일 밖".into()); }
        secs.push(Sec { name, va, vsize, chars });
        raw.push((va, rptr, rsz));
    }
    // 재배치(DIR64 만 허용)
    let (rrva, rsize) = dd(5);
    let rva_to_off = |rva: usize| -> Option<usize> {
        raw.iter().find(|(va, _, rs)| rva >= *va && rva < *va + *rs).map(|(va, off, _)| off + rva - va)
    };
    let mut relocs = Vec::new();
    if rsize != 0 {
        let mut p = rva_to_off(rrva as usize).ok_or("reloc off")?;
        let end = p + rsize as usize;
        while p + 8 <= end {
            let page = u32at(file, p).ok_or("rp")?; let bsz = u32at(file, p + 4).ok_or("rb")? as usize;
            if bsz < 8 { break; }
            for k in 0..(bsz - 8) / 2 {
                let e = u16at(file, p + 8 + k * 2).ok_or("re")?;
                match e >> 12 { 0 => {}, 10 => relocs.push(page + (e & 0xfff) as u32), t => return Err(format!("재배치 형식 {}", t)) }
            }
            p += bsz;
        }
    }
    // 내보내기
    let mut exports = HashMap::new();
    let (erva, esize) = dd(0);
    if esize != 0 {
        let e = rva_to_off(erva as usize).ok_or("exp off")?;
        let nnames = u32at(file, e + 24).ok_or("en")? as usize;
        let funcs = rva_to_off(u32at(file, e + 28).ok_or("ef")? as usize).ok_or("ef off")?;
        let names = rva_to_off(u32at(file, e + 32).ok_or("enm")? as usize).ok_or("enm off")?;
        let ords = rva_to_off(u32at(file, e + 36).ok_or("eo")? as usize).ok_or("eo off")?;
        for k in 0..nnames {
            let nrva = u32at(file, names + k * 4).ok_or("nr")? as usize;
            let noff = rva_to_off(nrva).ok_or("no")?;
            let len = file[noff..].iter().position(|&c| c == 0).unwrap_or(0);
            let name = String::from_utf8_lossy(&file[noff..noff + len]).to_string();
            let ord = u16at(file, ords + k * 2).ok_or("or")? as usize;
            let frva = u32at(file, funcs + ord * 4).ok_or("fr")?;
            if frva as usize >= erva as usize && (frva as usize) < (erva + esize) as usize { return Err(format!("전달 내보내기 {}", name)); }
            exports.insert(name, frva);
        }
    }
    let (prva, psize) = dd(3);
    // 페이지파일 공유 섹션에 이미지 펼치기
    let map = unsafe { CreateFileMappingW(-1, std::ptr::null(), PAGE_EXECUTE_READWRITE, (image_size as u64 >> 32) as u32, image_size as u32, std::ptr::null()) };
    if map == 0 { return Err(format!("CreateFileMapping 실패 {}", unsafe { GetLastError() })); }
    let v = unsafe { MapViewOfFile(map, FILE_MAP_WRITE, 0, 0, image_size) };
    if v.is_null() { unsafe { CloseHandle(map); } return Err(format!("템플릿 뷰 실패 {}", unsafe { GetLastError() })); }
    unsafe {
        std::ptr::copy_nonoverlapping(file.as_ptr(), v, header_size.min(file.len()));
        for (va, off, rs) in &raw {
            if *rs == 0 { continue; }
            std::ptr::copy_nonoverlapping(file.as_ptr().add(*off), v.add(*va), *rs);
        }
        UnmapViewOfFile(v);
    }
    Ok(Template { map, image_size, image_base, header_size, secs, relocs, exports, pdata: (prva, psize / 12), file_hash: fnv(file), file_len: file.len() })
}

/// 사본 하나 = 템플릿의 COW 뷰. 반환 = 기준 주소(가짜 HMODULE).
pub fn map_view(t: &Template) -> Result<usize, String> {
    unsafe {
        let base = MapViewOfFileEx(t.map, FILE_MAP_COPY | FILE_MAP_EXECUTE, 0, 0, t.image_size, std::ptr::null_mut());
        if base.is_null() { return Err(format!("MapViewOfFileEx 실패 {}", GetLastError())); }
        let b = base as usize;
        let delta = (b as u64).wrapping_sub(t.image_base);
        // 재배치(.rdata 의 64비트 절대 주소) — 쓰는 순간 그 쪽만 사본 고유가 된다(8쪽)
        if delta != 0 {
            for &r in &t.relocs {
                let p = (b + r as usize) as *mut u64;
                let v = std::ptr::read_unaligned(p);
                std::ptr::write_unaligned(p, v.wrapping_add(delta));
            }
        }
        // 보호 속성: 헤더·읽기 전용 = R · 코드 = RX · 쓰기 섹션 = 쓰기 시 복사
        let mut old = 0u32;
        if VirtualProtect(base, t.header_size.max(1), PAGE_READONLY, &mut old) == 0 { let e = GetLastError(); UnmapViewOfFile(base); return Err(format!("헤더 보호 실패 {}", e)); }
        for s in &t.secs {
            let prot = if s.chars & 0x2000_0000 != 0 { PAGE_EXECUTE_READ } else if s.chars & 0x8000_0000 != 0 { PAGE_WRITECOPY } else { PAGE_READONLY };
            if s.vsize == 0 { continue; }
            if VirtualProtect(base.add(s.va), s.vsize, prot, &mut old) == 0 { let e = GetLastError(); UnmapViewOfFile(base); return Err(format!("{} 보호 실패 {}", s.name, e)); }
        }
        FlushInstructionCache(GetCurrentProcess(), base, t.image_size);
        if t.pdata.1 != 0 && RtlAddFunctionTable(base.add(t.pdata.0 as usize), t.pdata.1, b as u64) == 0 {
            UnmapViewOfFile(base); return Err("RtlAddFunctionTable 실패".into());
        }
        Ok(b)
    }
}

// ───────── 예약 자리(placeholder) 방식 — 커밋 줄이기용 (2026-12-02) ─────────
// COW 뷰는 올라가 있는 동안 뷰 크기만큼 커밋을 잡는다. 안 쓰는 뷰는 내리고(주소 자리만 예약해 둔 채) 필요할 때 같은 주소에 다시 올린다.
// VirtualAlloc2/MapViewOfFile3/UnmapViewOfFile2 = Windows 10 1803+ (kernelbase) — 실행 중에 주소를 찾는다.
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetProcAddress(h: usize, name: *const u8) -> usize;
    fn VirtualFree(addr: *mut u8, size: usize, kind: u32) -> i32;
    fn VirtualQuery(addr: *const u8, buf: *mut u8, len: usize) -> usize;
}
type VirtualAlloc2Fn = unsafe extern "system" fn(isize, *mut u8, usize, u32, u32, *mut u8, u32) -> *mut u8;
type MapViewOfFile3Fn = unsafe extern "system" fn(isize, isize, *mut u8, u64, usize, u32, u32, *mut u8, u32) -> *mut u8;
type UnmapViewOfFile2Fn = unsafe extern "system" fn(isize, *mut u8, u32) -> i32;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const MEM_RESERVE_PLACEHOLDER: u32 = 0x40000;
const MEM_REPLACE_PLACEHOLDER: u32 = 0x4000;
const MEM_PRESERVE_PLACEHOLDER: u32 = 0x2;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
const FILE_MAP_READ: u32 = 0x04;

pub struct PhApi { va2: usize, mv3: usize, uv2: usize }
pub fn ph_api() -> Option<PhApi> {
    unsafe {
        let name: Vec<u16> = "kernelbase.dll".encode_utf16().chain(Some(0)).collect();
        let k = GetModuleHandleW(name.as_ptr());
        if k == 0 { return None; }
        let va2 = GetProcAddress(k, b"VirtualAlloc2\0".as_ptr());
        let mv3 = GetProcAddress(k, b"MapViewOfFile3\0".as_ptr());
        let uv2 = GetProcAddress(k, b"UnmapViewOfFile2\0".as_ptr());
        if va2 == 0 || mv3 == 0 || uv2 == 0 { return None; }
        Some(PhApi { va2, mv3, uv2 })
    }
}

/// 비교 기준용 읽기 전용 템플릿 뷰(쓰기 불가 → 커밋을 잡지 않는다)
pub fn map_readonly(t: &Template) -> usize {
    unsafe { MapViewOfFileEx(t.map, FILE_MAP_READ, 0, 0, t.image_size, std::ptr::null_mut()) as usize }
}

/// 예약 자리에 올린 뷰 하나. pdata = 뷰마다 따로 둔 예외표 사본(뷰를 내렸다 올려도 등록을 유지하려고 · 해제 때 쓰는 식별자).
pub struct PhView { pub base: usize, pub pdata: Box<[u8]> }

/// 주소 자리 예약 → 뷰 올리기 → 예외표 등록. (커밋 = 올라가 있는 동안만)
pub fn ph_create(t: &Template, api: &PhApi, file_pdata: &[u8]) -> Result<PhView, String> {
    unsafe {
        let va2: VirtualAlloc2Fn = std::mem::transmute(api.va2);
        let base = va2(-1, std::ptr::null_mut(), t.image_size, MEM_RESERVE | MEM_RESERVE_PLACEHOLDER, PAGE_NOACCESS, std::ptr::null_mut(), 0);
        if base.is_null() { return Err(format!("VirtualAlloc2 실패 {}", GetLastError())); }
        let b = base as usize;
        if !ph_attach(t, api, b) { let e = GetLastError(); VirtualFree(base, 0, MEM_RELEASE); return Err(format!("첫 올리기 실패 {}", e)); }
        let pdata: Box<[u8]> = file_pdata.to_vec().into_boxed_slice();
        if t.pdata.1 != 0 && RtlAddFunctionTable(pdata.as_ptr(), t.pdata.1, b as u64) == 0 {
            ph_detach(api, b); VirtualFree(base, 0, MEM_RELEASE); return Err("RtlAddFunctionTable 실패".into());
        }
        Ok(PhView { base: b, pdata })
    }
}

/// 예약 자리에 뷰를 (다시) 올린다. ⚠ 예외 처리기에서도 불린다 → 힙 할당·패닉·잠금 없음(커널 호출·메모리 복사만).
pub fn ph_attach(t: &Template, api: &PhApi, b: usize) -> bool {
    unsafe {
        let mv3: MapViewOfFile3Fn = std::mem::transmute(api.mv3);
        let v = mv3(t.map, -1, b as *mut u8, 0, t.image_size, MEM_REPLACE_PLACEHOLDER, PAGE_EXECUTE_WRITECOPY, std::ptr::null_mut(), 0);
        if v as usize != b { return false; }
        let delta = (b as u64).wrapping_sub(t.image_base);
        if delta != 0 {
            for &r in &t.relocs {
                let p = (b + r as usize) as *mut u64;
                std::ptr::write_unaligned(p, std::ptr::read_unaligned(p).wrapping_add(delta));
            }
        }
        let mut old = 0u32;
        VirtualProtect(b as *mut u8, t.header_size.max(1), PAGE_READONLY, &mut old);
        for s in &t.secs {
            if s.vsize == 0 { continue; }
            let prot = if s.chars & 0x2000_0000 != 0 { PAGE_EXECUTE_READ } else if s.chars & 0x8000_0000 != 0 { PAGE_WRITECOPY } else { PAGE_READONLY };
            VirtualProtect((b + s.va) as *mut u8, s.vsize, prot, &mut old);
        }
        FlushInstructionCache(GetCurrentProcess(), b as *const u8, t.image_size);
        true
    }
}

/// 뷰를 내리고 주소 자리는 남긴다(커밋 반환).
pub fn ph_detach(api: &PhApi, b: usize) -> bool {
    unsafe { let uv2: UnmapViewOfFile2Fn = std::mem::transmute(api.uv2); uv2(-1, b as *mut u8, MEM_PRESERVE_PLACEHOLDER) != 0 }
}

/// 완전 해제(FreeLibrary 때): 예외표 해제 → (올라가 있으면) 내리기 → 주소 자리 해제.
pub fn ph_release(api: &PhApi, v: &PhView, attached: bool) {
    unsafe {
        RtlDeleteFunctionTable(v.pdata.as_ptr());
        if attached { ph_detach(api, v.base); }
        VirtualFree(v.base as *mut u8, 0, MEM_RELEASE);
    }
}

/// 이 주소가 지금 그 접근(쓰기 여부)을 허용하나 — 예외 처리기에서 「이미 되살아난 뒤의 재시도」와 진짜 오류를 가른다.
pub fn access_ok(addr: usize, write: bool) -> bool {
    unsafe {
        let mut mbi = [0u8; 48];
        if VirtualQuery(addr as *const u8, mbi.as_mut_ptr(), 48) == 0 { return false; }
        let state = u32::from_le_bytes([mbi[32], mbi[33], mbi[34], mbi[35]]);
        let prot = u32::from_le_bytes([mbi[36], mbi[37], mbi[38], mbi[39]]);
        if state != 0x1000 { return false; }
        let p = prot & 0xff;
        if write { matches!(p, 0x04 | 0x08 | 0x40 | 0x80) } else { p != 0x01 && p != 0 }
    }
}

/// 파일의 예외표(.pdata) 원본 바이트 — 뷰마다 사본을 만들 원료
pub fn pdata_bytes(t: &Template, file: &[u8]) -> Vec<u8> {
    let (rva, n) = t.pdata;
    // 파일 오프셋 = 섹션 테이블로 다시 계산
    let pe = u32at(file, 0x3c).unwrap_or(0) as usize;
    let nsec = u16at(file, pe + 6).unwrap_or(0) as usize;
    let opt_size = u16at(file, pe + 20).unwrap_or(0) as usize;
    for s in 0..nsec {
        let o = pe + 24 + opt_size + s * 40;
        let va = u32at(file, o + 12).unwrap_or(0) as usize; let rsz = u32at(file, o + 16).unwrap_or(0) as usize; let rptr = u32at(file, o + 20).unwrap_or(0) as usize;
        if (rva as usize) >= va && (rva as usize) < va + rsz {
            let off = rptr + rva as usize - va;
            return file.get(off..off + n as usize * 12).map(|x| x.to_vec()).unwrap_or_default();
        }
    }
    Vec::new()
}

pub fn unmap_view(t: &Template, base: usize) -> bool {
    unsafe {
        if t.pdata.1 != 0 { RtlDeleteFunctionTable((base + t.pdata.0 as usize) as *const u8); }
        UnmapViewOfFile(base as *const u8) != 0
    }
}

pub fn export(t: &Template, base: usize, name: &str) -> usize {
    t.exports.get(name).map_or(0, |r| base + *r as usize)
}

/// 큰 복사를 계측하는 주 데이터 섹션 범위 (RVA, 크기)
pub fn data_range(t: &Template) -> Option<(usize, usize)> {
    writable_sections(t).max_by_key(|s| s.vsize).map(|s| (s.va, s.vsize))
}

/// COW 뷰에서 상태가 바뀌는 섹션. 0.8.0b 협곡은 .data와 .srstate를 쓴다.
pub fn writable_sections(t: &Template) -> impl Iterator<Item = &Sec> {
    t.secs.iter().filter(|s| s.vsize != 0 && s.chars & 0xa000_0000 == 0x8000_0000)
}
