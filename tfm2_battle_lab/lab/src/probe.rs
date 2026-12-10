//! 판단 훅 계측 (2026-12-01 · 소환사 주문 시점 조사)
//! LAB_BP=rva,… 로 건 실행 브레이크포인트에서, LAB_HOOKRET=1 이면 복귀 주소를 스텁으로 바꿔 반환값을 잡는다(게임 코드는 안 바꿈).
//! 잡은 판단은 선수별 「구간」(같은 판단이 GAP 틱 안에 이어지면 한 구간)으로 묶어 결과 파일에 {"t":"pe",…} 로 쓴다.
//! LAB_ACT=heal|shield|ignite|none · LAB_ACT_ON=<rva> : 그 판단의 구간이 시작될 때 다음 틱에 게임 효과를 준다(선수별 재사용 LAB_ACT_CD 초, 기본 90).
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

pub static ON: AtomicUsize = AtomicUsize::new(0);
pub static TICK: AtomicUsize = AtomicUsize::new(0);
pub static TPS: AtomicUsize = AtomicUsize::new(30);
pub static ENT: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16]; // 선수 번호 → 챔피언 개체 포인터(이번 틱)
pub static RVA: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16]; // 12-09: 16칸(판단 4 + 시전 3 + 텔레포트·유체화 합류 3 …)
/// 12-09 텔레포트: 합류 이득 0x12217b0 한 번 안에서 「내 도착틱」(0x1218240, 복귀 base+0x1221cae) — 입구에서 MAX 로 지우고 그 호출의 반환값을 담는다
pub static MYARR: AtomicUsize = AtomicUsize::new(usize::MAX);
/// 12-09 계획 A(유저): 선수별 「텔레포트로 가면 도착할 틱」(채널 틱 · 0 = 텔레포트 후보 아님) — spells 가 매 틱 쓴다.
/// 걸어서는 horizon 밖이라 게임이 평가를 포기할 때, 「내 도착틱」을 이 값으로 바꿔 돌려주면 게임이 「아군만 vs 나 포함(채널 뒤 도착)」 전투 시뮬을 돌린다.
pub static TPSUB: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
/// 이번 합류 이득 호출에서 바꿔치기했나(선수 번호 + 1 · 0 = 안 함)
pub static SUBBED: AtomicUsize = AtomicUsize::new(0);
/// 합류 이득 진입 때 sret 0x50(바꿔치기 했으면 복귀 때 이대로 되돌린다)
static SRET_SAVE: [AtomicUsize; 10] = [const { AtomicUsize::new(0) }; 10];
/// 계획 A 집계 [바꿔치기한 호출, 그래도 −1(시뮬 안 돎)]
pub static JSTAT_A: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
/// 12-09: 큰 플랜 태그 전환 횟수(0xfca570 진입↔복귀 · [옛 태그][새 태그] · 태그 값 확인용)
pub static TAGTR: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(0) }; 16] }; 16];
/// 12-09: 합류 이득 호출 집계 [전체, −1, 도착틱 잡음, 선수 못 찾음, 적 못 찾음]
pub static JSTAT: [AtomicUsize; 5] = [const { AtomicUsize::new(0) }; 5];
/// 12-09 끝내기 텔레포트(유저 · RE 2026-12-09_끝내기텔레포트-넥서스마무리시뮬): 선수별 「텔레포트하면 도착할 틱」(채널 틱 · 0 = 후보 아님)과 목적지 —
/// spells 가 매 틱 쓴다. 넥서스 마무리 시뮬 0x11678a0 이 끝나면 같은 팀 후보 하나로 「나 포함」 시뮬을 한 번 더 돌린다(게임 결과는 그대로 둔다).
pub static FIN: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static FINX: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static FINY: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
/// 12-10 텔포 채널 중인 선수: 남은 틱(0 = 아님) · 착지 예정 x·y — 게임 모드(hooks.rs)가 합류 이득 참가 아군에 넣는다. 계산기 자체 탐침은 아직 안 씀(실제 dll 로 잰다)
pub static TPIN: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static TPINX: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static TPINY: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
/// 12-10 채널 중 선수가 다른 아군 합류 이득의 관문을 지나 판정 함수까지 간 횟수(seen) · 시뮬 도착틱을 실제로 고친 횟수(inj)
pub static TPSEEN: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static TPINJ: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
/// 12-10 이 선수의 채널 덕에 다른 아군의 교전 판정이 「합류 아군 없음 → 짐」 내림을 피한 횟수(게임 모드 패치가 센다)
pub static TPKEEP: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
/// 주입 상태(주입 시뮬 동안만 1): 나(챔피언 개체) · 내 실제 좌표 · 목적지 · 채널 틱
static INJ: [AtomicUsize; 7] = [const { AtomicUsize::new(0) }; 7]; // [켜짐, 나, 내 x, 내 y, 목적지 x, 목적지 y, C]
/// 팀별 마지막으로 주입 시뮬을 돌린 틱(+1) — 0.25초(15틱)에 한 번만
static FIN_LAST: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
/// 0.8.0 구조 오프셋(RE `tfm2_summoner_spells\RE\2026-12-09_0.8.0-재핀판정.md` · 소환사 주문 hooks.rs 와 같은 값):
/// 선수(Player) 팀 = +0x940(0.8.0b +0x880 · 선수 구조체 +0xC0 이동) · 큰 플랜 처리 핸들러의 큰 플랜 태그 = +0x1B80(0.8.0b +0x1BD0)
pub const PLAYER_TEAM: usize = 0x940;
const H_BIGPLAN: usize = 0x1b80;
/// 12-10 와드(미니언 와드가 라인전 판단을 흔드나): 선수별 큰 플랜 핸들러(0xfa8780 진입 rcx) · 매 틱 태그를 읽어 [선수][구간 0~3분·3~6분·6분~][태그] 틱 수
pub static PLAN_H: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
static PTIME: [[[AtomicUsize; 16]; 3]; 10] = [const { [const { [const { AtomicUsize::new(0) }; 16] }; 3] }; 10];
pub fn sample_plans(t: usize) {
    let tps = TPS.load(Relaxed).max(1);
    let ph = if t < 180 * tps { 0 } else if t < 360 * tps { 1 } else { 2 };
    for i in 0..10 {
        let h = PLAN_H[i].load(Relaxed); if h < 0x10000 || h >= (1 << 47) { continue; }
        if let Some(tag) = crate::read_word(h + H_BIGPLAN) { PTIME[i][ph][tag.min(15)].fetch_add(1, Relaxed); }
    }
}
/// 끝내기 주입 집계 [주입 시뮬, 술어(0.8.0 0x1086f90 · 0.8.0b 1193cd0) 나 넣음, 가장 가까운 구조물 좌표 바꿈, 도착틱 바꿈, 나 없이 기준선 따로 돌림]
pub static FSTAT: [AtomicUsize; 5] = [const { AtomicUsize::new(0) }; 5];
/// 진단: 1 이면 주입 시뮬 원본 out(나 포함 · 게임 것 · flag)도 신호로
pub static FINRAW: AtomicUsize = AtomicUsize::new(0);
const MARK: usize = 0x7EED_F1F1_0000_0001;

