//! prof — 엔진 내보내기 함수 통과형 감시(cfg `prof=1` · 진단 전용 · 2026-12-02)
//!
//! 바깥 dll 이 뷰에서 `GetProcAddress` 로 받는 엔진 함수 주소를 작은 썽크로 바꿔 준다.
//! 썽크: `mov r10, 원래주소 / mov r11, id / mov rax, sr_prof_common / jmp rax`
//! `sr_prof_common`(아래 asm): 정수 인자 4개·스택 인자 10칸을 그대로 넘겨 원래 함수를 부르고(xmm 인자는 손대지 않음),
//! 앞뒤 rdtsc 로 시간을 잰 뒤 `prof_record` 로 기록, 반환값(rax·rdx·xmm0·xmm1 — Rust 내부 함수는 짝 값을 rax:rdx 로 돌려준다)을 그대로 돌려준다.
//! 반복률 = 「(함수, 인자 레지스터 4개 + 스택 인자 3칸) 열쇠를 4M 칸 직접 사상 캐시에 넣었을 때 같은 열쇠가 남아 있던 비율」
//!   → 같은 입력 질의가 얼마나 반복되는지의 상한(포인터 인자가 가리키는 내용·지형 변화는 고려 안 함).
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

pub static ON: AtomicBool = AtomicBool::new(false);

std::arch::global_asm!(
    ".globl sr_prof_common",
    "sr_prof_common:",
    "push rbx",
    "push rsi",
    "push rdi",
    "push r12",
    "push r13",
    "sub rsp, 0xB0",
    "mov r12, r10",
    "mov r13, r11",
    "mov [rsp+0x70], rcx",
    "mov [rsp+0x78], rdx",
    "mov [rsp+0x80], r8",
    "mov [rsp+0x88], r9",
    "xor esi, esi",
    "2:",
    "mov rax, [rsp+rsi*8+0x100]",
    "mov [rsp+rsi*8+0x20], rax",
    "inc esi",
    "cmp esi, 10",
    "jb 2b",
    "rdtsc",
    "shl rdx, 32",
    "or rax, rdx",
    "mov rbx, rax",
    "mov rcx, [rsp+0x70]",
    "mov rdx, [rsp+0x78]",
    "mov r8, [rsp+0x80]",
    "mov r9, [rsp+0x88]",
    "call r12",
    "mov rsi, rax",
    "mov rdi, rdx",
    "movdqu [rsp+0x90], xmm0",
    "movdqu [rsp+0xA0], xmm1",
    "rdtsc",
    "shl rdx, 32",
    "or rax, rdx",
    "sub rax, rbx",
    "mov rcx, r13",
    "mov rdx, rax",
    "mov r8, rsi",
    "mov r9, [rsp+0x70]",
    "mov rax, [rsp+0x78]",
    "mov [rsp+0x20], rax",
    "mov rax, [rsp+0x80]",
    "mov [rsp+0x28], rax",
    "mov rax, [rsp+0x88]",
    "mov [rsp+0x30], rax",
    "lea rax, [rsp+0x100]",
    "mov [rsp+0x38], rax",
    "call {rec}",
    "movdqu xmm0, [rsp+0x90]",
    "movdqu xmm1, [rsp+0xA0]",
    "mov rax, rsi",
    "mov rdx, rdi",
    "add rsp, 0xB0",
    "pop r13",
    "pop r12",
    "pop rdi",
    "pop rsi",
    "pop rbx",
    "ret",
    rec = sym prof_record,
);
extern "C" { fn sr_prof_common(); }

