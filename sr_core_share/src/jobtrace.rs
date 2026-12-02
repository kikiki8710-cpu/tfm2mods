//! jobtrace — 협곡 바깥 dll 의 작업 보내기/받기 훅 지점에 기록을 끼운다 (cfg `jobtrace=1` · 진단 전용 · 2026-12-02 · 협곡 이식판 dll 4DC087E1 전용)
//! - `SR+0x1aa27 jmp sub_1E340`  = 게임이 작업을 채널로 보낼 때(협곡 send 훅) — rdx = 작업 포인터([작업+0] = 종류)
//! - `SR+0x1aa7c call sub_1DAB0` = 워커가 작업을 꺼낼 때(협곡 begin 훅) — rcx = 작업 포인터 · dl = 채널 태그 · r8 = 워커 id
//! 두 rel32 의 목적지를 우리 썽크(협곡 dll ±2GB 안에 할당)로 바꾸고, 썽크는 기록 후 원래 목적지로 jmp. 결과는 바뀌지 않는다.
//! 기록 = 고리 버퍼(64K) → 2초마다 `jobtrace.log` 에 「ms tid 종류(S=보냄/B=시작) 작업종류 태그 워커」.
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*};

pub static ON: AtomicBool = AtomicBool::new(false);
const N: usize = 1 << 16;
#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const Z3: [AtomicU64; 3] = [Z, Z, Z];
static RING: [[AtomicU64; 3]; N] = [Z3; N];
static HEAD: AtomicUsize = AtomicUsize::new(0);
static T0: AtomicU64 = AtomicU64::new(0);
static ORIG_SEND: AtomicUsize = AtomicUsize::new(0);
static ORIG_BEGIN: AtomicUsize = AtomicUsize::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(a: *mut u8, n: usize, t: u32, p: u32) -> *mut u8;
    fn VirtualProtect(a: *mut u8, n: usize, p: u32, o: *mut u32) -> i32;
    fn FlushInstructionCache(h: isize, a: *const u8, n: usize) -> i32;
    fn GetCurrentProcess() -> isize;
    fn GetCurrentThreadId() -> u32;
    fn GetTickCount64() -> u64;
    fn ReadProcessMemory(h: isize, a: *const u8, b: *mut u8, n: usize, r: *mut usize) -> i32;
}
fn rd64(a: usize) -> u64 {
    let mut v = 0u64; let mut got = 0usize;
    unsafe { ReadProcessMemory(GetCurrentProcess(), a as *const u8, &mut v as *mut u64 as *mut u8, 8, &mut got); }
    v
}

/// 기록(asm 썽크가 부름) — which: 1=보냄 2=시작 · job: 작업 포인터 · tag/worker: 시작일 때만
#[no_mangle]
extern "C" fn sr_jobtrace_rec(which: u64, job: u64, tag: u64, worker: u64) {
    let kind = if job > 0x10000 && job < 1 << 47 { rd64(job as usize) } else { u64::MAX };
    let i = HEAD.fetch_add(1, Relaxed) % N;
    let ms = unsafe { GetTickCount64() }.wrapping_sub(T0.load(Relaxed));
    let tid = unsafe { GetCurrentThreadId() } as u64;
    RING[i][0].store(ms << 24 | tid & 0xff_ffff, Relaxed);
    RING[i][1].store(which << 56 | (tag & 0xff) << 48 | (worker & 0xffff) << 32 | (kind & 0xffff_ffff), Relaxed);
    RING[i][2].store(job, Relaxed);
}

// 썽크: 휘발 레지스터 저장 → sr_jobtrace_rec(which, job, tag, worker) → 복원 → 원래 목적지로 jmp
std::arch::global_asm!(
    ".globl sr_jt_send",
    "sr_jt_send:",
    "push rbp", "mov rbp, rsp", "and rsp, -16",
    "push rax", "push rcx", "push rdx", "push r8", "push r9", "push r10", "push r11", "push r11",
    "sub rsp, 0x20",
    "mov r9, 0",
    "mov r8, 0",
    "mov ecx, 1",
    "call {rec}",
    "add rsp, 0x20",
    "pop r11", "pop r11", "pop r10", "pop r9", "pop r8", "pop rdx", "pop rcx", "pop rax",
    "mov rsp, rbp", "pop rbp",
    "jmp qword ptr [rip + {os}]",
    ".globl sr_jt_begin",
    "sr_jt_begin:",
    "push rbp", "mov rbp, rsp", "and rsp, -16",
    "push rax", "push rcx", "push rdx", "push r8", "push r9", "push r10", "push r11", "push r11",
    "sub rsp, 0x20",
    "mov r9, r8",
    "movzx r8d, dl",
    "mov rdx, rcx",
    "mov ecx, 2",
    "call {rec}",
    "add rsp, 0x20",
    "pop r11", "pop r11", "pop r10", "pop r9", "pop r8", "pop rdx", "pop rcx", "pop rax",
    "mov rsp, rbp", "pop rbp",
    "jmp qword ptr [rip + {ob}]",
    rec = sym sr_jobtrace_rec,
    os = sym ORIG_SEND,
    ob = sym ORIG_BEGIN,
);
extern "C" { fn sr_jt_send(); fn sr_jt_begin(); }