#[derive(Clone, Copy)]
struct Fr { slot: usize, ret: usize, rsp: usize, a: [usize; 8] }
const FR0: Fr = Fr { slot: 0, ret: 0, rsp: 0, a: [0; 8] };
static mut STK: [Fr; 1024] = [FR0; 1024];
static DEPTH: AtomicUsize = AtomicUsize::new(0);
pub static LOST: AtomicUsize = AtomicUsize::new(0);

std::arch::global_asm!(
    ".globl lab_ret_stub",
    "lab_ret_stub:",
    "push rax",
    "push rdx",
    "sub rsp, 0x40",
    "movdqu xmmword ptr [rsp+0x20], xmm0",
    "movdqu xmmword ptr [rsp+0x30], xmm1",
    "mov rcx, qword ptr [rsp+0x48]",
    "mov rdx, qword ptr [rsp+0x40]",
    "lea r8, [rsp+0x50]",
    "call {f}",
    "mov r11, rax",
    "movdqu xmm0, xmmword ptr [rsp+0x20]",
    "movdqu xmm1, xmmword ptr [rsp+0x30]",
    "add rsp, 0x40",
    "pop rdx",
    "pop rax",
    "jmp r11",
    f = sym lab_probe_ret,
);
extern "C" { fn lab_ret_stub(); }

/// VEH 안에서 부른다: 할당·잠금 금지.
/// 12-02 가볍게: 스택(rsp·rsp+0x28·+0x30)은 이 스레드의 호출 프레임이라 항상 읽힌다 — ReadProcessMemory(커널 호출) 대신 직접 읽기.
pub unsafe fn on_entry(slot: usize, ctx: usize) {
    let rsp: usize = crate::rd(ctx + 0x98);
    let g = |o: usize| crate::rd::<u64>(ctx + o) as usize;
    push_frame(slot, rsp, [g(0x80), g(0x88), g(0xb8), g(0xc0), crate::rd(rsp + 0x28), crate::rd(rsp + 0x30), crate::rd(rsp + 0x38), crate::rd(rsp + 0x40)]);
}
/// 함수 입구에서: (칸, 복귀 주소가 있는 스택 자리, 인자 여섯)을 쌓고 복귀 주소를 스텁으로 바꾼다. 할당·잠금 금지.
unsafe fn push_frame(slot: usize, rsp: usize, a: [usize; 8]) {
    let d = DEPTH.load(Relaxed);
    if d >= 1024 { LOST.fetch_add(1, Relaxed); return; }
    STK[d] = Fr { slot, ret: crate::rd(rsp), rsp, a };
    DEPTH.store(d + 1, Relaxed);
    *(rsp as *mut usize) = lab_ret_stub as usize;
}

