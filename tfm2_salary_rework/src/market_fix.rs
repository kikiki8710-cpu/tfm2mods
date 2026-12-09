// 시장 보정 — tfm2_transfer_fix 의 두 수정을 이 모드에 통합(v0.4.0~ · 유저 지시 2026-12-09 「transfer_fix 것도 같이 포함」).
// 원본 = F:\claude\tfm2mods\tfm2_transfer_fix\src\lib.rs (v0.2.3 · 0.8.0 재핀판). 식·근거는 그쪽 주석과 REPORT\tfm2_transfer_fix 참고.
//
// ① 판매 호가 배수 바닥 제거 — 0x1e31d00 의 s = c + c·tanh((max(q,c) − c)/c) 에서 max(q,c)(`maxsd` 4B)를 NOP.
//    바닐라는 s ≥ 0.95 라 호가 = 기준가 × e^s ≥ ×2.586. 고치면 시장 상황에 따라 약 ×1.25 부터.
//    c(0.95/−0.95) 로드 2곳과 「표본 없음」 기본값 로드 3곳은 rip-rel disp32 를 우리 페이지 상수로 돌린다.
// ② 시장 배율 P 상·하한 — 0x16840f0(0.8.0) 입구 5B 를 jmp rel32 로 → 스텁이 원본을 부른 뒤 xmm0 을 자른다.
//
// 공존: tfm2_transfer_fix 가 같이 켜져 있으면 먼저 건 쪽만 적용된다.
//   ① NOP 은 멱등(이미 NOP 이면 「이미 적용됨」), 상수 재지향은 대상이 원래 .rdata 가 아니면 건너뜀.
//   ② 입구가 이미 jmp/movabs 훅이면 건너뜀(두 번 자르지 않는다).

use super::{readable, write_code, alloc_near, log};
use std::sync::atomic::{AtomicUsize, Ordering};

const RVA_S_MAX: usize = 0x1903675;
const ORIG_S_MAX: [u8; 4] = [0xf2, 0x0f, 0x5f, 0xc6];     // maxsd xmm0, xmm6 (0.8.0b c7 → 0.8.0 c6)
const NOP4: [u8; 4] = [0x0f, 0x1f, 0x40, 0x00];

struct RipSite { name: &'static str, rva: usize, prefix: [u8; 4], old_tgt: usize, old_val: f64, slot: usize }
const RIP_SITES: [RipSite; 5] = [
    RipSite { name: "s.c",    rva: 0x190366d, prefix: [0xf2, 0x0f, 0x10, 0x35], old_tgt: 0x48e7080, old_val: 0.95,  slot: SLOT_C },
    RipSite { name: "s.-c",   rva: 0x1903679, prefix: [0xf2, 0x0f, 0x58, 0x05], old_tgt: 0x4909938, old_val: -0.95, slot: SLOT_NEGC },
    RipSite { name: "s.def1", rva: 0x19035de, prefix: [0xf2, 0x0f, 0x10, 0x05], old_tgt: 0x48e7080, old_val: 0.95,  slot: SLOT_DEF },
    RipSite { name: "s.def2", rva: 0x1903606, prefix: [0xf2, 0x0f, 0x10, 0x05], old_tgt: 0x48e7080, old_val: 0.95,  slot: SLOT_DEF },
    RipSite { name: "s.def3", rva: 0x19037cc, prefix: [0x66, 0x0f, 0x28, 0x05], old_tgt: 0x4910b50, old_val: 0.95,  slot: SLOT_DEF },
];

const RVA_P_FN: usize = 0x16840f0;
const ORIG_P_FN: [u8; 9] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x48];
const STOLEN: usize = 5;

const SLOT_C: usize = 0x00;
const SLOT_NEGC: usize = 0x08;
const SLOT_DEF: usize = 0x10;      // +0x18 = 0.0 (movapd 16B)
const SLOT_PLO: usize = 0x20;
const SLOT_PHI: usize = 0x28;
const SLOT_RAWMIN: usize = 0x30;
const SLOT_RAWMAX: usize = 0x38;
const SLOT_CALLS: usize = 0x40;
const SLOT_HI: usize = 0x48;
const SLOT_LO: usize = 0x50;
const STUB_OFF: usize = 0x100;
const PAGE: usize = 0x1000;

pub static PAGE_BASE: AtomicUsize = AtomicUsize::new(0);

pub struct MarketCfg { pub spread_fix: bool, pub spread_c: f64, pub spread_default: f64, pub mult_clamp: bool, pub mult_min: f64, pub mult_max: f64 }

unsafe fn patch_fixed(base: usize, rva: usize, orig: &[u8], new: &[u8]) -> Result<String, String> {
    let site = base.wrapping_add(rva);
    if !readable(site, orig.len()) { return Err(format!("읽기 불가 @0x{:x}", rva)); }
    let cur = core::slice::from_raw_parts(site as *const u8, orig.len()).to_vec();
    if cur == new { return Ok("이미 적용됨(다른 모드가 먼저 적용했을 수 있음)".into()); }
    if cur != orig { return Err(format!("바이트 불일치 @0x{:x} cur={:02x?} (RVA stale?)", rva, cur)); }
    write_code(site, new)?;
    Ok("적용".into())
}