/// 협곡 dll ±2GB 안에 실행 가능한 쪽 하나
unsafe fn alloc_near(base: usize) -> usize {
    let mut a = base.saturating_sub(0x1000_0000) & !0xffff;
    for _ in 0..4096 {
        let p = VirtualAlloc(a as *mut u8, 0x1000, 0x3000, 0x40) as usize;
        if p != 0 { return p; }
        a = a.saturating_sub(0x10000);
        if base - a > 0x7000_0000 { break; }
    }
    0
}

/// rel32 call/jmp 의 목적지를 썽크로 — (명령 위치, 기대 opcode, 기대 목적지 RVA, 썽크 절대주소, 원래 목적지 저장칸)
unsafe fn retarget(base: usize, at: usize, op: u8, want: usize, thunk_abs: usize, near: usize, slot: &AtomicUsize) -> Result<(), String> {
    let p = base + at;
    let b = std::slice::from_raw_parts(p as *const u8, 5);
    if b[0] != op { return Err(format!("{:x} opcode {:02x}", at, b[0])); }
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64;
    let tgt = (p as i64 + 5 + rel) as usize;
    if tgt != base + want { return Err(format!("{:x} 목적지 {:x}≠{:x}", at, tgt - base, want)); }
    slot.store(tgt, SeqCst);
    // 썽크까지 rel32 가 닿지 않으면 근처 쪽에 「jmp [rip+0]; 절대주소」 다리
    let mut code = [0u8; 14];
    code[0..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); code[6..14].copy_from_slice(&(thunk_abs as u64).to_le_bytes());
    std::ptr::copy_nonoverlapping(code.as_ptr(), near as *mut u8, 14);
    FlushInstructionCache(GetCurrentProcess(), near as *const u8, 14);
    let nrel = near as i64 - (p as i64 + 5);
    if nrel < i32::MIN as i64 || nrel > i32::MAX as i64 { return Err("다리가 ±2GB 밖".into()); }
    let mut old = 0u32;
    if VirtualProtect((p + 1) as *mut u8, 4, 0x40, &mut old) == 0 { return Err("보호 변경 실패".into()); }
    std::ptr::write_unaligned((p + 1) as *mut i32, nrel as i32); // 4바이트 · 정렬 안 됐을 수 있음(경합 창 극히 작음 · 진단 전용)
    VirtualProtect((p + 1) as *mut u8, 4, old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), p as *const u8, 5);
    Ok(())
}

pub fn install(sr_base: usize, dir: Option<String>) -> String {
    if !ON.load(Relaxed) { return String::new(); }
    T0.store(unsafe { GetTickCount64() }, Relaxed);
    unsafe {
        let near = alloc_near(sr_base);
        if near == 0 { return "jobtrace: 근처 할당 실패".into(); }
        let mut out = Vec::new();
        match retarget(sr_base, 0x1aa27, 0xE9, 0x1e340, sr_jt_send as *const () as usize, near, &ORIG_SEND) { Ok(_) => out.push("send 훅 OK".to_string()), Err(e) => out.push(format!("send 훅 실패 {}", e)) }
        match retarget(sr_base, 0x1aa7c, 0xE8, 0x1dab0, sr_jt_begin as *const () as usize, near + 32, &ORIG_BEGIN) { Ok(_) => out.push("begin 훅 OK".to_string()), Err(e) => out.push(format!("begin 훅 실패 {}", e)) }
        if let Some(d) = dir {
            let path = format!(r"{}\jobtrace.log", d);
            let _ = std::thread::Builder::new().name("sr_jobtrace".into()).spawn(move || {
                let mut tail = 0usize;
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(2000));
                    let head = HEAD.load(Acquire);
                    if head == tail { continue; }
                    let from = if head - tail > N { head - N } else { tail };
                    let mut s = String::new();
                    for k in from..head {
                        let i = k % N;
                        let a = RING[i][0].load(Relaxed); let b = RING[i][1].load(Relaxed);
                        let which = b >> 56;
                        s.push_str(&format!("{} {} {} {} {} {}\n", a >> 24, a & 0xff_ffff, if which == 1 { "S" } else { "B" }, b & 0xffff_ffff, (b >> 48) & 0xff, (b >> 32) & 0xffff));
                    }
                    tail = head;
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) { use std::io::Write; let _ = f.write_all(s.as_bytes()); }
                }
            });
        }
        format!("jobtrace: {}", out.join(" · "))
    }
}