// ── 12-02 가볍게: 하드웨어 브레이크포인트(호출마다 예외 처리 ≈ 20µs) 대신 함수 입구 점프(디투어) ──
// 입구 첫 명령들(push·sub rsp 만 — 위치와 무관)을 트램폴린으로 옮기고 입구엔 14B 절대 점프를 쓴다.
// 트램폴린: mov eax, 칸 ; jmp lab_det_common ; [옮긴 명령] ; jmp 입구+길이
// lab_det_common 이 인자 레지스터(rcx rdx r8 r9 xmm0~3)를 보존한 채 lab_det_enter 를 부르고, 돌려준 주소(옮긴 명령)로 간다.
// 기록하는 내용·반환값 잡기(lab_ret_stub)는 예외 방식과 같다. 다른 스레드가 부르면 그냥 지나간다(예외 방식은 이 스레드 DR 에만 걸렸음).
pub static DET_CONT: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static DET_TID: AtomicUsize = AtomicUsize::new(0);
std::arch::global_asm!(
    ".globl lab_det_common",
    "lab_det_common:",
    "push rax",
    "push rcx",
    "push rdx",
    "push r8",
    "push r9",
    "sub rsp, 0x60",
    "movdqu xmmword ptr [rsp+0x20], xmm0",
    "movdqu xmmword ptr [rsp+0x30], xmm1",
    "movdqu xmmword ptr [rsp+0x40], xmm2",
    "movdqu xmmword ptr [rsp+0x50], xmm3",
    "mov rcx, rax",
    "lea rdx, [rsp+0x60]",
    "call {f}",
    "mov r11, rax",
    "movdqu xmm0, xmmword ptr [rsp+0x20]",
    "movdqu xmm1, xmmword ptr [rsp+0x30]",
    "movdqu xmm2, xmmword ptr [rsp+0x40]",
    "movdqu xmm3, xmmword ptr [rsp+0x50]",
    "add rsp, 0x60",
    "pop r9",
    "pop r8",
    "pop rdx",
    "pop rcx",
    "add rsp, 8",
    "jmp r11",
    f = sym lab_det_enter,
);
extern "C" { fn lab_det_common(); }
/// regs: +0 r9 · +8 r8 · +0x10 rdx · +0x18 rcx · +0x20 칸 · +0x28 = 함수 입구의 rsp(복귀 주소 자리)
#[no_mangle]
extern "C" fn lab_det_enter(slot: usize, regs: usize) -> usize {
    unsafe {
        let t0 = crate::spells::tsc();
        let cont = DET_CONT[slot & 15].load(Relaxed);
        let tid: usize;
        std::arch::asm!("mov {}, gs:[0x48]", out(reg) tid);
        if tid != DET_TID.load(Relaxed) { return cont; }
        crate::BP_HITS[slot & 15].fetch_add(1, Relaxed);
        if ON.load(Relaxed) == 0 { return cont; }
        let r = |o: usize| crate::rd::<usize>(regs + o);
        let rsp = regs + 0x28;
        // 12-02 점멸 회피: 시전 개시 함수(스킬1·스킬2·궁)는 입구의 행동 상태(ent+0x70)·즉시 대기열 길이(ent+0x2b0)를 a4·a5 에(반환 때 「실제로 시작했나」 판정)
        let rva = RVA[slot & 15].load(Relaxed);
        let (a4, a5) = if is_cast(rva) { let e = r(0x18); if eidx(e).is_some() { (crate::rd::<usize>(e + 0xd0), crate::rd::<usize>(e + 0x310)) } else { (usize::MAX, 0) } } else { (crate::rd(rsp + 0x28), crate::rd(rsp + 0x30)) };
        let (mut a6, mut a7) = (crate::rd::<usize>(rsp + 0x38), crate::rd::<usize>(rsp + 0x40));
        let mut a4 = a4;
        match rva {
            // 12-09 텔레포트·합류 유체화: 합류 이득(sret, a2, ctx, 선수, 내 챔피언 +0x28, 교전 대상 적 +0x30, 핸들러+0x100, bool a8 +0x40, horizon초 a9 +0x48) — 텔레포트-구현전-확인 §1
            0x1051290 => {
                MYARR.store(usize::MAX, Relaxed); SUBBED.store(0, Relaxed); a6 = crate::rd(rsp + 0x40); a7 = crate::rd(rsp + 0x48);
                let s = r(0x18); if s >= 0x10000 && s < (1 << 47) { for k in 0..10 { SRET_SAVE[k].store(crate::rd::<usize>(s + 8 * k), Relaxed); } } // 계획 A: 되돌릴 sret 0x50
            }
            // 12-09: 큰 플랜 처리(핸들러 rcx, tick, a3, 선수 r9, ctx …) — 진입 때 큰 플랜 태그(핸들러 +H_BIGPLAN · 0.8.0b +0x1BD0 → 0.8.0 +0x1B80)를 a4 에
            0xfa8780 => { let h = r(0x18); a4 = if h >= 0x10000 && h < (1 << 47) { crate::rd::<usize>(h + H_BIGPLAN) } else { usize::MAX };
                if h >= 0x10000 && h < (1 << 47) { if let Some(i) = pidx(r(0)) { PLAN_H[i].store(h, Relaxed); } } } // 12-10 와드: 선수별 핸들러 기억 → 매 틱 태그 표본(sample_plans)
            // 12-09 끝내기 주입: 가장 가까운 구조물(표 rcx, x rdx, y r8 …) — 내 실제 좌표로 부르면 목적지로
            0x1071870 => { if INJ[0].load(Relaxed) != 0 && r(0x10) == INJ[2].load(Relaxed) && r(0x8) == INJ[3].load(Relaxed) {
                *((regs + 0x10) as *mut usize) = INJ[4].load(Relaxed); *((regs + 0x8) as *mut usize) = INJ[5].load(Relaxed); FSTAT[2].fetch_add(1, Relaxed); } }
            // 도착틱 — 내 실제 좌표로 부르면 목적지에서 재고 복귀 때 채널 틱을 더한다.
            // 0.8.0 꼴 = (표A rcx, 표B rdx, 개체 r8, x r9, y [입구 rsp+0x28], 표적 [rsp+0x30]) — 0.8.0b 는 (표 rcx, 개체 rdx, x r8, y r9, 표적 [rsp+0x28])
            0x1086140 => { if INJ[0].load(Relaxed) != 0 && r(0) == INJ[2].load(Relaxed) && crate::rd::<usize>(rsp + 0x28) == INJ[3].load(Relaxed) {
                *(regs as *mut usize) = INJ[4].load(Relaxed); *((rsp + 0x28) as *mut usize) = INJ[5].load(Relaxed); a4 = MARK; FSTAT[3].fetch_add(1, Relaxed); } }
            _ => {}
        }
        push_frame(slot & 15, rsp, [r(0x18), r(0x10), r(0x8), r(0), a4, a5, a6, a7]);
        crate::spells::pf(12, t0); crate::spells::PROF[14].fetch_add(1, Relaxed);
        cont
    }
}
/// 입구에서 14B 이상을 차지하는 명령 길이(push r64 · REX push · sub rsp,imm8/imm32 만 허용). 모르는 명령이면 None(→ 예외 방식으로).
unsafe fn prologue_len(at: usize) -> Option<usize> {
    let b = |i: usize| crate::rd::<u8>(at + i);
    let mut i = 0;
    while i < 14 {
        let c = b(i);
        if (0x50..=0x57).contains(&c) { i += 1; }
        else if c == 0x41 && (0x50..=0x57).contains(&b(i + 1)) { i += 2; }
        else if c == 0x48 && b(i + 1) == 0x83 && b(i + 2) == 0xec { i += 4; }
        else if c == 0x48 && b(i + 1) == 0x81 && b(i + 2) == 0xec { i += 7; }
        // 12-09: mov r64, r64(REX.W 0x48/0x49/0x4c/0x4d · 0x89 · modrm 레지스터끼리) — 위치와 무관. 0x1218240 입구(push×6 · sub rsp,0x38 = 13B 다음 mov r14, r8)
        else if matches!(c, 0x48 | 0x49 | 0x4c | 0x4d) && b(i + 1) == 0x89 && b(i + 2) >= 0xc0 { i += 3; }
        // 12-09 끝내기 주입: mov r64, [r64](modrm mod=00 · rm ≠ SIB/RIP) — 1193cd0 · mov r64, [rsp+disp32] — 115c240 · mov eax, imm32 — 11678a0(다음이 __chkstk 호출이라 그 앞까지)
        else if matches!(c, 0x48 | 0x49 | 0x4c | 0x4d) && b(i + 1) == 0x8b && b(i + 2) < 0x40 && !matches!(b(i + 2) & 7, 4 | 5) { i += 3; }
        else if matches!(c, 0x48 | 0x4c) && b(i + 1) == 0x8b && (b(i + 2) & 0xc7) == 0x84 && b(i + 3) == 0x24 { i += 8; }
        else if c == 0xb8 { i += 5; }
        else { return None; }
    }
    Some(i)
}
/// 칸 slot 에 game+rva 디투어를 건다. 성공하면 입구 명령 길이.
pub unsafe fn det_install(base: usize, slot: usize, rva: usize) -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualAlloc(a: usize, n: usize, t: u32, p: u32) -> usize;
        fn VirtualProtect(a: usize, n: usize, p: u32, o: *mut u32) -> i32;
        fn FlushInstructionCache(h: isize, a: usize, n: usize) -> i32;
    }
    let at = base + rva;
    let n = prologue_len(at)?;
    let mem = VirtualAlloc(0, 4096, 0x3000, 0x40);
    if mem == 0 { return None; }
    let mut c: Vec<u8> = vec![0xB8];
    c.extend_from_slice(&(slot as u32).to_le_bytes()); // mov eax, slot
    c.extend_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); c.extend_from_slice(&(lab_det_common as usize).to_le_bytes());
    let cont = mem + c.len();
    for i in 0..n { c.push(crate::rd::<u8>(at + i)); }
    c.extend_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); c.extend_from_slice(&(at + n).to_le_bytes());
    std::ptr::copy_nonoverlapping(c.as_ptr(), mem as *mut u8, c.len());
    DET_CONT[slot].store(cont, Relaxed);
    let mut old = 0u32;
    if VirtualProtect(at, n, 0x40, &mut old) == 0 { return None; }
    let mut j = vec![0xFF, 0x25, 0, 0, 0, 0]; j.extend_from_slice(&mem.to_le_bytes());
    j.resize(n, 0xCC);
    std::ptr::copy_nonoverlapping(j.as_ptr(), at as *mut u8, n);
    VirtualProtect(at, n, old, &mut old);
    FlushInstructionCache(-1, at, n);
    Some(n)
}

