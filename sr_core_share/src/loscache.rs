//! loscache — 협곡 바깥 dll 직선 통과 검사(`SR+0x29b10`)의 정확 결과 캐시 (cfg `loscache=1|2` · 2026-12-02 · 협곡 이식판 dll 4DC087E1 전용)
//! 근거(IDA 디컴): `sub_180029B10(grid, x1, y1, x2, y2) -> bool` 은 고정 격자(`SR+0x657da40` · 시작 때 `full_vision_bind` 로 한 번 묶임)를
//! 정확 직선으로 걷는 순수 함수 — 같은 좌표면 같은 답. 유일한 호출 지점 `SR+0x4df62 call 0x29b10`(시야 원 검사 `sub_18004DDD0` 안)의 목적지를 바꾼다.
//! - 1 = 캐시 사용(맞으면 원래 함수를 부르지 않음) · 2 = 검증(항상 원래 함수를 부르고 캐시 값과 비교해 불일치 수만 셈 · 결과는 원래 값)
//! 캐시 = 직접 사상 2^20 칸 · 칸 = (좌표 4개를 섞은 64비트 지문의 상위 63비트 | 결과 1비트). 지문 충돌 확률은 무시할 수준.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::*};

pub static MODE: AtomicUsize = AtomicUsize::new(0);
pub static CALLS: AtomicU64 = AtomicU64::new(0);
pub static HITS: AtomicU64 = AtomicU64::new(0);
pub static MISMATCH: AtomicU64 = AtomicU64::new(0);
pub static GRID_BAD: AtomicU64 = AtomicU64::new(0);
static ORIG: AtomicUsize = AtomicUsize::new(0);
static GRID: AtomicUsize = AtomicUsize::new(0);
const BITS: u32 = 20;
#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);
static TABLE: [AtomicU64; 1 << BITS] = [Z; 1 << BITS];

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(a: *mut u8, n: usize, t: u32, p: u32) -> *mut u8;
    fn VirtualProtect(a: *mut u8, n: usize, p: u32, o: *mut u32) -> i32;
    fn FlushInstructionCache(h: isize, a: *const u8, n: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

#[inline]
fn fp(x1: u64, y1: u64, x2: u64, y2: u64) -> u64 {
    // splitmix 계열 섞기(좌표는 각각 < 2^21)
    let mut h = x1 ^ (y1 << 21) ^ (x2 << 42) ^ y2.rotate_left(17).wrapping_mul(0x9E3779B97F4A7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
    h ^ (h >> 31) ^ (x2.wrapping_mul(0xD6E8FEB86659FD93) ^ y2).rotate_left(41)
}

type Los = unsafe extern "C" fn(usize, u64, u64, u64, u64) -> u8;

/// 호출 지점이 부르는 대리 함수 — 서명은 원래와 같다(정수 인자 5개 · bool 반환)
unsafe extern "C" fn los_wrap(grid: usize, x1: u64, y1: u64, x2: u64, y2: u64) -> u8 {
    let orig: Los = std::mem::transmute(ORIG.load(Relaxed));
    let mode = MODE.load(Relaxed);
    if grid != GRID.load(Relaxed) { GRID_BAD.fetch_add(1, Relaxed); return orig(grid, x1, y1, x2, y2); }
    CALLS.fetch_add(1, Relaxed);
    let h = fp(x1, y1, x2, y2);
    let slot = &TABLE[(h >> (64 - BITS)) as usize];
    let tag = h & !1;
    let cur = slot.load(Relaxed);
    let hit = cur & !1 == tag && cur != 0;
    if hit && mode == 1 { HITS.fetch_add(1, Relaxed); return (cur & 1) as u8; }
    let r = orig(grid, x1, y1, x2, y2);
    if hit { HITS.fetch_add(1, Relaxed); if (cur & 1) as u8 != (r != 0) as u8 { MISMATCH.fetch_add(1, Relaxed); } }
    slot.store(tag | (r != 0) as u64, Relaxed);
    r
}

pub fn install(sr_base: usize) -> String {
    let mode = MODE.load(Relaxed);
    if mode == 0 { return String::new(); }
    unsafe {
        let site = sr_base + 0x4df62;
        let b = std::slice::from_raw_parts(site as *const u8, 5);
        if b[0] != 0xE8 { return format!("loscache: 호출 지점 opcode {:02x} → 안 함", b[0]); }
        let tgt = (site as i64 + 5 + i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64) as usize;
        if tgt != sr_base + 0x29b10 { return format!("loscache: 목적지 {:x} ≠ 29b10 → 안 함", tgt - sr_base); }
        // 대상 함수 머리 확인(push r15; push r14; push r13; push r12)
        let h = std::slice::from_raw_parts(tgt as *const u8, 8);
        if h != [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54] { return "loscache: 대상 머리 다름 → 안 함".into(); }
        ORIG.store(tgt, SeqCst);
        GRID.store(sr_base + 0x657da40, SeqCst);
        // 협곡 dll ±2GB 안에 다리(jmp [rip+0] · 절대주소)
        let mut near = 0usize;
        let mut a = sr_base.saturating_sub(0x1000_0000) & !0xffff;
        for _ in 0..4096 {
            let p = VirtualAlloc(a as *mut u8, 0x1000, 0x3000, 0x40) as usize;
            if p != 0 { near = p; break; }
            a = a.saturating_sub(0x10000);
        }
        if near == 0 { return "loscache: 근처 할당 실패".into(); }
        let mut code = [0u8; 14];
        code[0..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); code[6..14].copy_from_slice(&(los_wrap as *const () as usize as u64).to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), near as *mut u8, 14);
        FlushInstructionCache(GetCurrentProcess(), near as *const u8, 14);
        let nrel = near as i64 - (site as i64 + 5);
        if nrel < i32::MIN as i64 || nrel > i32::MAX as i64 { return "loscache: 다리가 ±2GB 밖".into(); }
        let mut old = 0u32;
        if VirtualProtect((site + 1) as *mut u8, 4, 0x40, &mut old) == 0 { return "loscache: 보호 변경 실패".into(); }
        std::ptr::write_unaligned((site + 1) as *mut i32, nrel as i32);
        VirtualProtect((site + 1) as *mut u8, 4, old, &mut old);
        FlushInstructionCache(GetCurrentProcess(), site as *const u8, 5);
        format!("loscache={} 설치(SR+0x4df62 → 대리 · 격자 SR+0x657da40)", mode)
    }
}

/// 단독 시험용: 대리 함수를 임의 원래 함수·격자 주소로 묶는다
#[allow(dead_code)]
pub fn test_bind(orig: usize, grid: usize) -> usize { ORIG.store(orig, SeqCst); GRID.store(grid, SeqCst); los_wrap as *const () as usize }

pub fn report() -> String {
    if MODE.load(Relaxed) == 0 { return String::new(); }
    let (c, h) = (CALLS.load(Relaxed), HITS.load(Relaxed));
    format!(" | LOS캐시 모드 {} · 호출 {} · 적중 {} ({:.1}%) · 불일치 {} · 다른격자 {}", MODE.load(Relaxed), c, h, if c > 0 { h as f64 * 100.0 / c as f64 } else { 0.0 }, MISMATCH.load(Relaxed), GRID_BAD.load(Relaxed))
}
