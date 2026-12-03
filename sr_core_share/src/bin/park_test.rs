//! park_test — 접어 두기(park.rs) 단독 시험기(게임 없이 메인 PC) (2026-12-02)
//! 사용: park_test <core.dll> [뷰 수 N=60] [스레드당 반복 20000]
//! 뷰 N개를 예약 자리 방식으로 올려 값을 써 두고, 8개 스레드가 실행·읽기·쓰기를 하는 동안 메인 스레드가 5ms 마다 전부 접는다.
//! 끝에 값이 하나도 안 틀렸는지 · 커밋이 얼마나 줄었는지 본다. 비교용으로 예전 방식(COW 뷰를 계속 올려 둠)의 커밋도 잰다.
#[path = "../loader.rs"]
mod loader;
#[path = "../park.rs"]
mod park;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::Arc;

#[link(name = "psapi")]
extern "system" { fn GetProcessMemoryInfo(p: isize, c: *mut u8, cb: u32) -> i32; }
#[link(name = "kernel32")]
extern "system" { fn GetCurrentProcess() -> isize; }
fn commit_mb() -> f64 {
    let mut b = [0u8; 80];
    b[0..4].copy_from_slice(&80u32.to_le_bytes());
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), b.as_mut_ptr(), 80); }
    u64::from_le_bytes(b[72..80].try_into().unwrap()) as f64 / 1048576.0
}
struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let file = std::fs::read(a.get(1).expect("core.dll")).expect("read");
    let n: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let iters: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(20000);
    let t: &'static loader::Template = Box::leak(Box::new(loader::build(&file).expect("build")));
    let api: &'static loader::PhApi = Box::leak(Box::new(loader::ph_api().expect("VirtualAlloc2/MapViewOfFile3 없음")));
    let tview = loader::map_readonly(t);
    assert!(tview != 0, "읽기 전용 뷰 실패");
    park::init(t, api, tview);
    let (dva, dsz) = loader::data_range(t).unwrap();
    let pdata = loader::pdata_bytes(t, &file);
    println!("pdata {}B ({}개)", pdata.len(), pdata.len() / 12);

    // 비교: 예전 방식(COW 뷰 N개를 올려 둔 상태)의 커밋
    let c0 = commit_mb();
    let old: Vec<usize> = (0..n).map(|_| loader::map_view(t).expect("map")).collect();
    for &b in &old { unsafe { std::ptr::write_volatile((b + dva + 64) as *mut u64, 1); } }
    let c_old = commit_mb();
    for &b in &old { loader::unmap_view(t, b); }
    println!("예전 방식 COW 뷰 {}개: 커밋 +{:.0}MB", n, c_old - c0);

    // 새 방식
    let c1 = commit_mb();
    let mut offsets: Vec<_> = [0usize, 100, 1000, 2500, 3000, 4200, 5000, (dsz / 0x1000) - 1]
        .into_iter().map(|p| dva + p * 0x1000 + 64).collect();
    for sec in loader::writable_sections(t).filter(|s| s.va != dva) {
        offsets.extend([sec.va, sec.va + sec.vsize - 8]);
    }
    let offsets = Arc::new(offsets);
    let mut bases = Vec::new();
    for _ in 0..n {
        let v = loader::ph_create(t, api, &pdata).expect("ph_create");
        let b = v.base;
        park::add(v).expect("slot");
        bases.push(b);
    }
    let expected: Arc<Vec<AtomicU64>> = Arc::new((0..n * offsets.len()).map(|_| AtomicU64::new(0)).collect());
    for (j, &b) in bases.iter().enumerate() {
        for (k, &offset) in offsets.iter().enumerate() {
            let v = 0x1000_0000 + (j * 100 + k) as u64;
            unsafe { std::ptr::write_volatile((b + offset) as *mut u64, v); }
            expected[j * offsets.len() + k].store(v, SeqCst);
        }
    }
    let f_off = t.exports["nav_context_size"] as usize;
    for &b in &bases { let f: extern "C" fn() -> usize = unsafe { std::mem::transmute(b + f_off) }; assert_eq!(f(), 136); }
    let c_live = commit_mb();
    let (np, bytes) = park::park_idle(0);
    let c_parked = commit_mb();
    println!("새 방식 뷰 {}개: 올려 둔 상태 커밋 +{:.0}MB → 전부 접은 뒤 +{:.1}MB (접음 {} · 남긴 {}KB)", n, c_live - c1, c_parked - c1, np, bytes / 1024);

    // 동시 시험: 스레드 8개(뷰 j 는 j%8 스레드만 읽고 씀 · 실행은 아무나) + 메인 5ms 마다 전부 접기
    let stop = Arc::new(AtomicBool::new(false));
    let bad = Arc::new(AtomicUsize::new(0));
    let ops = Arc::new(AtomicU64::new(0));
    let bases = Arc::new(bases);
    let mut hs = Vec::new();
    for th in 0..8usize {
        let (expected, bad, ops, bases, offsets) = (expected.clone(), bad.clone(), ops.clone(), bases.clone(), offsets.clone());
        hs.push(std::thread::spawn(move || {
            let mut r = Rng(0x9e3779b97f4a7c15 ^ (th as u64 + 1) * 0x1234567);
            for _ in 0..iters {
                let j = (r.next() as usize) % bases.len();
                let b = bases[j];
                match r.next() % 3 {
                    0 => { let f: extern "C" fn() -> usize = unsafe { std::mem::transmute(b + f_off) }; if f() != 136 { bad.fetch_add(1, SeqCst); } }
                    1 if j % 8 == th => {
                        let k = (r.next() as usize) % offsets.len();
                        let got = unsafe { std::ptr::read_volatile((b + offsets[k]) as *const u64) };
                        if got != expected[j * offsets.len() + k].load(SeqCst) { bad.fetch_add(1, SeqCst); }
                    }
                    2 if j % 8 == th => {
                        let k = (r.next() as usize) % offsets.len();
                        let v = r.next();
                        unsafe { std::ptr::write_volatile((b + offsets[k]) as *mut u64, v); }
                        expected[j * offsets.len() + k].store(v, SeqCst);
                    }
                    _ => {}
                }
                ops.fetch_add(1, Relaxed);
            }
        }));
    }
    let t0 = std::time::Instant::now();
    let mut rounds = 0;
    while hs.iter().any(|h| !h.is_finished()) { park::park_idle(0); rounds += 1; std::thread::sleep(std::time::Duration::from_millis(5)); }
    for h in hs { h.join().unwrap(); }
    stop.store(true, SeqCst);
    let el = t0.elapsed();
    // 마지막 전수 확인(접힌 상태에서 읽어 되살리기까지)
    park::park_idle(0);
    let mut final_bad = 0;
    for (j, &b) in bases.iter().enumerate() {
        for (k, &offset) in offsets.iter().enumerate() {
            let got = unsafe { std::ptr::read_volatile((b + offset) as *const u64) };
            if got != expected[j * offsets.len() + k].load(SeqCst) { final_bad += 1; }
        }
    }
    park::park_idle(0);
    let c_end = commit_mb();
    println!("동시 시험 {:?}: 작업 {} · 접기 라운드 {} · 접음 {} · 되살림 {} (실패 {}) · 예외 처리 {} (재시도 {}) · 틀림 {} · 마지막 전수 틀림 {}",
        el, ops.load(SeqCst), rounds, park::N_PARK.load(SeqCst), park::N_RESTORE.load(SeqCst), park::N_RESTORE_FAIL.load(SeqCst), park::N_VEH.load(SeqCst), park::N_VEH_RETRY.load(SeqCst), bad.load(SeqCst), final_bad);
    println!("끝 상태 커밋 +{:.1}MB (전부 접힘) · 상태 {:?}", c_end - c1, park::counts());
    // 해제
    for &b in bases.iter() { park::remove(b); }
    println!("해제 후 커밋 +{:.1}MB · 상태 {:?}", commit_mb() - c1, park::counts());
    let ok = bad.load(SeqCst) == 0 && final_bad == 0 && park::N_RESTORE_FAIL.load(SeqCst) == 0;
    println!("결과: {}", if ok { "PASS" } else { "FAIL" });
    std::process::exit(if ok { 0 } else { 1 });
}