const MAXID: usize = 256;
const HB: usize = 6; // rdtsc 구간: <2^10 · <2^13 · <2^16 · <2^19 · <2^22 · 그 이상
struct IdStat { calls: AtomicU64, cyc: AtomicU64, hits: AtomicU64, hits2: AtomicU64, hn: [AtomicU64; HB], hc: [AtomicU64; HB], ret: [AtomicU64; 8] }
#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const IS: IdStat = IdStat { calls: Z, cyc: Z, hits: Z, hits2: Z, hn: [Z; HB], hc: [Z; HB], ret: [Z; 8] };
/// 길찾기 안쪽(0x17780)의 5번째 인자 = 모드 구조체 포인터([+0] 모드 · [+4] 목표 x · [+8] 목표 y) — 열쇠에 내용을 넣는다
static SEARCH_ID: AtomicUsize = AtomicUsize::new(usize::MAX);
/// 함수별 열쇠에 넣을 인자: 하위 4비트 = rcx·rdx·r8·r9 사용 여부, 그 위 = 스택 인자 수(0=모름 → 레지스터 4개 + 스택 3칸)
#[allow(clippy::declare_interior_mutable_const)]
const ZU8: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static SPEC: [std::sync::atomic::AtomicU8; MAXID] = [ZU8; MAXID];
static STATS: [IdStat; MAXID] = [IS; MAXID];
static NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static THUNKS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);
static PAGE: AtomicUsize = AtomicUsize::new(0);
static PAGE_USED: AtomicUsize = AtomicUsize::new(0);
const CACHE_BITS: u32 = 22;
static CACHE: OnceLock<Box<[AtomicU64]>> = OnceLock::new();
static T0: OnceLock<(std::time::Instant, u64)> = OnceLock::new();

#[link(name = "kernel32")]
extern "system" { fn VirtualAlloc(a: *mut u8, n: usize, t: u32, p: u32) -> *mut u8; fn FlushInstructionCache(h: isize, a: *const u8, n: usize) -> i32; fn GetCurrentProcess() -> isize; }

fn rdtsc() -> u64 { unsafe { core::arch::x86_64::_rdtsc() } }
pub fn init() {
    let _ = T0.set((std::time::Instant::now(), rdtsc()));
    let _ = CACHE.get_or_init(|| (0..(1usize << CACHE_BITS)).map(|_| AtomicU64::new(0)).collect::<Vec<_>>().into_boxed_slice());
}

#[inline]
fn mix(mut h: u64, v: u64) -> u64 { h ^= v; h = h.wrapping_mul(0x100000001b3); h ^ (h >> 29) }

#[no_mangle]
extern "C" fn prof_record(id: u64, cyc: u64, ret: u64, a0: u64, a1: u64, a2: u64, a3: u64, ps: *const u64) {
    let i = id as usize;
    if i >= MAXID { return; }
    let s = &STATS[i];
    s.calls.fetch_add(1, Relaxed);
    s.cyc.fetch_add(cyc, Relaxed);
    let b = if cyc < 1 << 10 { 0 } else if cyc < 1 << 13 { 1 } else if cyc < 1 << 16 { 2 } else if cyc < 1 << 19 { 3 } else if cyc < 1 << 22 { 4 } else { 5 };
    s.hn[b].fetch_add(1, Relaxed);
    s.hc[b].fetch_add(cyc, Relaxed);
    let r = (ret & 0xff) as usize;
    s.ret[if r < 7 { r } else { 7 }].fetch_add(1, Relaxed);
    if let Some(c) = CACHE.get() {
        let sp = SPEC[i].load(Relaxed);
        let (rm, ns) = if sp == 0 { (0xF, 3) } else { (sp & 0xF, (sp >> 4) as usize) };
        let (a0, a1, a2, a3) = (if rm & 1 != 0 { a0 } else { 0 }, if rm & 2 != 0 { a1 } else { 0 }, if rm & 4 != 0 { a2 } else { 0 }, if rm & 8 != 0 { a3 } else { 0 });
        let (mut s0, s1, s2) = unsafe { (if ns > 0 { *ps } else { 0 }, if ns > 1 { *ps.add(1) } else { 0 }, if ns > 2 { *ps.add(2) } else { 0 }) };
        if i == SEARCH_ID.load(Relaxed) && s0 > 0x10000 && s0 < 1 << 47 {
            // 모드 포인터는 호출자 스택 주소라 매번 다르다 → 가리키는 12바이트(모드·목표 x·y)로 바꾼다
            let p = s0 as *const u32;
            s0 = unsafe { (*p as u64) | ((*p.add(1) as u64) << 20) | ((*p.add(2) as u64) << 42) };
        }
        // 열쇠1 = 첫 인자(보통 세계·문맥 포인터)까지 포함 / 열쇠2 = 첫 인자 빼고(세계가 달라도 같은 질의면 같다고 봄)
        let mut h = 0xcbf29ce484222325u64;
        for v in [id, a0, a1, a2, a3, s0, s1, s2] { h = mix(h, v); }
        let h = h | 1;
        let slot = &c[(h >> (64 - CACHE_BITS)) as usize];
        if slot.swap(h, Relaxed) == h { s.hits.fetch_add(1, Relaxed); }
        let mut h2 = 0x84222325cbf29ce4u64;
        for v in [id | 1 << 40, a1, a2, a3, s0, s1, s2] { h2 = mix(h2, v); }
        let h2 = h2 | 1;
        let slot = &c[(h2 >> (64 - CACHE_BITS)) as usize];
        if slot.swap(h2, Relaxed) == h2 { s.hits2.fetch_add(1, Relaxed); }
    }
}

