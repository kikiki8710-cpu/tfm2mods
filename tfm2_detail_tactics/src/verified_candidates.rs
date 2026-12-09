//! 다시보기에서 변화가 확인된 후보의 읽기 전용 변환. 수치·주체 검사를 보존한다.

use crate::micro::{Frame,Src};

pub fn negative(_: &Frame,v:i64)->Option<u64>{Some((v.checked_neg()?) as u64)}

pub fn square_shift8(_: &Frame,v:i64)->Option<u64>{let r=u64::try_from(v).ok()?;Some(r.checked_mul(r)?>>8)}

fn ops_valid(v:i64,lo:i64,hi:i64)->Option<u64>{if (lo..=hi).contains(&v){Some(v as u64)}else{None}}

pub(crate) fn ops_radius_squared(_: &Frame,v:i64)->Option<u64>{
    let r=ops_valid(v,1000,2_000_000)?;Some(r*r)
}

pub(crate) fn ops_camp_tps(f:&Frame,v:i64)->Option<u64>{
    Some(f.scalar(Src::Mem(1,0x12f8))?.wrapping_mul(ops_valid(v,0,10)?))
}

pub(crate) fn ops_gather_square(f:&Frame,v:i64)->Option<u64>{
    let r=ops_valid(v,1000,2_000_000)?;
    // dispatch의 known-return/내 계약 선수 검사에 더해 현재 Cache 귀속을 확인한다.
    // 0.8.0b: 신 호출처에서 [rsp+0x30](rsi 저장)은 Player 가 아니다 — Player=r14(0.8.0b 창판정 G1 · enemy_base_allies_radius).
    let player=f.reg(14)?;
    // 0.8.0: Player 필드 Δ+0xC0(team 0x880→0x940 · pos 0x910→0x9d0) — micro::P_TEAM·P_POS 를 쓴다.
    let team=f.scalar(Src::Mem(14,crate::micro::P_TEAM as i32))?;
    let pos=f.scalar(Src::Mem(14,crate::micro::P_POS as i32))? & 0xffff_ffff;
    if team>1 || pos>4 || f.reg(9)?!=team*5{return None;}
    let slot=(team*0x28+pos*8) as i32;
    if f.scalar(Src::Mem(2,crate::micro::CACHE_PLAYER+slot))?!=player{return None;}
    let champ=f.scalar(Src::Mem(2,crate::micro::CACHE_CHAMP+slot))?;
    if champ<0x10000 || champ>=1u64<<48{return None;}
    // 슬롯 재확인은 관측 도중 roster가 바뀐 표본을 원본으로 돌린다.
    if f.scalar(Src::Mem(2,crate::micro::CACHE_PLAYER+slot))?!=player || f.scalar(Src::Mem(2,crate::micro::CACHE_CHAMP+slot))?!=champ{return None;}
    Some(r*r)
}

/// 0.7.1: 창 0x10b2318 `lea rcx,[r12+0xa]` — 점수가 r12 (0.7.0 = rsi). 이름은 targets 호환으로 유지.
pub(crate) fn combat_rsi_add(f: &crate::micro::Frame, v: i64) -> Option<u64> {
    if !(0..=1000).contains(&v) { return None; }
    Some(f.reg(6)?.wrapping_add(v as u64)) // 0.8.0 원점수 rsi(0.8.0b r12 · 0.8.0 창판정 G1)
}

/// 0.8.0 #97 champion_ultimate_waste_penalty 재설계: 감점 명령 add r8,-0x1e 앞(W1·W2)에서 r8 += 30-v → 최종 r8 = 원점수 - v(0.8.0 창판정 G1).
pub(crate) fn ult_waste_delta(_f: &crate::micro::Frame, v: i64) -> Option<u64> {
    if !(0..=1000).contains(&v) { return None; }
    Some((30i64 - v) as u64)
}

pub(crate) fn combat_negative(_f: &crate::micro::Frame, v: i64) -> Option<u64> {
    if !(0..=1000).contains(&v) { return None; }
    Some((v as u64).wrapping_neg())
}