#[no_mangle]
extern "C" fn lab_probe_ret(rax: usize, rdx: usize, r0: usize) -> usize {
    unsafe {
        loop {
            let d = DEPTH.load(Relaxed);
            if d == 0 { LOST.fetch_add(1, Relaxed); std::process::abort(); }
            let f = STK[d - 1];
            DEPTH.store(d - 1, Relaxed);
            if f.rsp + 8 == r0 {
                let t0 = crate::spells::tsc();
                let _ = std::panic::catch_unwind(|| record(f, rax, rdx, r0));
                crate::spells::pf(13, t0);
                return f.ret;
            }
            LOST.fetch_add(1, Relaxed); // 되감기 등으로 남은 옛 칸
        }
    }
}

#[derive(Clone, Default)]
pub struct Ep { pub rva: usize, pub i: usize, pub t0: usize, pub t1: usize, pub n: u64, pub v: [i64; 4] }
pub struct St { pub eps: Vec<Ep>, pub open: std::collections::HashMap<(usize, usize), usize>, pub calls: [u64; 16], pub hits: [u64; 16], pub cd: [usize; 16], pub pend: Vec<(usize, String, usize, usize)> }
pub static ST: Mutex<Option<St>> = Mutex::new(None);
/// 소환사 주문 엔진(12-01 2차, LAB_SPELLS=1)에 넘기는 판단 신호: (rva, 선수, 틱, 값 넷) — 참이 나올 때마다 쌓는다.
pub static SPELLS: AtomicUsize = AtomicUsize::new(0);
pub static MAPPTR: AtomicUsize = AtomicUsize::new(0);
pub static DASHN: [[AtomicUsize; 4]; 16] = [const { [const { AtomicUsize::new(0) }; 4] }; 16];
pub static DASHR: [[AtomicUsize; 4]; 16] = [const { [const { AtomicUsize::new(0) }; 4] }; 16];
pub static AIREACH: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(0) }; 16] }; 16];
pub static AIREACH_T: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(usize::MAX) }; 16] }; 16];
pub static SIG: Mutex<Vec<(usize, usize, usize, [i64; 4])>> = Mutex::new(Vec::new());
pub fn take_sig() -> Vec<(usize, usize, usize, [i64; 4])> { std::mem::take(&mut *SIG.lock().unwrap_or_else(|e| e.into_inner())) }

fn pidx(p: usize) -> Option<usize> { (0..16).find(|&i| p != 0 && crate::ai::PTRS[i].load(Relaxed) == p) }
fn eidx(e: usize) -> Option<usize> { (0..16).find(|&i| e != 0 && ENT[i].load(Relaxed) == e) }

