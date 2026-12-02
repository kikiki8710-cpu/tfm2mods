//! reserve — 협곡이 비워 두는 게임 일꾼 수 조정 (cfg `sr_reserve_workers=0|1` · 시험 · 2026-12-02 · 협곡 이식판 dll 4DC087E1 전용)
//! 근거(IDA 디컴 + 1호기 jobtrace): 협곡은 게임 워커 루프(exe 0x2f34404·0x2f34561)에 훅(`SR+0x1ae20`·`SR+0x1ac50`)을 걸어
//! 일반 워커(수신 채널 4개)의 채널 수를 바꾼다 — 워커 id ≤ 1 → 1개(워커 전용 채널만) / id > 임계 → 2개 / 그 외 4개(전부).
//! ⟹ 워커 0·1 은 협곡 전용 작업(내 경기 밴픽·전략)만 받고 일정 넘김 배경 경기는 2~5번 넷만 계산(실측 = 바쁜 스레드 4).
//! - 1: `cmp [rbp+0xbda0], 1` 의 imm 1→0 (워커 0 만 비워 둠 · 협곡 send 훅이 전용 작업을 보내는 곳 = 전용 채널 Vec 첫 원소)
//! - 0: `mov rax, 1` 의 imm 1→4 (아무도 비워 두지 않음 — 워커 0 도 일반 작업을 받되 전용 채널이 맨 앞이라 비면 먼저 꺼냄)
//! 두 스텁 모두 원래 바이트를 대조한 뒤에만 1바이트씩 쓴다.
use std::sync::atomic::{AtomicUsize, Ordering::*};

pub static N: AtomicUsize = AtomicUsize::new(usize::MAX); // MAX = 손대지 않음
const STUBS: [usize; 2] = [0x1ae20, 0x1ac50];
const ORIG: [u8; 0x3c] = [
    0x49, 0x8b, 0x47, 0x10, 0x9c, 0x41, 0x53, 0x48, 0x83, 0xf8, 0x04, 0x75, 0x28, 0x4c, 0x8b, 0x1d, 0, 0, 0, 0, // +0x10..0x13 = rip 변위(스텁마다 다름)
    0x4c, 0x39, 0x9d, 0xa0, 0xbd, 0x00, 0x00, 0x76, 0x07, 0x48, 0xc7, 0xc0, 0x02, 0x00, 0x00, 0x00,
    0x48, 0x83, 0xbd, 0xa0, 0xbd, 0x00, 0x00, 0x01, 0x77, 0x07, 0x48, 0xc7, 0xc0, 0x01, 0x00, 0x00, 0x00,
    0x41, 0x5b, 0x9d, 0x48, 0x8d, 0x04, 0x40,
];

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(a: *mut u8, n: usize, p: u32, o: *mut u32) -> i32;
    fn FlushInstructionCache(h: isize, a: *const u8, n: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

pub fn install(sr_base: usize) -> String {
    let n = N.load(Relaxed);
    if n > 1 { return String::new(); }
    let mut out = Vec::new();
    for &s in &STUBS {
        let p = sr_base + s;
        let cur = unsafe { std::slice::from_raw_parts(p as *const u8, ORIG.len()) };
        let ok = cur.iter().zip(ORIG.iter()).enumerate().all(|(i, (a, b))| (0x10..0x14).contains(&i) || a == b);
        if !ok { out.push(format!("{:x}: 원래 바이트 다름 → 안 함", s)); continue; }
        // 0x2b = cmp imm8 (1) · 0x31 = mov rax imm32 하위 바이트 (1)
        let (off, val) = if n == 1 { (0x2b, 0x00u8) } else { (0x31, 0x04u8) };
        unsafe {
            let mut old = 0u32;
            if VirtualProtect((p + off) as *mut u8, 1, 0x40, &mut old) != 0 {
                std::ptr::write_volatile((p + off) as *mut u8, val);
                VirtualProtect((p + off) as *mut u8, 1, old, &mut old);
                FlushInstructionCache(GetCurrentProcess(), p as *const u8, ORIG.len());
                out.push(format!("{:x}+{:x}={:02x}", s, off, val));
            } else { out.push(format!("{:x}: 보호 변경 실패", s)); }
        }
    }
    format!("sr_reserve_workers={} : {}", n, out.join(" · "))
}