/// 바깥 dll 에 줄 주소: 감시가 켜져 있으면 썽크(같은 원래 주소면 같은 썽크), 아니면 그대로
pub fn wrap(name: &str, orig: usize) -> usize {
    if !ON.load(Relaxed) || orig == 0 { return orig; }
    let mut t = THUNKS.lock().unwrap_or_else(|e| e.into_inner());
    let map = t.get_or_insert_with(HashMap::new);
    if let Some(&x) = map.get(&orig) { return x; }
    let Some(id) = id_of(name) else { return orig };
    // 썽크 32B · 64KB 쪽을 다 쓰면 새 쪽
    let mut page = PAGE.load(Relaxed);
    let mut used = PAGE_USED.load(Relaxed);
    if page == 0 || used + 32 > 0x10000 {
        page = unsafe { VirtualAlloc(std::ptr::null_mut(), 0x10000, 0x3000, 0x40) } as usize;
        if page == 0 { return orig; }
        PAGE.store(page, Relaxed); used = 0;
    }
    let p = page + used;
    let mut code = [0u8; 32];
    code[0..2].copy_from_slice(&[0x49, 0xBA]); code[2..10].copy_from_slice(&(orig as u64).to_le_bytes());
    code[10..12].copy_from_slice(&[0x49, 0xBB]); code[12..20].copy_from_slice(&(id as u64).to_le_bytes());
    code[20..22].copy_from_slice(&[0x48, 0xB8]); code[22..30].copy_from_slice(&(sr_prof_common as usize as u64).to_le_bytes());
    code[30..32].copy_from_slice(&[0xFF, 0xE0]);
    unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), p as *mut u8, 32); FlushInstructionCache(GetCurrentProcess(), p as *const u8, 32); }
    PAGE_USED.store(used + 32, Relaxed);
    map.insert(orig, p);
    p
}

fn id_of(name: &str) -> Option<usize> {
    let mut n = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    match n.iter().position(|x| x == name) { Some(i) => Some(i), None => { if n.len() >= MAXID { return None; } n.push(name.to_string()); Some(n.len() - 1) } }
}

