//! 게임 AI 판단 함수의 반환값 잡기(소환사 주문 시점 신호) — 계산기 probe.rs 의 입구 점프(디투어) 방식을 옮긴 것.
//! 0.8.0 정식 RVA(12-09 마이그 · 0.8.0b 값·근거 = REPORT tfm2_summoner_spells\RE\2026-12-09_0.8.0-재핀판정.md).
//! ⚠엔진(engine.rs)은 신호를 이 RVAS 값으로 구분한다 → 주소를 바꾸면 tools/port_engine.py 의 ADDR 표도 같이 바꿀 것.
//! 계산기와 다른 점: 게임은 경기 계산을 여러 스레드에서 돌릴 수 있다 → 프레임 스택·신호·선수/개체 포인터 표·텔레포트 주입 상태를 **스레드별**로 둔다.
//! 이 스레드가 우리 엔진이 도는 경기가 아니면(개체 표가 비어 있음) 어느 훅도 아무것도 하지 않고 지나간다.
//! 입구 명령을 모르면(다른 모드가 이미 고쳤거나 버전이 다르면) 그 함수는 걸지 않는다(신호만 빠지고 게임은 그대로).
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub static GAME_BASE: AtomicUsize = AtomicUsize::new(0);
/// 칸 순서 = 설치 순서. 0~3 판단 신호 · 4~6 시전 개시(스킬1·스킬2·궁 — 점멸 회피) ·
/// 7~13 = 12-09 텔레포트: 합류 이득 · 내 도착틱 · 큰 플랜 처리 · 넥서스 마무리 시뮬 · 참가자 술어 · 가장 가까운 구조물 · 도착틱(끝내기 주입)
pub const RVAS: [usize; 14] = [0xfbd7f0, 0xf79e40, 0x1052070, 0x121f070, 0x1f4ad50, 0x1f3ba80, 0x1f428a0,
    0x1051290, 0x104e7c0, 0xfa8780, 0x10784f0, 0x1086f90, 0x1071870, 0x1086140];
/// 합류 이득 안의 「나」 도착틱 호출 복귀 주소(0x104e7c0 을 0x1051290 이 두 번째로 부른 자리 · 0.8.0b 0x1221cae)
const RET_MYARR: usize = 0x10517da;
/// 선수(world vt+0x180) 팀 칸 u64 0/1 — 0.8.0 +0x940(0.8.0b +0x880 · 0.7.4 +0x820)
pub const PLAYER_TEAM: usize = 0x940;
/// 큰 플랜 처리 핸들러의 큰 플랜 태그 칸 — 0.8.0 +0x1B80(0.8.0b +0x1BD0 · 이름 게터 0x10a7880 인자)
const H_BIGPLAN: usize = 0x1b80;
pub fn is_cast(rva: usize) -> bool { matches!(rva, 0x1f4ad50 | 0x1f3ba80 | 0x1f428a0) }
pub static AIREACH: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(0) }; 16] }; 16]; // 계산기 진단용(게임에선 안 씀)
pub static AIREACH_T: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(usize::MAX) }; 16] }; 16];
/// 계산기 진단(주입 시뮬 원본 out 도 신호로) — 게임에선 엔진 dbg 가 꺼져 있어 안 씀
pub static FINRAW: AtomicUsize = AtomicUsize::new(0);
static MOD_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
pub fn set_mod_dir(p: std::path::PathBuf) { let _ = MOD_DIR.set(p); }
pub fn mod_file(name: &str) -> Option<String> { MOD_DIR.get().map(|d| d.join(name).to_string_lossy().into_owned()) }
const TPS: usize = 60;
const MARK: usize = 0x7EED_F1F1_0000_0001;