// ── 12-02 점멸 회피: 시전 개시(0.7.4 RE = REPORT tfm2_summoner_spells\RE\2026-12-02_점멸회피-시전개시-기술모양.md) ──
pub fn is_cast(rva: usize) -> bool { matches!(rva, 0x1f4ad50 | 0x1f3ba80 | 0x1f428a0) }
/// 시전 1건: 틱 · 시전자 번호 · 칸(1 스킬1 · 2 스킬2 · 3 궁) · casting_type(칸+0x30) · 입력 kind(0 Target·1 Dir·2 Pos·3 None) · a · b · 효과가 나가기까지 틱(fire) · 모양(지연·속도·명중 반경·범위 반경·여유 방식·꼴)
#[derive(Clone, Copy, Debug, Default)]
pub struct Cast { pub t: usize, pub i: usize, pub k: usize, pub ct: u32, pub kind: u32, pub a: u64, pub b: u64, pub fire: usize, pub shape: [u64; 4], pub margin: u8, pub form: u8, pub got_shape: bool, pub range: u64 }
pub static CASTS: Mutex<Vec<Cast>> = Mutex::new(Vec::new());
pub fn take_casts() -> Vec<Cast> { std::mem::take(&mut *CASTS.lock().unwrap_or_else(|e| e.into_inner())) }
pub static SHAPE_ON: AtomicUsize = AtomicUsize::new(1); // 0 이면 모양 함수(효과 vt+0x278)를 안 부른다(게임 함수 호출 — 문제 생기면 끌 수 있게)
unsafe fn cast_done(f: Fr, rva: usize) {
    let e = f.a[0];
    let Some(i) = eidx(e) else { return }; // 이번 경기 챔피언만(AI 예측·다른 경기 거름)
    let k = match rva { 0x1f4ad50 => 1, 0x1f3ba80 => 2, _ => 3 };
    let (s0, q0) = (f.a[4], f.a[5]);
    let s1: usize = crate::rd(e + 0xd0); let el: usize = crate::rd(e + 0xd8); let q1: usize = crate::rd(e + 0x310);
    let norm = s0 <= 2 && (4..=6).contains(&s1) && el == 0;
    let inst = q1 == q0.wrapping_add(1);
    if !norm && !inst { return; }
    let slot = e + 0x500 + k * 0x38;
    let ct: u32 = crate::rd(slot + 0x30);
    let (kind, a, b, fire) = if norm {
        let den: usize = crate::rd::<usize>(e + 0xe0).max(1); let st: usize = crate::rd(slot + 0x20);
        (crate::rd::<u32>(e + 0xe8), crate::rd::<u64>(e + 0xf0), crate::rd::<u64>(e + 0xf8), st * 100 / den)
    } else {
        let it = crate::rd::<usize>(e + 0x308) + (q1 - 1) * 0x38;
        (crate::rd::<u32>(it + 0x20), crate::rd::<u64>(it + 0x28), crate::rd::<u64>(it + 0x30), crate::rd::<usize>(it + 0x10))
    };
    // 실효 사거리(RE §2-A: 칸+0x10 + 칸+0x18×(레벨−1) + ent+0x430 · 효과 vt+0x228 추가분은 뺌 — 선 길이 추정용)
    let lv: u64 = crate::rd::<u64>(e + 0x648).max(1); let range = crate::rd::<u64>(slot + 0x10).wrapping_add(crate::rd::<u64>(slot + 0x18).wrapping_mul(lv - 1)).wrapping_add(crate::rd::<u64>(e + 0x4a8));
    let mut c = Cast { t: TICK.load(Relaxed), i, k, ct, kind, a, b, fire, range, ..Default::default() };
    if SHAPE_ON.load(Relaxed) != 0 {
        // 모양 명세 getter: 효과 vtable +0x278 (rcx = out 0x28B, rdx = 효과 객체 = Arc + 정렬 머리 + 0x10)
        let arc: usize = crate::rd(slot); let vt: usize = crate::rd(slot + 8);
        if arc >= 0x10000 && arc < (1 << 47) && vt >= 0x10000 && vt < (1 << 47) {
            let align: usize = crate::rd::<usize>(vt + 0x10).max(1);
            let obj = arc + ((align - 1) & !0xF) + 0x10;
            let fp: usize = crate::rd(vt + 0x318);
            if fp >= 0x10000 && fp < (1 << 47) {
                let g: extern "C" fn(*mut u8, usize) = std::mem::transmute(fp);
                let mut out = [0u8; 0x28];
                g(out.as_mut_ptr(), obj);
                let w = |o: usize| u64::from_le_bytes(out[o..o + 8].try_into().unwrap());
                c.shape = [w(0), w(8), w(0x10), w(0x18)]; c.margin = out[0x20]; c.form = out[0x21]; c.got_shape = true;
            }
        }
    }
    let mut q = CASTS.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 4096 { q.push(c); }
}