/// 엔진 안쪽 함수 감시: 템플릿 `.text` 의 함수 머리(`push r15; push r14; push r13` 6바이트)를 `jmp 동굴` 로 바꾸고,
/// `.text` 끝 여유 공간(동굴)에 「lea r10,[rip+원래 머리 사본] · mov r11d,id · jmp sr_prof_common」 + 「원래 6바이트 · jmp 함수+6」 을 둔다.
/// 모든 위치 상대라 어느 뷰(세계)에서든 자기 뷰의 원래 함수로 돌아간다. 뷰를 올리기 전에 한 번만 부른다.
pub fn patch_template(t: &crate::loader::Template, targets: &[(u32, &str, u8)]) -> String {
    #[link(name = "kernel32")]
    extern "system" { fn MapViewOfFile(m: isize, a: u32, h: u32, l: u32, n: usize) -> *mut u8; fn UnmapViewOfFile(p: *const u8) -> i32; }
    let Some(text) = t.secs.iter().find(|s| s.name == ".text") else { return "감시 패치: .text 없음".into() };
    let next = t.secs.iter().filter(|s| s.va > text.va).map(|s| s.va).min().unwrap_or(t.image_size);
    let mut cave = (text.va + text.vsize + 15) & !15;
    let v = unsafe { MapViewOfFile(t.map, 0x2, 0, 0, t.image_size) };
    if v.is_null() { return "감시 패치: 쓰기 뷰 실패".into(); }
    let mut done = Vec::new();
    for &(rva, name, spec) in targets {
        let f = rva as usize;
        let head = unsafe { std::slice::from_raw_parts(v.add(f), 6) };
        if head != [0x41, 0x57, 0x41, 0x56, 0x41, 0x55] { done.push(format!("{}:머리다름", name)); continue; }
        if cave + 48 > next { done.push(format!("{}:동굴부족", name)); break; }
        let Some(id) = id_of(name) else { break };
        if rva == 0x17780 { SEARCH_ID.store(id, Relaxed); }
        SPEC[id].store(spec, Relaxed);
        let mut c = [0xCCu8; 48];
        let tramp = cave + 32;
        c[0..3].copy_from_slice(&[0x4C, 0x8D, 0x15]); c[3..7].copy_from_slice(&((tramp as i64 - (cave + 7) as i64) as i32).to_le_bytes());
        c[7..9].copy_from_slice(&[0x41, 0xBB]); c[9..13].copy_from_slice(&(id as u32).to_le_bytes());
        c[13..15].copy_from_slice(&[0x48, 0xB8]); c[15..23].copy_from_slice(&(sr_prof_common as *const () as usize as u64).to_le_bytes());
        c[23..25].copy_from_slice(&[0xFF, 0xE0]);
        c[32..38].copy_from_slice(&[0x41, 0x57, 0x41, 0x56, 0x41, 0x55]);
        c[38] = 0xE9; c[39..43].copy_from_slice(&(((f + 6) as i64 - (cave + 43) as i64) as i32).to_le_bytes());
        let mut j = [0x90u8; 6];
        j[0] = 0xE9; j[1..5].copy_from_slice(&((cave as i64 - (f + 5) as i64) as i32).to_le_bytes());
        unsafe {
            std::ptr::copy_nonoverlapping(c.as_ptr(), v.add(cave), 48);
            std::ptr::copy_nonoverlapping(j.as_ptr(), v.add(f), 6);
        }
        done.push(format!("{}@{:x}", name, rva));
        cave += 48;
    }
    unsafe { UnmapViewOfFile(v); }
    format!("감시 패치 {}", done.join(" "))
}

/// SCAN 줄에 붙일 요약(시간 많이 쓴 순 상위 n개)
pub fn report(n: usize) -> String {
    if !ON.load(Relaxed) { return String::new(); }
    let (t0, c0) = match T0.get() { Some(x) => *x, None => return String::new() };
    let secs = t0.elapsed().as_secs_f64();
    let ghz = if secs > 0.1 { (rdtsc() - c0) as f64 / secs / 1e9 } else { 3.2 };
    let names = NAMES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut v: Vec<(u64, usize)> = (0..names.len()).map(|i| (STATS[i].cyc.load(Relaxed), i)).collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    let tot: u64 = v.iter().map(|x| x.0).sum();
    let mut out = format!("\n  PROF 엔진 내보내기 합계 {:.1}초(스레드 합) · {:.2}GHz", tot as f64 / ghz / 1e9, ghz);
    for &(cyc, i) in v.iter().take(n) {
        let s = &STATS[i];
        let calls = s.calls.load(Relaxed);
        if calls == 0 { continue; }
        let hits = s.hits.load(Relaxed);
        let hits2 = s.hits2.load(Relaxed);
        let hist: Vec<String> = (0..HB).map(|b| format!("{}/{:.1}s", s.hn[b].load(Relaxed), s.hc[b].load(Relaxed) as f64 / ghz / 1e9)).collect();
        let ret: Vec<String> = (0..8).map(|k| s.ret[k].load(Relaxed).to_string()).collect();
        out.push_str(&format!("\n  PROF {:<28} 호출 {:>10} · {:>7.2}초 · 평균 {:>8.2}µs · 반복 {:>5.1}% (세계 무시 {:>5.1}%) · 반환[0..6,기타] {} · 구간 {}",
            names[i], calls, cyc as f64 / ghz / 1e9, cyc as f64 / ghz / 1e3 / calls as f64, hits as f64 * 100.0 / calls as f64, hits2 as f64 * 100.0 / calls as f64, ret.join("/"), hist.join(" ")));
    }
    out
}