unsafe fn redirect(base: usize, page: usize, s: &RipSite) -> Result<String, String> {
    let site = base.wrapping_add(s.rva);
    if !readable(site, 8) { return Err(format!("읽기 불가 @0x{:x}", s.rva)); }
    let cur = core::slice::from_raw_parts(site as *const u8, 8).to_vec();
    if cur[..4] != s.prefix { return Err(format!("명령 불일치 @0x{:x} cur={:02x?}", s.rva, cur)); }
    let disp = i32::from_le_bytes([cur[4], cur[5], cur[6], cur[7]]) as i64;
    let tgt = (site as i64 + 8 + disp) as usize;
    let want = page + s.slot;
    if tgt == want { return Ok("이미 적용됨".into()); }
    if tgt != base.wrapping_add(s.old_tgt) {
        return Err(format!("다른 모드(tfm2_transfer_fix 등)가 이미 바꿈 — 그쪽 값 사용 (tgt=0x{:x})", tgt));
    }
    if !readable(tgt, 8) { return Err("원 상수 읽기 불가".into()); }
    let v = core::ptr::read_unaligned(tgt as *const f64);
    if v != s.old_val { return Err(format!("원 상수 값 불일치 {} (want {})", v, s.old_val)); }
    let nd = want as i64 - (site as i64 + 8);
    if nd < i32::MIN as i64 || nd > i32::MAX as i64 { return Err("disp32 범위 초과".into()); }
    write_code(site + 4, &(nd as i32).to_le_bytes())?;
    Ok(format!("적용 → 슬롯 +0x{:x}", s.slot))
}

fn emit_mov_rax(s: &mut Vec<u8>, imm: u64) { s.extend_from_slice(&[0x48, 0xb8]); s.extend_from_slice(&imm.to_le_bytes()); }

/// P 스텁 + 트램폴린 (transfer_fix build_p_stub 와 같은 코드).
unsafe fn build_p_stub(page: usize, fn_abs: usize, clamp_hi: bool, clamp_lo: bool) -> (usize, usize) {
    let stub = page + STUB_OFF;
    let mut s: Vec<u8> = Vec::new();
    s.extend_from_slice(&[0x48, 0x83, 0xec, 0x28]);
    let call_at = s.len(); s.extend_from_slice(&[0xe8, 0, 0, 0, 0]);
    s.extend_from_slice(&[0x48, 0x83, 0xc4, 0x28]);
    emit_mov_rax(&mut s, (page + SLOT_CALLS) as u64);
    s.extend_from_slice(&[0xf0, 0x48, 0xff, 0x00]);
    emit_mov_rax(&mut s, (page + SLOT_RAWMAX) as u64);
    s.extend_from_slice(&[0xf2, 0x0f, 0x10, 0x08]);
    s.extend_from_slice(&[0xf2, 0x0f, 0x5f, 0xc8]);
    s.extend_from_slice(&[0xf2, 0x0f, 0x11, 0x08]);
    emit_mov_rax(&mut s, (page + SLOT_RAWMIN) as u64);
    s.extend_from_slice(&[0xf2, 0x0f, 0x10, 0x08]);
    s.extend_from_slice(&[0xf2, 0x0f, 0x5d, 0xc8]);
    s.extend_from_slice(&[0xf2, 0x0f, 0x11, 0x08]);
    if clamp_hi {
        emit_mov_rax(&mut s, (page + SLOT_PHI) as u64);
        s.extend_from_slice(&[0xf2, 0x0f, 0x10, 0x08]);
        s.extend_from_slice(&[0x66, 0x0f, 0x2e, 0xc1]);
        let jbe_at = s.len(); s.extend_from_slice(&[0x76, 0x00]);
        emit_mov_rax(&mut s, (page + SLOT_HI) as u64);
        s.extend_from_slice(&[0xf0, 0x48, 0xff, 0x00]);
        s.extend_from_slice(&[0x66, 0x0f, 0x28, 0xc1]);
        s[jbe_at + 1] = (s.len() - (jbe_at + 2)) as u8;
    }
    if clamp_lo {
        emit_mov_rax(&mut s, (page + SLOT_PLO) as u64);
        s.extend_from_slice(&[0xf2, 0x0f, 0x10, 0x08]);
        s.extend_from_slice(&[0x66, 0x0f, 0x2e, 0xc1]);
        let jae_at = s.len(); s.extend_from_slice(&[0x73, 0x00]);
        emit_mov_rax(&mut s, (page + SLOT_LO) as u64);
        s.extend_from_slice(&[0xf0, 0x48, 0xff, 0x00]);
        s.extend_from_slice(&[0x66, 0x0f, 0x28, 0xc1]);
        s[jae_at + 1] = (s.len() - (jae_at + 2)) as u8;
    }
    s.push(0xc3);
    while s.len() % 16 != 0 { s.push(0xcc); }
    let tramp_off = s.len();
    s.extend_from_slice(&ORIG_P_FN[..STOLEN]);
    let back = (fn_abs + STOLEN) as i64 - (stub + s.len() + 5) as i64;
    s.push(0xe9); s.extend_from_slice(&(back as i32).to_le_bytes());
    let rel = tramp_off as i64 - (call_at + 5) as i64;
    s[call_at + 1..call_at + 5].copy_from_slice(&(rel as i32).to_le_bytes());
    core::ptr::copy_nonoverlapping(s.as_ptr(), stub as *mut u8, s.len());
    super::FlushInstructionCache(super::GetCurrentProcess(), stub, s.len());
    (stub, stub + tramp_off)
}

