//! 게임 AI 판단 4곳의 반환값 잡기(소환사 주문 시점 신호) — 계산기 probe.rs 의 입구 점프(디투어) 방식을 옮긴 것.
//! 0.7.4 RVA: e76400 그냥 도망(=3) · 10365d0 탈출 중 맞을 피해 ≥ HP · 116b920 도망치는 적을 못 따라잡음 · f26450 잡을 만한 적(sret)
//! 계산기와 다른 점: 게임은 경기 계산을 여러 스레드에서 돌릴 수 있다 → 프레임 스택·신호·선수/개체 포인터 표를 **스레드별**로 둔다.
//! 입구 명령을 모르면(다른 모드가 이미 고쳤거나 버전이 다르면) 그 함수는 걸지 않는다(신호만 빠지고 게임은 그대로).
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub static GAME_BASE: AtomicUsize = AtomicUsize::new(0);
pub const RVAS: [usize; 7] = [0xfdff00, 0x117a580, 0x1222580, 0x118ccb0, 0x1ca75f0, 0x1c979a0, 0x1ca68e0]; // 12-02: 뒤 3개 = 시전 개시(스킬1·스킬2·궁 — 점멸 회피)
pub fn is_cast(rva: usize) -> bool { matches!(rva, 0x1ca75f0 | 0x1c979a0 | 0x1ca68e0) }
pub static AIREACH: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(0) }; 16] }; 16]; // 계산기 진단용(게임에선 안 씀)
pub static AIREACH_T: [[AtomicUsize; 16]; 16] = [const { [const { AtomicUsize::new(usize::MAX) }; 16] }; 16];
static MOD_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
pub fn set_mod_dir(p: std::path::PathBuf) { let _ = MOD_DIR.set(p); }
pub fn mod_file(name: &str) -> Option<String> { MOD_DIR.get().map(|d| d.join(name).to_string_lossy().into_owned()) }

#[derive(Clone, Copy)]
struct Fr { slot: usize, ret: usize, rsp: usize, a: [usize; 6] }
#[derive(Default)]
struct Tls { tick: usize, ptrs: [usize; 16], ents: [usize; 16], sig: Vec<(usize, usize, usize, [i64; 4])>, stk: Vec<Fr>, casts: Vec<Cast> }
thread_local! { static T: RefCell<Tls> = RefCell::new(Tls::default()); }

pub fn tick() -> usize { T.with(|t| t.borrow().tick) }
pub fn ent(k: usize) -> usize { T.with(|t| t.borrow().ents[k & 15]) }
/// 이번 틱 선수·개체 포인터 표(경기 훅 on_match_tick 에서 — AI 판단 함수 인자를 선수 번호로 바꾸는 데 쓴다)
pub fn set_tick(tick: usize, ptrs: [usize; 16], ents: [usize; 16]) { T.with(|t| { let mut t = t.borrow_mut(); t.tick = tick; t.ptrs = ptrs; t.ents = ents; }); }
pub fn take_sig() -> Vec<(usize, usize, usize, [i64; 4])> { T.with(|t| std::mem::take(&mut t.borrow_mut().sig)) }
pub fn clear() { T.with(|t| { let mut t = t.borrow_mut(); t.sig.clear(); t.casts.clear(); }); }
pub fn take_casts() -> Vec<Cast> { T.with(|t| std::mem::take(&mut t.borrow_mut().casts)) }

pub fn read_word(a: usize) -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" { fn ReadProcessMemory(h: isize, a: usize, b: *mut usize, n: usize, r: *mut usize) -> i32; }
    let (mut v, mut n) = (0usize, 0usize);
    if unsafe { ReadProcessMemory(-1, a, &mut v, 8, &mut n) } != 0 && n == 8 { Some(v) } else { None }
}
pub unsafe fn rd<T: Copy>(a: usize) -> T { std::ptr::read_unaligned(a as *const T) }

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
static CONT: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
pub static CALLS: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
pub static HITS: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];