/// r0 = 복귀 뒤 rsp. lab_ret_stub 가 push 한 rax 는 r0−8 에 있다(여기를 고치면 반환값이 바뀐다 — 12-09 계획 A 만 씀).
unsafe fn record(f: Fr, rax: usize, _rdx: usize, r0: usize) {
    let rva = RVA[f.slot].load(Relaxed);
    let b = (rax & 0xff) != 0;
    // (선수, 판단 참?, 값 넷)
    let (i, hit, v): (Option<usize>, bool, [i64; 4]) = match rva {
        0xfbd7f0 => (pidx(f.a[1]), rax == 3, [rax as i64, 0, 0, 0]),                       // 3 = RunAway(그냥 도망)
        0xf79e40 => {                                                                      // 탈출 중 맞을 피해 합 ≥ 내 HP
            // 12-02 가볍게: c = 이 함수가 받은 챔피언 개체(살아 있는 객체) — 직접 읽기
            let c = f.a[3]; let ok = c >= 0x10000 && c < (1 << 47);
            let hp: usize = if ok { crate::rd(c + 0x6f0) } else { 0 }; let mx: usize = if ok { crate::rd(c + 0x6a8) } else { 1 };
            (pidx(f.a[1]), hp > 0 && rax >= hp, [rax as i64, hp as i64, mx as i64, 0])
        }
        0x1299700 => (pidx(f.a[2]), b, [b as i64, eidx(f.a[5]).map_or(-1, |x| x as i64), 0, 0]), // 다이브: 대상이 먼저 죽나
        0x1052070 => (eidx(f.a[2]), !b, [b as i64, eidx(f.a[3]).map_or(-1, |x| x as i64), 0, 0]), // 도망치는 상대를 못 따라잡음
        0x121f070 => {                                                                       // 잡을 만한 적 있음
            // 12-02 가볍게: s = 이 함수가 방금 채운 반환 칸(sret) — 직접 읽기
            let s = f.a[0]; let ok = s >= 0x10000 && s < (1 << 47);
            let tag = if ok { crate::rd::<usize>(s) as u32 } else { 0 }; let id: usize = if ok { crate::rd(s + 8) } else { 0 };
            (pidx(f.a[3]), tag == 1, [tag as i64, id as i64, 0, 0])
        }
        // 0.8.0: 「적이 기술·돌진 중이거나 투사체 근처」 진단 칸(0.8.0b 0x10d4230 · LAB_BP 로 직접 고를 때만)은 뺐다 —
        // G2 재핀 3방식(12B 9후보 · 구 콜러 2곳의 신 공통 콜리 · AI 구역 유사도 최고 0.47) 모두 실패 = 신 exe 에서 인라인 추정. 엔진(spells.rs)은 안 씀.
        0x109a360 => {                                                                       // AI 의 「이동 칸으로 닿는 거리」 접기: 돌려준 값 ≠ 받은 a2 면 그 칸(a3)은 돌진·이동기(명세 ef5810/1057a20)
            let owner = crate::read_word(f.a[0] + 8).unwrap_or(0); let k = f.a[2];
            if let Some(o) = eidx(owner) { if k < 4 && rax != f.a[1] { DASHN[o][k].fetch_add(1, Relaxed); DASHR[o][k].fetch_max(rax, Relaxed); } }
            (None, false, [0; 4])
        }
        0x118f760 | 0x118f940 => {                                                          // 「거리를 아는 이동기」 칸 포인터(없으면 0) — 명세 1057a20/1057bf0. a2(rdx) = 칸 번호
            let k = f.a[1] & 0xff;
            if rax != 0 { for o in 0..16 { let e = ENT[o].load(Relaxed); if e != 0 && rax >= e + 0x500 && rax < e + 0x500 + 4 * 0x38 { let kk = (rax - e - 0x500) / 0x38; DASHN[o][kk].fetch_add(1, Relaxed); break; } } }
            else if k < 4 { /* 검사 받음(돌진기 아님 또는 쿨) */ }
            if k < 4 { for o in 0..16 { if ENT[o].load(Relaxed) != 0 { let _ = o; } } }
            (None, false, [0; 4])
        }
        0x12964e0 => {                                                                       // 거리표 입구: rcx = 지도 구조체(+0x78 막힘 지도) — 실제 주소 잡기(12-01)
            if MAPPTR.load(Relaxed) == 0 { MAPPTR.store(f.a[0], Relaxed); }
            (None, false, [0; 4])
        }
        0x11a3950 => {                                                                      // AI 의 「대상에게 쓸 수 있는 칸 중 가장 먼 사거리(궁 포함)」 — 사거리 재현 대조용
            if let (Some(a), Some(b2)) = (eidx(f.a[2]), eidx(f.a[3])) { AIREACH[a][b2].store(rax, Relaxed); AIREACH_T[a][b2].store(TICK.load(Relaxed), Relaxed); }
            (None, false, [0; 4])
        }
        0x1f4ad50 | 0x1f3ba80 | 0x1f428a0 => { cast_done(f, rva); (None, false, [0; 4]) }
        // 12-09 텔레포트: 내 도착틱 — 합류 이득 안의 「나」 호출(복귀 base+0x1221cae)만
        // 12-09 계획 A(RE 2026-12-09_합류이득-시뮬결과-도착틱바꿔치기): 걸어서 horizon 밖(원래면 −1)이고 텔레포트 후보면
        // 반환값을 채널 틱으로 바꿔 게임이 「아군만 vs 나 포함(채널 뒤 도착)」 시뮬을 돌리게 한다. horizon 안이면 손대지 않는다(원래 결과 보존).
        0x104e7c0 => {
            let base = crate::GAME_BASE.load(Relaxed);
            if f.ret == base + 0x10517da {
                MYARR.store(rax, Relaxed);
                let d = DEPTH.load(Relaxed);
                if d > 0 { let p = STK[d - 1]; if RVA[p.slot].load(Relaxed) == 0x1051290 { if let Some(i) = pidx(p.a[3]) {
                    let hz = (p.a[7] as u32 as usize).saturating_mul(TPS.load(Relaxed)); let ch = TPSUB[i & 15].load(Relaxed);
                    if ch > 0 && ch <= hz && rax > hz { *((r0 - 8) as *mut usize) = ch; SUBBED.store(i + 1, Relaxed); }
                } } }
            }
            (None, false, [0; 4])
        }
        // 12-09 텔레포트·합류 유체화: 합류 이득 복귀 — v = [sret[0](−1 = 평가 포기), 내 도착틱, horizon 틱, 교전 대상 적 번호]
        0x1051290 => {
            JSTAT[0].fetch_add(1, Relaxed);
            let s = f.a[0]; let sok = s >= 0x10000 && s < (1 << 47);
            // 계획 A: 바꿔치기한 호출이면 결과(+0x30 d_나포함 − d_아군만 · +0x40 f?x/2:0 · +0x48 증분 판정 0 이득/1 손해/2 애매 · +0x49 나 포함 절대 판정)를
            // 읽어 따로 보내고, sret 을 진입 때 모습으로 되돌린 뒤 qword[0] = −1(원래 결과)로 — 호출자 4곳은 −1 이면 다른 칸을 안 읽는다
            let sub = SUBBED.swap(0, Relaxed);
            if sub != 0 && sok {
                let dd = crate::rd::<i64>(s + 0x30); let hx = crate::rd::<i64>(s + 0x40); let vi = crate::rd::<u8>(s + 0x48) as i64; let va = crate::rd::<u8>(s + 0x49) as i64;
                let r0v = crate::rd::<i64>(s);
                for k in 0..10 { *((s + 8 * k) as *mut usize) = SRET_SAVE[k].load(Relaxed); }
                *(s as *mut i64) = -1;
                JSTAT_A[0].fetch_add(1, Relaxed); if r0v == -1 { JSTAT_A[1].fetch_add(1, Relaxed); }
                if SPELLS.load(Relaxed) != 0 && r0v != -1 { let mut q = SIG.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 4096 { q.push((0x12217b1, sub - 1, TICK.load(Relaxed), [dd, vi | (va << 8) | ((f.a[6] as u8 as i64) << 16), hx, eidx(f.a[5]).map_or(-1, |x| x as i64)])); } }
            }
            let r0: i64 = if sok { crate::rd::<i64>(s) } else { 0 };
            if r0 == -1 { JSTAT[1].fetch_add(1, Relaxed); }
            let arr = MYARR.load(Relaxed);
            if arr == usize::MAX { (None, false, [0; 4]) } else {
                JSTAT[2].fetch_add(1, Relaxed);
                let i = pidx(f.a[3]).or_else(|| eidx(f.a[4]));
                if i.is_none() { JSTAT[3].fetch_add(1, Relaxed); }
                let j = eidx(f.a[5]); if j.is_none() { JSTAT[4].fetch_add(1, Relaxed); }
                let hz = (f.a[7] as u32 as usize).saturating_mul(TPS.load(Relaxed));
                (i, true, [r0, arr as i64, hz as i64, j.map_or(-1, |x| x as i64)])
            }
        }
        // 12-09 끝내기 주입: 참가자 술어(.., *a2 = 후보) — 주입 중이고 후보가 나면 참
        // 0.8.0: 술어 = 0x1086f90(구 0x1193cd0 과 입구·거리² 게이트 `0x53d1be5f80` 같음 · 유일 콜러 0x10f3760 == 구 0x11a5df0 명령 동일). ⚠G2 짝 0xfb4800 은 다른 함수
        0x1086f90 => {
            if INJ[0].load(Relaxed) != 0 && f.a[1] >= 0x10000 && f.a[1] < (1 << 47) {
                let me = INJ[1].load(Relaxed); let c = crate::rd::<usize>(f.a[1]);
                if c == me || (me != 0 && c == crate::rd::<usize>(me + 0x640)) { *((r0 - 8) as *mut usize) = 1; FSTAT[1].fetch_add(1, Relaxed); }
            }
            (None, false, [0; 4])
        }
        0x1086140 => {
            if f.a[4] == MARK && rax < 0x3FFF_FFFF_FFFF_FFFF { *((r0 - 8) as *mut usize) = rax.saturating_add(INJ[6].load(Relaxed)).min(0x3FFF_FFFF_FFFF_FFFE); }
            (None, false, [0; 4])
        }
        // 넥서스 마무리 시뮬(out rcx, V rdx, 관점 개체 r8, ctx r9, flag [rsp+0x28]) 복귀: out +0 Some · +8 넥서스 파괴 틱 · +0x10 우리 전멸 틱 · +0x18 공격 챔피언 수
        0x10784f0 => { fin_inject(f); (None, false, [0; 4]) }
        // 12-09: 큰 플랜 전환 — v = [옛 태그, 새 태그]
        0xfa8780 => {
            let h = f.a[0]; let old = f.a[4];
            let new: usize = if h >= 0x10000 && h < (1 << 47) { crate::rd(h + H_BIGPLAN) } else { usize::MAX };
            if old == new || old == usize::MAX || new == usize::MAX { (None, false, [0; 4]) } else {
                TAGTR[old.min(15)][new.min(15)].fetch_add(1, Relaxed);
                (pidx(f.a[3]), true, [old as i64, new as i64, 0, 0])
            }
        }
        _ => (None, b, [rax as i64, 0, 0, 0]),
    };
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(|| St { eps: vec![], open: Default::default(), calls: [0; 16], hits: [0; 16], cd: [0; 16], pend: vec![] });
    st.calls[f.slot] += 1;
    let Some(i) = i else { return };
    if !hit { return; }
    st.hits[f.slot] += 1;
    let t = TICK.load(Relaxed);
    if SPELLS.load(Relaxed) != 0 { let mut q = SIG.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 4096 { q.push((rva, i, t, v)); } }
    let gap = TPS.load(Relaxed) * 2;
    if let Some(&k) = st.open.get(&(f.slot, i)) {
        let e = &mut st.eps[k];
        if e.t1 + gap >= t { e.t1 = t; e.n += 1; if rva == 0xf79e40 && v[0] - v[1] > e.v[0] - e.v[1] { e.v = v; } return; }
    }
    st.eps.push(Ep { rva, i, t0: t, t1: t, n: 1, v });
    let k = st.eps.len() - 1;
    st.open.insert((f.slot, i), k);
    // 개입: 구간이 시작될 때
    // 12-02 가볍게: 환경변수는 처음 한 번만 읽는다
    static ACT: std::sync::OnceLock<Option<(String, usize, usize, Option<usize>)>> = std::sync::OnceLock::new();
    if let Some((act, on, cd_s, team)) = ACT.get_or_init(|| {
        let (Ok(act), Ok(on)) = (std::env::var("LAB_ACT"), std::env::var("LAB_ACT_ON")) else { return None };
        Some((act, usize::from_str_radix(on.trim_start_matches("0x"), 16).unwrap_or(0),
              std::env::var("LAB_ACT_CD").ok().and_then(|x| x.parse::<usize>().ok()).unwrap_or(90),
              std::env::var("LAB_ACT_TEAM").ok().and_then(|x| x.parse::<usize>().ok())))
    }) {
        let (on, cd) = (*on, cd_s * TPS.load(Relaxed));
        // LAB_ACT_TEAM=0|1: 그 팀 선수(0~4 = 블루, 5~9 = 레드)만 주문을 쓴다
        let team_ok = team.map_or(true, |tm| (i >= 5) as usize == tm);
        if on == rva && act != "none" && team_ok && (st.cd[i] == 0 || t >= st.cd[i]) {
            let tgt = if act == "ignite" { v[1] } else { i as i64 };
            if tgt >= 0 { st.cd[i] = t + cd; st.pend.push((i, act.clone(), tgt as usize, t)); }
        }
    }
}

