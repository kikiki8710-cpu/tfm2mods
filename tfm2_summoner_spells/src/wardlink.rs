//! 12-10 와드 텔레포트: 와드 모드(tfm2_wards)가 내보내는 `tfm2_wards_points_v1` 로 지금 서 있는 와드를 읽는다.
//! 와드 모드가 없거나(함수 못 찾음) 다른 경기 상태면 None → 부르는 쪽은 앞 목록을 그대로 둔다(경기 시작 때는 빈 목록 = 와드 텔레포트 없음).
//! 두 모드의 경기 훅은 같은 시뮬 스레드에서 차례로 불린다 → 와드 모드의 스레드별 경기 상태를 그대로 읽는다(순서에 따라 같은 틱 또는 한 틱 앞).
use crate::engine::WardPt;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

type PointsFn = unsafe extern "C" fn(u64, *mut [i64; 4], usize) -> isize;
static FN: AtomicUsize = AtomicUsize::new(0);

/// 경기 시작마다 다시 찾는다(모드가 올라오는 순서와 무관하게) — 찾았으면 true
pub fn resolve() -> bool {
    extern "system" {
        fn GetModuleHandleA(n: *const u8) -> usize;
        fn GetProcAddress(m: usize, n: *const u8) -> usize;
    }
    let f = unsafe {
        let m = GetModuleHandleA(b"tfm2_wards.dll\0".as_ptr());
        if m == 0 { 0 } else { GetProcAddress(m, b"tfm2_wards_points_v1\0".as_ptr()) }
    };
    FN.store(f, Relaxed);
    f != 0
}

pub fn points(tick: usize) -> Option<Vec<WardPt>> {
    let f = FN.load(Relaxed);
    if f == 0 { return None; }
    let mut buf = [[0i64; 4]; 64];
    let n = unsafe { std::mem::transmute::<usize, PointsFn>(f)(tick as u64, buf.as_mut_ptr(), buf.len()) };
    if n < 0 { return None; }
    Some(buf[..(n as usize).min(buf.len())].iter().map(|a| WardPt { team: a[0] as u64, x: a[1], y: a[2], until: if a[3] < 0 { usize::MAX } else { a[3] as usize } }).collect())
}