/// regs: +0 r9 · +8 r8 · +0x10 rdx · +0x18 rcx · +0x20 칸 · +0x28 = 입구 rsp(복귀 주소 자리)
#[no_mangle]
extern "C" fn ssp_det_enter(slot: usize, regs: usize) -> usize {
    let slot = slot & 7;
    let cont = CONT[slot].load(Relaxed);
    let _ = std::panic::catch_unwind(|| unsafe {
        let r = |o: usize| rd::<usize>(regs + o);
        let rsp = regs + 0x28;
        // 12-02 점멸 회피: 시전 개시 함수는 이번 경기 챔피언(이 스레드의 개체 표)일 때만 · 입구의 행동 상태(ent+0x70)·즉시 대기열 길이(ent+0x2b0)를 a4·a5 에
        let (a4, a5) = if is_cast(RVAS[slot]) {
            let e = r(0x18);
            if !crate::spcfg::c().dodge_on { return; }
            let known = T.try_with(|t| t.try_borrow().map_or(false, |t| e != 0 && t.ents.contains(&e))).unwrap_or(false);
            if !known { return; }
            (rd::<usize>(e + 0xd0), rd::<usize>(e + 0x310))
        } else { (rd(rsp + 0x28), rd(rsp + 0x30)) };
        let f = Fr { slot, ret: rd(rsp), rsp, a: [r(0x18), r(0x10), r(0x8), r(0), a4, a5] };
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
        if f.rsp + 8 == r0 { let _ = std::panic::catch_unwind(|| unsafe { record(f, rax, rdx) }); return f.ret; }
        // 되감기 등으로 남은 옛 칸은 버린다
    }
}
unsafe fn record(f: Fr, rax: usize, _rdx: usize) {
    CALLS[f.slot].fetch_add(1, Relaxed);
    let (ptrs, ents) = T.with(|t| { let t = t.borrow(); (t.ptrs, t.ents) });
    let pidx = |p: usize| (0..16).find(|&i| p != 0 && ptrs[i] == p);
    let eidx = |e: usize| (0..16).find(|&i| e != 0 && ents[i] == e);
    let b = (rax & 0xff) != 0;
    let ok_ptr = |p: usize| p >= 0x10000 && p < (1 << 47);
    let (i, hit, v): (Option<usize>, bool, [i64; 4]) = match RVAS[f.slot] {
        0xfdff00 => (pidx(f.a[1]), rax == 3, [rax as i64, 0, 0, 0]),
        0x117a580 => { let c = f.a[3]; let (hp, mx): (usize, usize) = if ok_ptr(c) { (rd(c + 0x6f0), rd(c + 0x6a8)) } else { (0, 1) }; (pidx(f.a[1]), hp > 0 && rax >= hp, [rax as i64, hp as i64, mx as i64, 0]) }
        0x1222580 => (eidx(f.a[2]), !b, [b as i64, eidx(f.a[3]).map_or(-1, |x| x as i64), 0, 0]),
        0x118ccb0 => { let s = f.a[0]; let (tag, id) = if ok_ptr(s) { (rd::<usize>(s) as u32, rd::<usize>(s + 8)) } else { (0, 0) }; (pidx(f.a[3]), tag == 1, [tag as i64, id as i64, 0, 0]) }
        r if is_cast(r) => { if let Some(i) = eidx(f.a[0]) { cast_done(f, r, i); } (None, false, [0; 4]) }
        _ => (None, false, [0; 4]),
    };
    let (Some(i), true) = (i, hit) else { return };
    HITS[f.slot].fetch_add(1, Relaxed);
    T.with(|t| { let mut t = t.borrow_mut(); let tk = t.tick; if t.sig.len() < 4096 { t.sig.push((RVAS[f.slot], i, tk, v)); } });
}
// ── 12-02 점멸 회피: 시전 개시(0.7.4 RE = REPORT tfm2_summoner_spells\RE\2026-12-02_점멸회피-시전개시-기술모양.md · 계산기 probe.rs cast_done 과 같은 내용) ──
/// 시전 1건: 틱 · 시전자 번호 · 칸(1 스킬1 · 2 스킬2 · 3 궁) · casting_type · 입력 kind(0 Target·1 Dir·2 Pos·3 None) · a · b · 효과가 나가기까지 틱(fire) · 모양(지연·속도·명중 반경·범위 반경) · 여유 방식 · 꼴 · 실효 사거리
#[derive(Clone, Copy, Debug, Default)]
pub struct Cast { pub t: usize, pub i: usize, pub k: usize, pub ct: u32, pub kind: u32, pub a: u64, pub b: u64, pub fire: usize, pub shape: [u64; 4], pub margin: u8, pub form: u8, pub got_shape: bool, pub range: u64 }
unsafe fn cast_done(f: Fr, rva: usize, i: usize) {
    let e = f.a[0];
    let k = match rva { 0x1ca75f0 => 1, 0x1c979a0 => 2, _ => 3 };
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
        let q = rd::<usize>(e + 0x308); if q < 0x10000 || q >= (1 << 47) { return; }
        let it = q + (q1 - 1) * 0x38;
        (rd::<u32>(it + 0x20), rd::<u64>(it + 0x28), rd::<u64>(it + 0x30), rd::<usize>(it + 0x10))
    };
    let lv: u64 = rd::<u64>(e + 0x648).max(1); let range = rd::<u64>(slot + 0x10).wrapping_add(rd::<u64>(slot + 0x18).wrapping_mul(lv - 1)).wrapping_add(rd::<u64>(e + 0x4a8));
    let mut c = Cast { t: tick(), i, k, ct, kind, a, b, fire, range, ..Default::default() };
    // 모양 명세 getter: 효과 vtable +0x278 (rcx = out 0x28B, rdx = 효과 객체 = Arc + 정렬 머리 + 0x10) — 계산기 1,600판에서 문제 없음
    let arc: usize = rd(slot); let vt: usize = rd(slot + 8);
    if arc >= 0x10000 && arc < (1 << 47) && vt >= 0x10000 && vt < (1 << 47) {
        let align: usize = rd::<usize>(vt + 0x10).max(1);
        let obj = arc + ((align - 1) & !0xF) + 0x10;
        let fp: usize = rd(vt + 0x318);
        if fp >= 0x10000 && fp < (1 << 47) {
            let g: extern "C" fn(*mut u8, usize) = std::mem::transmute(fp);
            let mut out = [0u8; 0x28];
            g(out.as_mut_ptr(), obj);
            let w = |o: usize| u64::from_le_bytes(out[o..o + 8].try_into().unwrap_or([0; 8]));
            c.shape = [w(0), w(8), w(0x10), w(0x18)]; c.margin = out[0x20]; c.form = out[0x21]; c.got_shape = true;
        }
    }
    T.with(|t| { let mut t = t.borrow_mut(); if t.casts.len() < 4096 { t.casts.push(c); } });
}
/// 입구 명령 길이(push r64 · REX push · sub rsp imm8/imm32 만) — 모르면 None
unsafe fn prologue_len(at: usize) -> Option<usize> {
    let b = |i: usize| rd::<u8>(at + i);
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
/// 게임 exe 에 4곳 설치(한 번). 반환 = 칸별 결과 문구
pub fn install() -> Vec<String> {
    #[link(name = "kernel32")]
    extern "system" { fn GetModuleHandleW(n: *const u16) -> usize; }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    GAME_BASE.store(base, Relaxed);
    RVAS.iter().enumerate().map(|(i, r)| match unsafe { det_install(base, i, *r) } { Ok(n) => format!("훅 game+0x{r:x} 설치(입구 {n}B)"), Err(e) => format!("훅 game+0x{r:x} 실패: {e}") }).collect()
}
