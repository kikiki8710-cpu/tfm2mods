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
pub static RVA: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];

#[derive(Clone, Copy)]
struct Fr { slot: usize, ret: usize, rsp: usize, a: [usize; 6] }
const FR0: Fr = Fr { slot: 0, ret: 0, rsp: 0, a: [0; 6] };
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
    push_frame(slot, rsp, [g(0x80), g(0x88), g(0xb8), g(0xc0), crate::rd(rsp + 0x28), crate::rd(rsp + 0x30)]);
}
/// 함수 입구에서: (칸, 복귀 주소가 있는 스택 자리, 인자 여섯)을 쌓고 복귀 주소를 스텁으로 바꾼다. 할당·잠금 금지.
unsafe fn push_frame(slot: usize, rsp: usize, a: [usize; 6]) {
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
pub static DET_CONT: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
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
        let cont = DET_CONT[slot & 7].load(Relaxed);
        let tid: usize;
        std::arch::asm!("mov {}, gs:[0x48]", out(reg) tid);
        if tid != DET_TID.load(Relaxed) { return cont; }
        crate::BP_HITS[slot & 7].fetch_add(1, Relaxed);
        if ON.load(Relaxed) == 0 { return cont; }
        let r = |o: usize| crate::rd::<usize>(regs + o);
        let rsp = regs + 0x28;
        // 12-02 점멸 회피: 시전 개시 함수(스킬1·스킬2·궁)는 입구의 행동 상태(ent+0x70)·즉시 대기열 길이(ent+0x2b0)를 a4·a5 에(반환 때 「실제로 시작했나」 판정)
        let (a4, a5) = if is_cast(RVA[slot & 7].load(Relaxed)) { let e = r(0x18); if eidx(e).is_some() { (crate::rd::<usize>(e + 0x70), crate::rd::<usize>(e + 0x2b0)) } else { (usize::MAX, 0) } } else { (crate::rd(rsp + 0x28), crate::rd(rsp + 0x30)) };
        push_frame(slot & 7, rsp, [r(0x18), r(0x10), r(0x8), r(0), a4, a5]);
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
                let _ = std::panic::catch_unwind(|| record(f, rax, rdx));
                crate::spells::pf(13, t0);
                return f.ret;
            }
            LOST.fetch_add(1, Relaxed); // 되감기 등으로 남은 옛 칸
        }
    }
}