unsafe fn hook_p_fn(base: usize, page: usize, clamp_hi: bool, clamp_lo: bool) -> Result<String, String> {
    let site = base.wrapping_add(RVA_P_FN);
    if !readable(site, ORIG_P_FN.len()) { return Err(format!("읽기 불가 @0x{:x}", RVA_P_FN)); }
    let cur = core::slice::from_raw_parts(site as *const u8, ORIG_P_FN.len()).to_vec();
    if cur[0] == 0xe9 || (cur[0] == 0x48 && cur[1] == 0xb8) {
        return Err("다른 모드(tfm2_transfer_fix 등)가 이미 걸었음 — 그쪽 상한 사용".into());
    }
    if cur != ORIG_P_FN { return Err(format!("바이트 불일치 cur={:02x?} (RVA stale?)", cur)); }
    let (stub, tramp) = build_p_stub(page, site, clamp_hi, clamp_lo);
    let rel = stub as i64 - (site as i64 + 5);
    if rel < i32::MIN as i64 || rel > i32::MAX as i64 { return Err("rel32 범위 초과".into()); }
    let mut j = [0u8; 5]; j[0] = 0xe9; j[1..5].copy_from_slice(&(rel as i32).to_le_bytes());
    write_code(site, &j)?;
    Ok(format!("훅 @0x{:x} stub=0x{:x} tramp=0x{:x} 상한={} 하한={}", site, stub, tramp, clamp_hi, clamp_lo))
}

/// 설치. 반환 = (적용 수, 전체 수). 건너뜀·실패 사유는 로그로.
pub unsafe fn install(base: usize, c: &MarketCfg) -> (usize, usize) {
    if !c.spread_fix && !c.mult_clamp { log("[시장] ①②둘 다 꺼짐 — 걸지 않음\n"); return (0, 0); }
    let page = alloc_near(base.wrapping_add(RVA_P_FN), PAGE);
    if page == 0 { log("[시장] 페이지 확보 실패 — 걸지 않음\n"); return (0, 1); }
    PAGE_BASE.store(page, Ordering::Relaxed);
    let wf = |off: usize, v: f64| core::ptr::write_unaligned((page + off) as *mut f64, v);
    wf(SLOT_C, c.spread_c); wf(SLOT_NEGC, -c.spread_c);
    wf(SLOT_DEF, c.spread_default); wf(SLOT_DEF + 8, 0.0);
    wf(SLOT_PLO, c.mult_min); wf(SLOT_PHI, c.mult_max);
    wf(SLOT_RAWMIN, f64::INFINITY); wf(SLOT_RAWMAX, f64::NEG_INFINITY);
    let mut rs: Vec<(String, Result<String, String>)> = Vec::new();
    if c.spread_fix {
        rs.push(("①호가 배수 바닥 NOP".into(), patch_fixed(base, RVA_S_MAX, &ORIG_S_MAX, &NOP4)));
        for s in RIP_SITES.iter() { rs.push((format!("①{}", s.name), redirect(base, page, s))); }
    }
    if c.mult_clamp {
        rs.push(("②시장 배율 상한".into(), hook_p_fn(base, page, true, c.mult_min > 0.0)));
    }
    let ok = rs.iter().filter(|(_, r)| r.is_ok()).count();
    for (n, r) in &rs {
        match r { Ok(m) => log(&format!("[시장] {} : {}\n", n, m)), Err(e) => log(&format!("[시장] {} : 건너뜀 — {}\n", n, e)) }
    }
    (ok, rs.len())
}

/// 진단 한 줄(배율 함수 통계가 있으면).
pub unsafe fn stats_line(last: &mut u64) -> Option<String> {
    let page = PAGE_BASE.load(Ordering::Relaxed);
    if page == 0 { return None; }
    let rd = |off: usize| core::ptr::read_volatile((page + off) as *const u64);
    let rf = |off: usize| core::ptr::read_volatile((page + off) as *const f64);
    let calls = rd(SLOT_CALLS);
    if calls == 0 || calls == *last { return None; }
    *last = calls;
    Some(format!("시장 배율 호출={} 원래P 최소={:.4} 최대={:.4} | 상한 걸림={} 하한 걸림={}", calls, rf(SLOT_RAWMIN), rf(SLOT_RAWMAX), rd(SLOT_HI), rd(SLOT_LO)))
}