#[derive(Clone, Copy)]
struct Fr { slot: usize, ret: usize, rsp: usize, a: [usize; 8] }
struct Tls {
    tick: usize, ptrs: [usize; 16], ents: [usize; 16], sig: Vec<(usize, usize, usize, [i64; 4])>, stk: Vec<Fr>, casts: Vec<Cast>,
    // 12-09 텔레포트(계산기 probe.rs 의 전역을 스레드별로)
    myarr: usize, subbed: usize, sret: [usize; 10], inj: [usize; 7], fin_last: [usize; 2],
    /// 엔진이 매 틱 쓰는 칸: [0] TPSUB(합류 채널 틱) · [1] FIN(끝내기 채널 틱) · [2] FINX · [3] FINY
    arr: [[usize; 16]; 4],
}
impl Default for Tls {
    fn default() -> Self { Tls { tick: 0, ptrs: [0; 16], ents: [0; 16], sig: vec![], stk: vec![], casts: vec![], myarr: usize::MAX, subbed: 0, sret: [0; 10], inj: [0; 7], fin_last: [0; 2], arr: [[0; 16]; 4] } }
}
thread_local! { static T: RefCell<Tls> = RefCell::new(Tls::default()); }

/// 엔진(계산기 코드 사본)이 `crate::hooks::TPSUB[i].store(v, Relaxed)` 로 쓰는 칸 — 이 스레드의 표에 쓴다(계산기는 전역 AtomicUsize)
pub struct Slot(usize, usize);
impl Slot {
    pub fn store(&self, v: usize, _o: std::sync::atomic::Ordering) { let _ = T.try_with(|t| { if let Ok(mut t) = t.try_borrow_mut() { t.arr[self.0][self.1] = v; } }); }
    pub fn load(&self, _o: std::sync::atomic::Ordering) -> usize { T.try_with(|t| t.try_borrow().map_or(0, |t| t.arr[self.0][self.1])).unwrap_or(0) }
}
const fn slots(k: usize) -> [Slot; 16] {
    [Slot(k, 0), Slot(k, 1), Slot(k, 2), Slot(k, 3), Slot(k, 4), Slot(k, 5), Slot(k, 6), Slot(k, 7), Slot(k, 8), Slot(k, 9), Slot(k, 10), Slot(k, 11), Slot(k, 12), Slot(k, 13), Slot(k, 14), Slot(k, 15)]
}
pub static TPSUB: [Slot; 16] = slots(0);
pub static FIN: [Slot; 16] = slots(1);
pub static FINX: [Slot; 16] = slots(2);
pub static FINY: [Slot; 16] = slots(3);

pub fn tick() -> usize { T.with(|t| t.borrow().tick) }
pub fn ent(k: usize) -> usize { T.with(|t| t.borrow().ents[k & 15]) }
/// 이번 틱 선수·개체 포인터 표(경기 훅 on_match_tick 에서 — AI 판단 함수 인자를 선수 번호로 바꾸는 데 쓴다)
pub fn set_tick(tick: usize, ptrs: [usize; 16], ents: [usize; 16]) { T.with(|t| { let mut t = t.borrow_mut(); t.tick = tick; t.ptrs = ptrs; t.ents = ents; }); }
pub fn take_sig() -> Vec<(usize, usize, usize, [i64; 4])> { T.with(|t| std::mem::take(&mut t.borrow_mut().sig)) }
/// 경기 시작: 신호·시전·텔레포트 칸을 비운다
pub fn clear() { T.with(|t| { let mut t = t.borrow_mut(); t.sig.clear(); t.casts.clear(); t.arr = [[0; 16]; 4]; t.fin_last = [0; 2]; t.inj = [0; 7]; t.subbed = 0; }); }
pub fn take_casts() -> Vec<Cast> { T.with(|t| std::mem::take(&mut t.borrow_mut().casts)) }

pub fn read_word(a: usize) -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" { fn ReadProcessMemory(h: isize, a: usize, b: *mut usize, n: usize, r: *mut usize) -> i32; }
    let (mut v, mut n) = (0usize, 0usize);
    if unsafe { ReadProcessMemory(-1, a, &mut v, 8, &mut n) } != 0 && n == 8 { Some(v) } else { None }
}
pub unsafe fn rd<T: Copy>(a: usize) -> T { std::ptr::read_unaligned(a as *const T) }
fn ok_ptr(p: usize) -> bool { p >= 0x10000 && p < (1 << 47) }