#[derive(Clone, Default)]
pub struct Ep { pub rva: usize, pub i: usize, pub t0: usize, pub t1: usize, pub n: u64, pub v: [i64; 4] }
pub struct St { pub eps: Vec<Ep>, pub open: std::collections::HashMap<(usize, usize), usize>, pub calls: [u64; 8], pub hits: [u64; 8], pub cd: [usize; 16], pub pend: Vec<(usize, String, usize, usize)> }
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
pub fn is_cast(rva: usize) -> bool { matches!(rva, 0x1be33f0 | 0x1bd3560 | 0x1be1e80) }
/// 시전 1건: 틱 · 시전자 번호 · 칸(1 스킬1 · 2 스킬2 · 3 궁) · casting_type(칸+0x30) · 입력 kind(0 Target·1 Dir·2 Pos·3 None) · a · b · 효과가 나가기까지 틱(fire) · 모양(지연·속도·명중 반경·범위 반경·여유 방식·꼴)
#[derive(Clone, Copy, Debug, Default)]
pub struct Cast { pub t: usize, pub i: usize, pub k: usize, pub ct: u32, pub kind: u32, pub a: u64, pub b: u64, pub fire: usize, pub shape: [u64; 4], pub margin: u8, pub form: u8, pub got_shape: bool, pub range: u64 }
pub static CASTS: Mutex<Vec<Cast>> = Mutex::new(Vec::new());
pub fn take_casts() -> Vec<Cast> { std::mem::take(&mut *CASTS.lock().unwrap_or_else(|e| e.into_inner())) }
pub static SHAPE_ON: AtomicUsize = AtomicUsize::new(1); // 0 이면 모양 함수(효과 vt+0x278)를 안 부른다(게임 함수 호출 — 문제 생기면 끌 수 있게)
unsafe fn cast_done(f: Fr, rva: usize) {
    let e = f.a[0];
    let Some(i) = eidx(e) else { return }; // 이번 경기 챔피언만(AI 예측·다른 경기 거름)
    let k = match rva { 0x1be33f0 => 1, 0x1bd3560 => 2, _ => 3 };
    let (s0, q0) = (f.a[4], f.a[5]);
    let s1: usize = crate::rd(e + 0x70); let el: usize = crate::rd(e + 0x78); let q1: usize = crate::rd(e + 0x2b0);
    let norm = s0 <= 2 && (4..=6).contains(&s1) && el == 0;
    let inst = q1 == q0.wrapping_add(1);
    if !norm && !inst { return; }
    let slot = e + 0x488 + k * 0x38;
    let ct: u32 = crate::rd(slot + 0x30);
    let (kind, a, b, fire) = if norm {
        let den: usize = crate::rd::<usize>(e + 0x80).max(1); let st: usize = crate::rd(slot + 0x20);
        (crate::rd::<u32>(e + 0x88), crate::rd::<u64>(e + 0x90), crate::rd::<u64>(e + 0x98), st * 100 / den)
    } else {
        let it = crate::rd::<usize>(e + 0x2a8) + (q1 - 1) * 0x38;
        (crate::rd::<u32>(it + 0x20), crate::rd::<u64>(it + 0x28), crate::rd::<u64>(it + 0x30), crate::rd::<usize>(it + 0x10))
    };
    // 실효 사거리(RE §2-A: 칸+0x10 + 칸+0x18×(레벨−1) + ent+0x430 · 효과 vt+0x228 추가분은 뺌 — 선 길이 추정용)
    let lv: u64 = crate::rd::<u64>(e + 0x5c0).max(1); let range = crate::rd::<u64>(slot + 0x10).wrapping_add(crate::rd::<u64>(slot + 0x18).wrapping_mul(lv - 1)).wrapping_add(crate::rd::<u64>(e + 0x430));
    let mut c = Cast { t: TICK.load(Relaxed), i, k, ct, kind, a, b, fire, range, ..Default::default() };
    if SHAPE_ON.load(Relaxed) != 0 {
        // 모양 명세 getter: 효과 vtable +0x278 (rcx = out 0x28B, rdx = 효과 객체 = Arc + 정렬 머리 + 0x10)
        let arc: usize = crate::rd(slot); let vt: usize = crate::rd(slot + 8);
        if arc >= 0x10000 && arc < (1 << 47) && vt >= 0x10000 && vt < (1 << 47) {
            let align: usize = crate::rd::<usize>(vt + 0x10).max(1);
            let obj = arc + ((align - 1) & !0xF) + 0x10;
            let fp: usize = crate::rd(vt + 0x278);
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

unsafe fn record(f: Fr, rax: usize, _rdx: usize) {
    let rva = RVA[f.slot].load(Relaxed);
    let b = (rax & 0xff) != 0;
    // (선수, 판단 참?, 값 넷)
    let (i, hit, v): (Option<usize>, bool, [i64; 4]) = match rva {
        0xe76400 => (pidx(f.a[1]), rax == 3, [rax as i64, 0, 0, 0]),                       // 3 = RunAway(그냥 도망)
        0x10365d0 => {                                                                      // 탈출 중 맞을 피해 합 ≥ 내 HP
            // 12-02 가볍게: c = 이 함수가 받은 챔피언 개체(살아 있는 객체) — 직접 읽기
            let c = f.a[3]; let ok = c >= 0x10000 && c < (1 << 47);
            let hp: usize = if ok { crate::rd(c + 0x668) } else { 0 }; let mx: usize = if ok { crate::rd(c + 0x620) } else { 1 };
            (pidx(f.a[1]), hp > 0 && rax >= hp, [rax as i64, hp as i64, mx as i64, 0])
        }
        0x107f4a0 => (pidx(f.a[2]), b, [b as i64, eidx(f.a[5]).map_or(-1, |x| x as i64), 0, 0]), // 다이브: 대상이 먼저 죽나
        0x116b920 => (eidx(f.a[2]), !b, [b as i64, eidx(f.a[3]).map_or(-1, |x| x as i64), 0, 0]), // 도망치는 상대를 못 따라잡음
        0xf26450 => {                                                                       // 잡을 만한 적 있음
            // 12-02 가볍게: s = 이 함수가 방금 채운 반환 칸(sret) — 직접 읽기
            let s = f.a[0]; let ok = s >= 0x10000 && s < (1 << 47);
            let tag = if ok { crate::rd::<usize>(s) as u32 } else { 0 }; let id: usize = if ok { crate::rd(s + 8) } else { 0 };
            (pidx(f.a[3]), tag == 1, [tag as i64, id as i64, 0, 0])
        }
        0x10e82d0 => (pidx(f.a[0]), b, [b as i64, 0, 0, 0]),                               // 적이 기술·돌진 중이거나 투사체 근처
        0xef5810 => {                                                                       // AI 의 「이동 칸으로 닿는 거리」 접기: 돌려준 값 ≠ 받은 a2 면 그 칸(a3)은 돌진·이동기(명세 ef5810/1057a20)
            let owner = crate::read_word(f.a[0] + 8).unwrap_or(0); let k = f.a[2];
            if let Some(o) = eidx(owner) { if k < 4 && rax != f.a[1] { DASHN[o][k].fetch_add(1, Relaxed); DASHR[o][k].fetch_max(rax, Relaxed); } }
            (None, false, [0; 4])
        }
        0x1057a20 | 0x1057bf0 => {                                                          // 「거리를 아는 이동기」 칸 포인터(없으면 0) — 명세 1057a20/1057bf0. a2(rdx) = 칸 번호
            let k = f.a[1] & 0xff;
            if rax != 0 { for o in 0..16 { let e = ENT[o].load(Relaxed); if e != 0 && rax >= e + 0x488 && rax < e + 0x488 + 4 * 0x38 { let kk = (rax - e - 0x488) / 0x38; DASHN[o][kk].fetch_add(1, Relaxed); break; } } }
            else if k < 4 { /* 검사 받음(돌진기 아님 또는 쿨) */ }
            if k < 4 { for o in 0..16 { if ENT[o].load(Relaxed) != 0 { let _ = o; } } }
            (None, false, [0; 4])
        }
        0xf25c30 => {                                                                       // 거리표 입구: rcx = 지도 구조체(+0x78 막힘 지도) — 실제 주소 잡기(12-01)
            if MAPPTR.load(Relaxed) == 0 { MAPPTR.store(f.a[0], Relaxed); }
            (None, false, [0; 4])
        }
        0x1082a90 => {                                                                      // AI 의 「대상에게 쓸 수 있는 칸 중 가장 먼 사거리(궁 포함)」 — 사거리 재현 대조용
            if let (Some(a), Some(b2)) = (eidx(f.a[2]), eidx(f.a[3])) { AIREACH[a][b2].store(rax, Relaxed); AIREACH_T[a][b2].store(TICK.load(Relaxed), Relaxed); }
            (None, false, [0; 4])
        }
        0x1be33f0 | 0x1bd3560 | 0x1be1e80 => { cast_done(f, rva); (None, false, [0; 4]) }
        _ => (None, b, [rax as i64, 0, 0, 0]),
    };
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(|| St { eps: vec![], open: Default::default(), calls: [0; 8], hits: [0; 8], cd: [0; 16], pend: vec![] });
    st.calls[f.slot] += 1;
    let Some(i) = i else { return };
    if !hit { return; }
    st.hits[f.slot] += 1;
    let t = TICK.load(Relaxed);
    if SPELLS.load(Relaxed) != 0 { let mut q = SIG.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 4096 { q.push((rva, i, t, v)); } }
    let gap = TPS.load(Relaxed) * 2;
    if let Some(&k) = st.open.get(&(f.slot, i)) {
        let e = &mut st.eps[k];
        if e.t1 + gap >= t { e.t1 = t; e.n += 1; if rva == 0x10365d0 && v[0] - v[1] > e.v[0] - e.v[1] { e.v = v; } return; }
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

pub fn dump(out: &mut String) {
    use std::fmt::Write;
    let g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_ref() else { return };
    for e in &st.eps { let _ = writeln!(out, "{{\"t\":\"pe\",\"rva\":\"{:x}\",\"i\":{},\"t0\":{},\"t1\":{},\"n\":{},\"v\":{:?}}}", e.rva, e.i, e.t0, e.t1, e.n, e.v); }
    for i in 0..16 { for k in 0..4 { let n = DASHN[i][k].load(Relaxed); if n > 0 { let _ = writeln!(out, "{{\"t\":\"dash\",\"i\":{i},\"k\":{k},\"n\":{n},\"r\":{}}}", DASHR[i][k].load(Relaxed)); } } }
    let _ = writeln!(out, "{{\"t\":\"pc\",\"rva\":[{}],\"calls\":{:?},\"hits\":{:?},\"lost\":{},\"tps\":{}}}",
        (0..8).map(|s| format!("\"{:x}\"", RVA[s].load(Relaxed))).collect::<Vec<_>>().join(","), st.calls, st.hits, LOST.load(Relaxed), TPS.load(Relaxed));
}
