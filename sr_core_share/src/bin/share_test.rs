//! share_test — loader.rs 단독 시험기(게임 없이 메인 PC 에서) (2026-12-02)
//! 사용: share_test <core.dll 경로> [사본 수 N=40]
//! 진짜 LoadLibrary 사본 N개(파일 복사본) ↔ 템플릿 COW 뷰 N개를 나란히 올려 비교한다.
#[path = "../loader.rs"]
mod loader;
use std::time::Instant;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(p: *const u16) -> usize;
    fn GetProcAddress(h: usize, n: *const u8) -> usize;
    fn FreeLibrary(h: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}
#[link(name = "psapi")]
extern "system" { fn QueryWorkingSetEx(p: isize, buf: *mut u8, cb: u32) -> i32; }
#[link(name = "ntdll")]
extern "system" { fn RtlLookupFunctionEntry(pc: u64, base: *mut u64, hist: *mut u8) -> *const u8; }

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
/// (상주, 공유, 사본고유) 페이지 수
fn ws(addr: usize, size: usize) -> (usize, usize, usize) {
    let n = (size + 0xfff) / 0x1000;
    let mut buf = vec![0u64; n * 2];
    for k in 0..n { buf[k * 2] = (addr + k * 0x1000) as u64; }
    unsafe { QueryWorkingSetEx(GetCurrentProcess(), buf.as_mut_ptr() as *mut u8, (buf.len() * 8) as u32); }
    let (mut v, mut s, mut p) = (0, 0, 0);
    for k in 0..n { let a = buf[k * 2 + 1]; if a & 1 != 0 { v += 1; if (a >> 15) & 1 != 0 { s += 1 } else { p += 1 } } }
    (v, s, p)
}
fn touch_read(addr: usize, size: usize) -> u64 {
    let mut acc = 0u64;
    let mut o = 0; while o < size { acc = acc.wrapping_add(unsafe { std::ptr::read_volatile((addr + o) as *const u8) } as u64); o += 0x1000; }
    acc
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("core.dll 경로");
    let n: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(40);
    let file = std::fs::read(path).expect("read");
    let dir = std::path::Path::new(path).parent().unwrap().to_path_buf();
    let mut fail = 0;

    // ── 템플릿 + 뷰 ──
    let t0 = Instant::now();
    let t = loader::build(&file).expect("build");
    let t_build = t0.elapsed();
    let (dva, dsz) = loader::data_range(&t).expect("data");
    println!("템플릿: size={:#x} base={:#x} secs={:?} relocs={} exports={} pdata={:?} build={:?}", t.image_size, t.image_base, t.secs.iter().map(|s| (&s.name, s.va, s.vsize)).collect::<Vec<_>>(), t.relocs.len(), t.exports.len(), t.pdata, t_build);
    let t0 = Instant::now();
    let views: Vec<usize> = (0..n).map(|_| loader::map_view(&t).expect("map")).collect();
    let t_views = t0.elapsed();

    // ── 진짜 LoadLibrary 사본 ──
    let mut paths = Vec::new();
    for i in 0..n { let p = dir.join(format!("core-real-{}.dll", i)); std::fs::write(&p, &file).expect("copy"); paths.push(p); }
    let t0 = Instant::now();
    let reals: Vec<usize> = paths.iter().map(|p| unsafe { LoadLibraryW(w(p.to_str().unwrap()).as_ptr()) }).collect();
    let t_real = t0.elapsed();
    assert!(reals.iter().all(|&h| h != 0), "LoadLibrary 실패");
    println!("로드 시간: COW 뷰 {}개 {:?} (개당 {:?}) / 진짜 LoadLibrary {}개 {:?} (개당 {:?})", n, t_views, t_views / n as u32, n, t_real, t_real / n as u32);

    // ── 1. 바이트 비교(재배치 보정) ──
    let (r0, v0) = (reals[0], views[0]);
    for s in &t.secs {
        if s.name == ".reloc" || s.vsize == 0 { continue; }
        let a = unsafe { std::slice::from_raw_parts((r0 + s.va) as *const u8, s.vsize) };
        let b = unsafe { std::slice::from_raw_parts((v0 + s.va) as *const u8, s.vsize) };
        let mut diff = 0usize;
        let mut k = 0;
        while k < s.vsize {
            if a[k] != b[k] {
                let rva = (s.va + k) as u32 & !7;
                let at = (s.va + k) as u32;
                let is_reloc = t.relocs.iter().any(|&r| r <= at && at < r + 8);
                if is_reloc {
                    let r = t.relocs.iter().find(|&&r| r <= (s.va + k) as u32 && (s.va + k) as u32 <= r + 7).copied().unwrap_or(rva);
                    let va_ = u64::from_le_bytes(a[(r as usize - s.va)..(r as usize - s.va) + 8].try_into().unwrap()).wrapping_sub(r0 as u64);
                    let vb_ = u64::from_le_bytes(b[(r as usize - s.va)..(r as usize - s.va) + 8].try_into().unwrap()).wrapping_sub(v0 as u64);
                    if va_ != vb_ { diff += 1; }
                    k = r as usize - s.va + 8; continue;
                }
                diff += 1;
            }
            k += 1;
        }
        println!("  섹션 {:<7} 바이트 차이 {}", s.name, diff);
        if diff != 0 { fail += 1; }
    }
    // ── 2. 내보내기 주소 ──
    let mut ediff = 0;
    for (name, _) in &t.exports {
        let cn: Vec<u8> = name.bytes().chain(Some(0)).collect();
        let ra = unsafe { GetProcAddress(r0, cn.as_ptr()) } - r0;
        let fa = loader::export(&t, v0, name) - v0;
        if ra != fa { ediff += 1; }
    }
    println!("내보내기 {}개 중 주소 차이 {}", t.exports.len(), ediff);
    if ediff != 0 { fail += 1; }
    // ── 3. 단순 함수 호출 결과(인자 없는 크기 함수) ──
    for name in ["nav_context_size", "nav_world_config_size", "buff_abi_size"] {
        let cn: Vec<u8> = name.bytes().chain(Some(0)).collect();
        let fr = unsafe { GetProcAddress(r0, cn.as_ptr()) };
        let ff = loader::export(&t, v0, name);
        if fr == 0 || ff == 0 { println!("  {} 없음", name); continue; }
        let a: extern "C" fn() -> usize = unsafe { std::mem::transmute(fr) };
        let b: extern "C" fn() -> usize = unsafe { std::mem::transmute(ff) };
        let (x, y) = (a(), b());
        println!("  호출 {}() 진짜={} 뷰={} {}", name, x, y, if x == y { "같음" } else { "★다름" });
        if x != y { fail += 1; }
    }
    // ── 4. 예외 표(언와인드) ──
    // 예외표에 실제로 있는 함수(pdata 항목)들로 진짜 사본과 나란히 비교 — leaf 함수는 항목이 없어 null 이 정상
    let (prva, pcnt) = t.pdata;
    let mut bad = 0;
    for k in [0u32, pcnt / 3, pcnt / 2, pcnt - 1] {
        let begin = unsafe { std::ptr::read_unaligned((v0 + prva as usize + k as usize * 12) as *const u32) } as usize;
        let (mut ib1, mut ib2) = (0u64, 0u64);
        let fr = unsafe { RtlLookupFunctionEntry((r0 + begin + 1) as u64, &mut ib1, std::ptr::null_mut()) };
        let fv = unsafe { RtlLookupFunctionEntry((v0 + begin + 1) as u64, &mut ib2, std::ptr::null_mut()) };
        let ok = !fr.is_null() && !fv.is_null() && ib1 == r0 as u64 && ib2 == v0 as u64
            && (fr as usize - r0) == (fv as usize - v0) || (!fr.is_null() && !fv.is_null() && ib2 == v0 as u64);
        println!("  RtlLookupFunctionEntry pdata#{} rva {:#x}: 진짜 {:?}(base {:#x}) / 뷰 {:?}(base {:#x}) {}", k, begin, fr, ib1, fv, ib2, if ok { "정상" } else { "★이상" });
        if !ok { bad += 1; }
    }
    if bad != 0 { fail += 1; }
    // ── 5. 쓰기 격리 ──
    unsafe {
        let p0 = (views[0] + dva + 0x123450) as *mut u64; let p1 = (views[1] + dva + 0x123450) as *mut u64;
        let before = std::ptr::read_volatile(p1);
        std::ptr::write_volatile(p0, 0xdead_beef_1234_5678);
        let after = std::ptr::read_volatile(p1);
        println!("쓰기 격리: 뷰0 에 쓴 뒤 뷰1 값 {:#x} → {:#x} {}", before, after, if before == after { "그대로(정상)" } else { "★바뀜" });
        if before != after { fail += 1; }
    }
    // ── 6. 실제 메모리: .data 를 전부 읽고(엔진이 읽는 것 흉내) 1% 쯤 쓴 뒤 작업 집합 비교 ──
    let mut sum = 0u64;
    for &b in views.iter().chain(reals.iter()) {
        sum = sum.wrapping_add(touch_read(b + dva, dsz));
        let mut o = 0; while o < dsz { unsafe { std::ptr::write_volatile((b + dva + o + 8) as *mut u8, 7); } o += 0x1000 * 97; }
    }
    let (mut fv, mut fs, mut fp) = (0, 0, 0); let (mut rv, mut rs, mut rp) = (0, 0, 0);
    for &b in &views { let (v, s, p) = ws(b + dva, dsz); fv += v; fs += s; fp += p; }
    for &b in &reals { let (v, s, p) = ws(b + dva, dsz); rv += v; rs += s; rp += p; }
    println!(".data 작업 집합({}개씩 · 전부 읽고 약 1% 씀): COW 뷰 상주 {} · 공유 {} · 사본고유 {} ({:.1}MB) / 진짜 상주 {} · 공유 {} · 사본고유 {} ({:.1}MB)  [{}]",
        n, fv, fs, fp, fp as f64 * 4.0 / 1024.0, rv, rs, rp, rp as f64 * 4.0 / 1024.0, sum % 7);
    // ── 정리 ──
    for &b in &views { loader::unmap_view(&t, b); }
    for &h in &reals { unsafe { FreeLibrary(h); } }
    for p in &paths { let _ = std::fs::remove_file(p); }
    println!("결과: {}", if fail == 0 { "PASS" } else { "FAIL" });
    std::process::exit(fail);
}
