//! los_test — loscache 대리 함수 단독 시험 (2026-12-02): 결정적 가짜 함수로 캐시 모드·검증 모드가 원래 결과와 같은지
#[path = "../loscache.rs"]
mod loscache;
use std::sync::atomic::{AtomicU64, Ordering::*};
static REAL_CALLS: AtomicU64 = AtomicU64::new(0);
extern "C" fn fake(grid: usize, x1: u64, y1: u64, x2: u64, y2: u64) -> u8 {
    REAL_CALLS.fetch_add(1, Relaxed);
    let _ = grid;
    (((x1 * 7 + y1 * 13 + x2 * 17 + y2 * 19) % 5) == 0) as u8
}
fn main() {
    let grid = 0x1234_5000usize;
    let w = loscache::test_bind(fake as *const () as usize, grid);
    let g: extern "C" fn(usize, u64, u64, u64, u64) -> u8 = unsafe { std::mem::transmute(w) };
    let mut ok = true;
    for mode in [2usize, 1] {
        loscache::MODE.store(mode, SeqCst);
        let before = REAL_CALLS.load(SeqCst);
        let mut n = 0u64;
        for rep in 0..3 {
            for k in 0..200_000u64 {
                let (x1, y1, x2, y2) = (k % 1000 * 1931, k / 1000 * 2011, (k * 7) % 1_900_000, (k * 13) % 1_900_000);
                let want = fake(grid, x1, y1, x2, y2);
                REAL_CALLS.fetch_sub(1, Relaxed);
                if g(grid, x1, y1, x2, y2) != want { ok = false; println!("모드 {} 반복 {} k {} 틀림", mode, rep, k); break; }
                n += 1;
            }
        }
        // 다른 격자 → 항상 원래 함수
        if g(grid + 8, 1, 2, 3, 4) != fake(grid + 8, 1, 2, 3, 4) { ok = false; }
        println!("모드 {}: 호출 {} · 실제 함수 호출 {} · {}", mode, n, REAL_CALLS.load(SeqCst) - before, loscache::report());
    }
    if loscache::MISMATCH.load(SeqCst) != 0 { ok = false; }
    println!("결과: {}", if ok { "PASS" } else { "FAIL" });
    std::process::exit(if ok { 0 } else { 1 });
}