std::arch::global_asm!(
    ".globl ssp_ret_stub",
    "ssp_ret_stub:",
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
    f = sym ssp_probe_ret,
);
std::arch::global_asm!(
    ".globl ssp_det_common",
    "ssp_det_common:",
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
    f = sym ssp_det_enter,
);
extern "C" { fn ssp_ret_stub(); fn ssp_det_common(); }
static CONT: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static CALLS: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
pub static HITS: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];

/// regs: +0 r9 · +8 r8 · +0x10 rdx · +0x18 rcx · +0x20 칸 · +0x28 = 입구 rsp(복귀 주소 자리)
#[no_mangle]
extern "C" fn ssp_det_enter(slot: usize, regs: usize) -> usize {
    let slot = slot & 15;
    let cont = CONT[slot].load(Relaxed);
    let _ = std::panic::catch_unwind(|| unsafe {
        let r = |o: usize| rd::<usize>(regs + o);
        let w = |o: usize, v: usize| *((regs + o) as *mut usize) = v;
        let rsp = regs + 0x28;
        let rva = RVAS[slot];
        // 우리 엔진이 도는 경기의 스레드만(개체 표가 비면 그냥 지나감)
        let Ok(Some(ents)) = T.try_with(|t| t.try_borrow().ok().map(|t| t.ents)) else { return };
        if ents.iter().all(|&e| e == 0) { return; }
        let (mut a4, a5) = if is_cast(rva) {
            // 12-02 점멸 회피: 시전 개시 함수는 이번 경기 챔피언일 때만 · 입구의 행동 상태(ent+0xd0)·즉시 대기열 길이(ent+0x310)를 a4·a5 에
            let e = r(0x18);
            if !crate::spcfg::c().dodge_on { return; }
            if e == 0 || !ents.contains(&e) { return; }
            (rd::<usize>(e + 0xd0), rd::<usize>(e + 0x310))
        } else { (rd(rsp + 0x28), rd(rsp + 0x30)) };
        let (mut a6, mut a7) = (rd::<usize>(rsp + 0x38), rd::<usize>(rsp + 0x40));
        let mut skip = false;
        match rva {
            // 12-09 합류 이득(sret, a2, ctx, 선수, 내 챔피언 +0x28, 교전 대상 적 +0x30, 핸들러 +0x38, bool a8 +0x40, horizon초 a9 +0x48)
            0x1051290 => {
                a6 = rd(rsp + 0x40); a7 = rd(rsp + 0x48);
                let s = r(0x18);
                let _ = T.try_with(|t| { if let Ok(mut t) = t.try_borrow_mut() { t.myarr = usize::MAX; t.subbed = 0; if ok_ptr(s) { for k in 0..10 { t.sret[k] = rd::<usize>(s + 8 * k); } } } });
            }
            // 큰 플랜 처리(핸들러 rcx …) — 진입 때 큰 플랜 태그(핸들러 +H_BIGPLAN)
            0xfa8780 => { let h = r(0x18); a4 = if ok_ptr(h) { rd::<usize>(h + H_BIGPLAN) } else { usize::MAX }; }
            // 끝내기 주입 중: 가장 가까운 구조물(표 rcx, x rdx, y r8) — 내 실제 좌표로 부르면 목적지로
            0x1071870 | 0x1086140 | 0x1086f90 | 0x10784f0 => {
                let inj = T.try_with(|t| t.try_borrow().map_or([0; 7], |t| t.inj)).unwrap_or([0; 7]);
                if inj[0] == 0 { skip = rva != 0x10784f0; } // 주입 중이 아니면 이 셋은 기록할 게 없다(입구만 지나감)
                else if rva == 0x1071870 && r(0x10) == inj[2] && r(0x8) == inj[3] { w(0x10, inj[4]); w(0x8, inj[5]); }
                // 도착틱 — 내 실제 좌표로 부르면 목적지에서 재고 복귀 때 채널 틱을 더한다.
                // 0.8.0 꼴 = (표A rcx, 표B rdx, 개체 r8, x r9, y [입구 rsp+0x28], 표적 [rsp+0x30]) — 0.8.0b 는 (표 rcx, 개체 rdx, x r8, y r9, 표적 [rsp+0x28])
                else if rva == 0x1086140 && r(0) == inj[2] && rd::<usize>(rsp + 0x28) == inj[3] { w(0, inj[4]); *((rsp + 0x28) as *mut usize) = inj[5]; a4 = MARK; }
            }
            _ => {}
        }
        if skip { return; }
        let f = Fr { slot, ret: rd(rsp), rsp, a: [r(0x18), r(0x10), r(0x8), r(0), a4, a5, a6, a7] };
        let ok = T.try_with(|t| { let Ok(mut t) = t.try_borrow_mut() else { return false }; if t.stk.len() >= 1024 { return false; } t.stk.push(f); true }).unwrap_or(false);
        if ok { *(rsp as *mut usize) = ssp_ret_stub as usize; }
    });
    cont
}
#[no_mangle]
extern "C" fn ssp_probe_ret(rax: usize, rdx: usize, r0: usize) -> usize {
    loop {
        let f = T.with(|t| t.borrow_mut().stk.pop());
        let Some(f) = f else { std::process::abort() }; // 복귀 주소를 바꿨는데 기록이 없음 = 돌아갈 곳을 모름
        if f.rsp + 8 == r0 { let _ = std::panic::catch_unwind(|| unsafe { record(f, rax, rdx, r0) }); return f.ret; }
        // 되감기 등으로 남은 옛 칸은 버린다
    }
}
fn push_sig(rva: usize, i: usize, v: [i64; 4]) { let _ = T.try_with(|t| { if let Ok(mut t) = t.try_borrow_mut() { let tk = t.tick; if t.sig.len() < 4096 { t.sig.push((rva, i, tk, v)); } } }); }
/// r0 = 복귀 뒤 rsp. ssp_ret_stub 가 push 한 rax 는 r0−8 에 있다(여기를 고치면 반환값이 바뀐다 — 12-09 텔레포트만 씀).
unsafe fn record(f: Fr, rax: usize, _rdx: usize, r0: usize) {
    CALLS[f.slot].fetch_add(1, Relaxed);
    let (ptrs, ents) = T.with(|t| { let t = t.borrow(); (t.ptrs, t.ents) });
    let pidx = |p: usize| (0..16).find(|&i| p != 0 && ptrs[i] == p);
    let eidx = |e: usize| (0..16).find(|&i| e != 0 && ents[i] == e);
    let b = (rax & 0xff) != 0;
    let set_ret = |v: usize| *((r0 - 8) as *mut usize) = v;
    let (i, hit, v): (Option<usize>, bool, [i64; 4]) = match RVAS[f.slot] {
        0xfbd7f0 => (pidx(f.a[1]), rax == 3, [rax as i64, 0, 0, 0]),
        0xf79e40 => { let c = f.a[3]; let (hp, mx): (usize, usize) = if ok_ptr(c) { (rd(c + 0x6f0), rd(c + 0x6a8)) } else { (0, 1) }; (pidx(f.a[1]), hp > 0 && rax >= hp, [rax as i64, hp as i64, mx as i64, 0]) }
        0x1052070 => (eidx(f.a[2]), !b, [b as i64, eidx(f.a[3]).map_or(-1, |x| x as i64), 0, 0]),
        0x121f070 => { let s = f.a[0]; let (tag, id) = if ok_ptr(s) { (rd::<usize>(s) as u32, rd::<usize>(s + 8)) } else { (0, 0) }; (pidx(f.a[3]), tag == 1, [tag as i64, id as i64, 0, 0]) }
        r if is_cast(r) => { if let Some(i) = eidx(f.a[0]) { cast_done(f, r, i); } (None, false, [0; 4]) }
        // 12-09 내 도착틱 — 합류 이득 안의 「나」 호출만. 걸어서 horizon 밖(원래면 −1)이고 텔레포트 후보면 반환값을 채널 틱으로 바꿔
        // 게임이 「아군만 vs 나 포함(채널 뒤 도착)」 시뮬을 돌리게 한다(RE 2026-12-09_합류이득-시뮬결과-도착틱바꿔치기). horizon 안이면 손대지 않는다.
        0x104e7c0 => {
            if f.ret == GAME_BASE.load(Relaxed) + RET_MYARR {
                let _ = T.try_with(|t| { if let Ok(mut t) = t.try_borrow_mut() {
                    t.myarr = rax;
                    if let Some(p) = t.stk.last().copied() { if RVAS[p.slot] == 0x1051290 { if let Some(i) = pidx(p.a[3]) {
                        let hz = (p.a[7] as u32 as usize).saturating_mul(TPS); let ch = t.arr[0][i & 15];
                        if ch > 0 && ch <= hz && rax > hz { set_ret(ch); t.subbed = i + 1; }
                    } } }
                } });
            }
            (None, false, [0; 4])
        }
        // 합류 이득 복귀 — v = [sret[0](−1 = 평가 포기), 내 도착틱, horizon 틱, 교전 대상 적 번호]
        0x1051290 => {
            let s = f.a[0]; let sok = ok_ptr(s);
            let (sub, sret, arr) = T.with(|t| { let mut t = t.borrow_mut(); (std::mem::take(&mut t.subbed), t.sret, t.myarr) });
            // 바꿔치기한 호출: 결과(+0x30 d_나포함 − d_아군만 · +0x40 f?x/2:0 · +0x48 증분 판정 · +0x49 나 포함 절대 판정)를 따로 보내고
            // sret 을 진입 때 모습으로 되돌린 뒤 qword[0] = −1(원래 결과)로 — 호출자는 −1 이면 다른 칸을 안 읽는다
            if sub != 0 && sok {
                let dd = rd::<i64>(s + 0x30); let hx = rd::<i64>(s + 0x40); let vi = rd::<u8>(s + 0x48) as i64; let va = rd::<u8>(s + 0x49) as i64;
                let r0v = rd::<i64>(s);
                for k in 0..10 { *((s + 8 * k) as *mut usize) = sret[k]; }
                *(s as *mut i64) = -1;
                if r0v != -1 { push_sig(0x12217b1, sub - 1, [dd, vi | (va << 8) | ((f.a[6] as u8 as i64) << 16), hx, eidx(f.a[5]).map_or(-1, |x| x as i64)]); }
            }
            let r0g: i64 = if sok { rd::<i64>(s) } else { 0 };
            if arr == usize::MAX { (None, false, [0; 4]) } else {
                let i = pidx(f.a[3]).or_else(|| eidx(f.a[4]));
                let hz = (f.a[7] as u32 as usize).saturating_mul(TPS);
                (i, true, [r0g, arr as i64, hz as i64, eidx(f.a[5]).map_or(-1, |x| x as i64)])
            }
        }
        // 끝내기 주입: 참가자 술어(.., *a2 = 후보) — 주입 중이고 후보가 나면 참
        // 0.8.0: 술어 = 0x1086f90(구 0x1193cd0 과 입구·거리² 게이트 같음 · 유일 콜러 0x10f3760 == 구 0x11a5df0 명령 동일). ⚠aidiff 짝 0xfb4800 은 다른 함수
        0x1086f90 => {
            let inj = T.with(|t| t.borrow().inj);
            if inj[0] != 0 && ok_ptr(f.a[1]) { let me = inj[1]; let c = rd::<usize>(f.a[1]); if c == me || (me != 0 && c == rd::<usize>(me + 0x640)) { set_ret(1); } }
            (None, false, [0; 4])
        }
        0x1086140 => {
            if f.a[4] == MARK && rax < 0x3FFF_FFFF_FFFF_FFFF { let c = T.with(|t| t.borrow().inj[6]); set_ret(rax.saturating_add(c).min(0x3FFF_FFFF_FFFF_FFFE)); }
            (None, false, [0; 4])
        }
        // 넥서스 마무리 시뮬(out rcx, V rdx, 관점 개체 r8, ctx r9, flag [rsp+0x28]) 복귀
        0x10784f0 => { fin_inject(f, &ptrs, &ents); (None, false, [0; 4]) }
        // 큰 플랜 전환 — v = [옛 태그, 새 태그]
        0xfa8780 => {
            let h = f.a[0]; let old = f.a[4];
            let new: usize = if ok_ptr(h) { rd(h + H_BIGPLAN) } else { usize::MAX };
            if old == new || old == usize::MAX || new == usize::MAX { (None, false, [0; 4]) } else { (pidx(f.a[3]), true, [old as i64, new as i64, 0, 0]) }
        }
        _ => (None, false, [0; 4]),
    };
    let (Some(i), true) = (i, hit) else { return };
    HITS[f.slot].fetch_add(1, Relaxed);
    push_sig(RVAS[f.slot], i, v);
}
/// 12-09 끝내기 텔레포트: 같은 팀 후보가 있으면 원본(트램폴린)을 flag 0 으로 다시 불러 「나 포함」(그리고 필요하면 「나 없이」) 결과를 신호로 보낸다.
/// 게임 결과(out)는 손대지 않는다. ⚠게임 함수를 한 번 더 부른다(shadow-call) — 설정 when.teleport.finish.on 이 꺼져 있으면 엔진이 후보를 안 내서 부르지 않는다.
/// 0.8.0: 관점(r8) = 선수 구조체(팀 +PLAYER_TEAM u64). 후보 i 의 팀도 **선수 포인터**(ptrs[i])에서 읽는다 —
/// 0.8.0b 는 개체 포인터(ents[i] · 원소 0x788B 표)의 +0x880 을 읽었는데 그 칸은 개체 원소 밖이다(RE 2026-12-09_0.8.0-재핀판정 §3).
unsafe fn fin_inject(f: Fr, ptrs: &[usize; 16], ents: &[usize; 16]) {
    let ent = f.a[2]; if !ok_ptr(ent) { return; }
    let Some(team) = read_word(ent + PLAYER_TEAM) else { return }; if team > 1 { return; }
    let (t, fin, fx, fy, inj0, last) = T.with(|t| { let t = t.borrow(); (t.tick, t.arr[1], t.arr[2], t.arr[3], t.inj[0], t.fin_last[team]) });
    if inj0 != 0 { return; }
    if last != 0 && t + 1 < last + 15 { return; } // 팀당 0.25초에 한 번
    let Some(i) = (0..16).find(|&i| { let (e, p) = (ents[i], ptrs[i]); fin[i] > 0 && ok_ptr(e) && ok_ptr(p) && read_word(p + PLAYER_TEAM) == Some(team) }) else { return };
    let cont = CONT[f.slot].load(Relaxed); if cont == 0 { return; }
    let me = ents[i];
    T.with(|t| { let mut t = t.borrow_mut(); t.fin_last[team] = t.tick + 1; t.inj = [1, me, rd::<usize>(me + 0x6e0), rd::<usize>(me + 0x6e8), fx[i], fy[i], fin[i]]; });
    let g: extern "C" fn(*mut u64, usize, usize, usize, usize) -> usize = std::mem::transmute(cont);
    let rd_out = |o: &[u64; 16]| -> [i64; 2] { if o[0] as u32 == 1 && (o[3] & 0xff) != 0 && o[1] < 0x3FFF_FFFF_FFFF_FFFF { [o[1] as i64, o[2].min(0x3FFF_FFFF_FFFF_FFFF) as i64] } else { [-1, -1] } };
    let mut w = [0u64; 16];
    g(w.as_mut_ptr(), f.a[1], ent, f.a[3], 0);
    T.with(|t| t.borrow_mut().inj[0] = 0);
    let wv = rd_out(&w);
    // 나 없이 = 게임이 방금 flag 0 으로 돌린 결과면 그대로, 아니면 한 번 더
    let bv = if f.a[4] & 0xff == 0 { let s = f.a[0]; if ok_ptr(s) { let mut o = [0u64; 16]; for k in 0..4 { o[k] = rd(s + 8 * k); } rd_out(&o) } else { [-1, -1] } }
             else { let mut o = [0u64; 16]; g(o.as_mut_ptr(), f.a[1], ent, f.a[3], 0); rd_out(&o) };
    push_sig(0x11678a1, i, [wv[0], wv[1], bv[0], bv[1]]);
}
// ── 12-02 점멸 회피: 시전 개시(0.7.4 RE = REPORT tfm2_summoner_spells\RE\2026-12-02_점멸회피-시전개시-기술모양.md · 계산기 probe.rs cast_done 과 같은 내용) ──
/// 시전 1건: 틱 · 시전자 번호 · 칸(1 스킬1 · 2 스킬2 · 3 궁) · casting_type · 입력 kind(0 Target·1 Dir·2 Pos·3 None) · a · b · 효과가 나가기까지 틱(fire) · 모양 명세
#[derive(Clone, Copy, Debug, Default)]
pub struct Cast { pub t: usize, pub i: usize, pub k: usize, pub ct: u32, pub kind: u32, pub a: u64, pub b: u64, pub fire: usize, pub shape: [u64; 4], pub margin: u8, pub form: u8, pub got_shape: bool, pub range: u64 }
unsafe fn cast_done(f: Fr, rva: usize, i: usize) {
    let e = f.a[0];
    let k = match rva { 0x1f4ad50 => 1, 0x1f3ba80 => 2, _ => 3 };
    let (s0, q0) = (f.a[4], f.a[5]);
    let s1: usize = rd(e + 0xd0); let el: usize = rd(e + 0xd8); let q1: usize = rd(e + 0x310);
    let norm = s0 <= 2 && (4..=6).contains(&s1) && el == 0;
    let inst = q1 == q0.wrapping_add(1);
    if !norm && !inst { return; }
    let slot = e + 0x500 + k * 0x38;
    let ct: u32 = rd(slot + 0x30);
    let (kind, a, b, fire) = if norm {
        let den: usize = rd::<usize>(e + 0xe0).max(1); let st: usize = rd(slot + 0x20);
        (rd::<u32>(e + 0xe8), rd::<u64>(e + 0xf0), rd::<u64>(e + 0xf8), st * 100 / den)
    } else {
        let q = rd::<usize>(e + 0x308); if !ok_ptr(q) { return; }
        let it = q + (q1 - 1) * 0x38;
        (rd::<u32>(it + 0x20), rd::<u64>(it + 0x28), rd::<u64>(it + 0x30), rd::<usize>(it + 0x10))
    };
    let lv: u64 = rd::<u64>(e + 0x648).max(1); let range = rd::<u64>(slot + 0x10).wrapping_add(rd::<u64>(slot + 0x18).wrapping_mul(lv - 1)).wrapping_add(rd::<u64>(e + 0x4a8));
    let mut c = Cast { t: tick(), i, k, ct, kind, a, b, fire, range, ..Default::default() };
    // 모양 명세 getter: 효과 vtable +0x318 (rcx = out 0x28B, rdx = 효과 객체 = Arc + 정렬 머리 + 0x10) — 계산기 1,600판에서 문제 없음
    let arc: usize = rd(slot); let vt: usize = rd(slot + 8);
    if ok_ptr(arc) && ok_ptr(vt) {
        let align: usize = rd::<usize>(vt + 0x10).max(1);
        let obj = arc + ((align - 1) & !0xF) + 0x10;
        let fp: usize = rd(vt + 0x318);
        if ok_ptr(fp) {
            let g: extern "C" fn(*mut u8, usize) = std::mem::transmute(fp);
            let mut out = [0u8; 0x28];
            g(out.as_mut_ptr(), obj);
            let w = |o: usize| u64::from_le_bytes(out[o..o + 8].try_into().unwrap_or([0; 8]));
            c.shape = [w(0), w(8), w(0x10), w(0x18)]; c.margin = out[0x20]; c.form = out[0x21]; c.got_shape = true;
        }
    }
    T.with(|t| { let mut t = t.borrow_mut(); if t.casts.len() < 4096 { t.casts.push(c); } });
}
/// 입구 명령 길이 — 모르면 None. 계산기 probe.rs prologue_len 과 같은 규칙:
/// push r64 · REX push · sub rsp imm8/imm32 · mov r64,r64(12-09 0x1218240) · mov r64,[r64] · mov r64,[rsp+disp32] · mov eax,imm32(12-09 끝내기 주입 1193cd0·115c240·11678a0)
unsafe fn prologue_len(at: usize) -> Option<usize> {
    let b = |i: usize| rd::<u8>(at + i);
    let mut i = 0;
    while i < 14 {
        let c = b(i);
        if (0x50..=0x57).contains(&c) { i += 1; }
        else if c == 0x41 && (0x50..=0x57).contains(&b(i + 1)) { i += 2; }
        else if c == 0x48 && b(i + 1) == 0x83 && b(i + 2) == 0xec { i += 4; }
        else if c == 0x48 && b(i + 1) == 0x81 && b(i + 2) == 0xec { i += 7; }
        else if matches!(c, 0x48 | 0x49 | 0x4c | 0x4d) && b(i + 1) == 0x89 && b(i + 2) >= 0xc0 { i += 3; }
        else if matches!(c, 0x48 | 0x49 | 0x4c | 0x4d) && b(i + 1) == 0x8b && b(i + 2) < 0x40 && !matches!(b(i + 2) & 7, 4 | 5) { i += 3; }
        else if matches!(c, 0x48 | 0x4c) && b(i + 1) == 0x8b && (b(i + 2) & 0xc7) == 0x84 && b(i + 3) == 0x24 { i += 8; }
        else if c == 0xb8 { i += 5; }
        else { return None; }
    }
    Some(i)
}
unsafe fn det_install(base: usize, slot: usize, rva: usize) -> Result<usize, String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualAlloc(a: usize, n: usize, t: u32, p: u32) -> usize;
        fn VirtualProtect(a: usize, n: usize, p: u32, o: *mut u32) -> i32;
        fn FlushInstructionCache(h: isize, a: usize, n: usize) -> i32;
    }
    let at = base + rva;
    let n = prologue_len(at).ok_or_else(|| format!("입구 명령 모름: {:02x?}", (0..16).map(|i| rd::<u8>(at + i)).collect::<Vec<_>>()))?;
    let mem = VirtualAlloc(0, 4096, 0x3000, 0x40);
    if mem == 0 { return Err("VirtualAlloc 실패".into()); }
    let mut c: Vec<u8> = vec![0xB8]; c.extend_from_slice(&(slot as u32).to_le_bytes());
    c.extend_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); c.extend_from_slice(&(ssp_det_common as usize).to_le_bytes());
    let cont = mem + c.len();
    for i in 0..n { c.push(rd::<u8>(at + i)); }
    c.extend_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]); c.extend_from_slice(&(at + n).to_le_bytes());
    std::ptr::copy_nonoverlapping(c.as_ptr(), mem as *mut u8, c.len());
    CONT[slot].store(cont, Relaxed);
    let mut old = 0u32;
    if VirtualProtect(at, n, 0x40, &mut old) == 0 { return Err("VirtualProtect 실패".into()); }
    let mut j = vec![0xFF, 0x25, 0, 0, 0, 0]; j.extend_from_slice(&mem.to_le_bytes()); j.resize(n, 0xCC);
    std::ptr::copy_nonoverlapping(j.as_ptr(), at as *mut u8, n);
    VirtualProtect(at, n, old, &mut old);
    FlushInstructionCache(-1, at, n);
    Ok(n)
}
/// 게임 exe 에 설치(한 번). 반환 = 칸별 결과 문구
pub fn install() -> Vec<String> {
    #[link(name = "kernel32")]
    extern "system" { fn GetModuleHandleW(n: *const u16) -> usize; }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    GAME_BASE.store(base, Relaxed);
    RVAS.iter().enumerate().map(|(i, r)| match unsafe { det_install(base, i, *r) } { Ok(n) => format!("훅 game+0x{r:x} 설치(입구 {n}B)"), Err(e) => format!("훅 game+0x{r:x} 실패: {e}") }).collect()
}