/// 틱 사이에: 쌓인 개입을 게임 명령으로 바꿔 돌려준다(선수, 명령 단어들).
pub fn take_pending(maxhp: &dyn Fn(usize) -> usize) -> Vec<(usize, Vec<String>)> {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_mut() else { return vec![] };
    let tps = TPS.load(Relaxed);
    st.pend.drain(..).map(|(i, act, tgt, _)| {
        let w: Vec<String> = match act.as_str() {
            "heal" => vec!["heal".into(), i.to_string(), (maxhp(i) * 20 / 100).to_string()],          // 회복: 최대 HP 20%
            "tiny" => vec!["heal".into(), i.to_string(), "1".into()],                                 // 대조군: HP 1 회복(뜻 없는 흔들기)
            "shield" => vec!["shield".into(), i.to_string(), (maxhp(i) * 25 / 100).to_string(), (3 * tps).to_string()], // 방어막: 25% · 3초
            "ignite" => vec!["dmg".into(), i.to_string(), tgt.to_string(), "0".into(), (maxhp(tgt) * 15 / 100).to_string()], // 점화 흉내: 대상 최대 HP 15% 마법 피해 한 번
            _ => vec![],
        };
        (i, w)
    }).filter(|(_, w)| !w.is_empty()).collect()
}

/// 같은 팀 끝내기 후보가 있으면 원본(트램폴린)을 flag 0 으로 다시 불러 「나 포함」(그리고 필요하면 「나 없이」) 결과를 신호로 보낸다. 게임 결과(out)는 손대지 않는다.
unsafe fn fin_inject(f: Fr) {
    if INJ[0].load(Relaxed) != 0 || SPELLS.load(Relaxed) == 0 { return; }
    let ent = f.a[2]; if ent < 0x10000 || ent >= (1 << 47) { return; }
    // 0.8.0: 관점(r8) = 선수 구조체(팀 +PLAYER_TEAM u64). 후보 i 의 팀도 **선수 포인터**(ai::PTRS[i])에서 읽는다 —
    // 0.8.0b 는 개체 포인터(ENT[i] · 원소 0x788B 표)의 +0x880 을 읽었는데 그 칸은 개체 원소 밖이다(소환사 주문 RE 2026-12-09_0.8.0-재핀판정 §3).
    let Some(team) = crate::read_word(ent + PLAYER_TEAM) else { return }; if team > 1 { return; }
    let t = TICK.load(Relaxed);
    let last = FIN_LAST[team].load(Relaxed); if last != 0 && t + 1 < last + 15 { return; }
    let Some(i) = (0..16).find(|&i| { let e = ENT[i].load(Relaxed); let p = crate::ai::PTRS[i].load(Relaxed);
        FIN[i].load(Relaxed) > 0 && e >= 0x10000 && p >= 0x10000 && crate::read_word(p + PLAYER_TEAM) == Some(team) }) else { return };
    FIN_LAST[team].store(t + 1, Relaxed);
    let cont = DET_CONT[f.slot].load(Relaxed); if cont == 0 { return; }
    let g: extern "C" fn(*mut u64, usize, usize, usize, usize) -> usize = std::mem::transmute(cont);
    let me = ENT[i].load(Relaxed);
    let rd_out = |o: &[u64; 16]| -> [i64; 2] { if o[0] as u32 == 1 && (o[3] & 0xff) != 0 && o[1] < 0x3FFF_FFFF_FFFF_FFFF { [o[1] as i64, o[2].min(0x3FFF_FFFF_FFFF_FFFF) as i64] } else { [-1, -1] } };
    let mut w = [0u64; 16];
    INJ[1].store(me, Relaxed); INJ[2].store(crate::rd::<usize>(me + 0x6e0), Relaxed); INJ[3].store(crate::rd::<usize>(me + 0x6e8), Relaxed);
    INJ[4].store(FINX[i].load(Relaxed), Relaxed); INJ[5].store(FINY[i].load(Relaxed), Relaxed); INJ[6].store(FIN[i].load(Relaxed), Relaxed);
    INJ[0].store(1, Relaxed);
    g(w.as_mut_ptr(), f.a[1], ent, f.a[3], 0);
    INJ[0].store(0, Relaxed);
    FSTAT[0].fetch_add(1, Relaxed);
    let wv = rd_out(&w);
    // 나 없이 = 게임이 방금 flag 0 으로 돌린 결과면 그대로, 아니면 한 번 더
    let bv = if f.a[4] & 0xff == 0 { let s = f.a[0]; if s >= 0x10000 && s < (1 << 47) { let mut o = [0u64; 16]; for k in 0..4 { o[k] = crate::rd(s + 8 * k); } rd_out(&o) } else { [-1, -1] } }
             else { let mut o = [0u64; 16]; g(o.as_mut_ptr(), f.a[1], ent, f.a[3], 0); FSTAT[4].fetch_add(1, Relaxed); rd_out(&o) };
    let gs = f.a[0]; let gw: [i64; 4] = if gs >= 0x10000 && gs < (1 << 47) { [0, 1, 2, 3].map(|k| crate::rd::<i64>(gs + 8 * k)) } else { [-9; 4] };
    let mut q = SIG.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 4096 { q.push((0x11678a1, i, t, [wv[0], wv[1], bv[0], bv[1]]));
        if FINRAW.load(Relaxed) != 0 { q.push((0x11678a2, i, t, [w[0] as i64, w[1] as i64, w[2] as i64, w[3] as i64])); q.push((0x11678a3, i, t, gw)); q.push((0x11678a4, i, t, [f.a[4] as i64 & 0xff, f.a[1] as i64, 0, 0])); } }
}

pub fn dump(out: &mut String) {
    use std::fmt::Write;
    let g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_ref() else { return };
    for e in &st.eps { let _ = writeln!(out, "{{\"t\":\"pe\",\"rva\":\"{:x}\",\"i\":{},\"t0\":{},\"t1\":{},\"n\":{},\"v\":{:?}}}", e.rva, e.i, e.t0, e.t1, e.n, e.v); }
    for i in 0..16 { for k in 0..4 { let n = DASHN[i][k].load(Relaxed); if n > 0 { let _ = writeln!(out, "{{\"t\":\"dash\",\"i\":{i},\"k\":{k},\"n\":{n},\"r\":{}}}", DASHR[i][k].load(Relaxed)); } } }
    { let tr: Vec<String> = (0..16).flat_map(|a| (0..16).map(move |b| (a, b))).filter_map(|(a, b)| { let n = TAGTR[a][b].load(Relaxed); if n > 0 { Some(format!("[{a},{b},{n}]")) } else { None } }).collect();
      let _ = writeln!(out, "{{\"t\":\"plantr\",\"tr\":[{}],\"join\":{:?},\"fin\":{:?}}}", tr.join(","), (0..5).map(|k| JSTAT[k].load(Relaxed)).collect::<Vec<_>>(), (0..5).map(|k| FSTAT[k].load(Relaxed)).collect::<Vec<_>>()); }
    { let p: Vec<String> = (0..10).map(|i| format!("[{}]", (0..3).map(|ph| format!("{:?}", (0..16).map(|g| PTIME[i][ph][g].load(Relaxed)).collect::<Vec<_>>())).collect::<Vec<_>>().join(","))).collect();
      let _ = writeln!(out, "{{\"t\":\"plantime\",\"p\":[{}]}}", p.join(",")); }
    let _ = writeln!(out, "{{\"t\":\"pc\",\"rva\":[{}],\"calls\":{:?},\"hits\":{:?},\"lost\":{},\"tps\":{}}}",
        (0..16).map(|s| format!("\"{:x}\"", RVA[s].load(Relaxed))).collect::<Vec<_>>().join(","), st.calls, st.hits, LOST.load(Relaxed), TPS.load(Relaxed));
}
