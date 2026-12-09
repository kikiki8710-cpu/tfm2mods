//! 0.6.5 전투 추가 전술의 읽기 전용 산술 변환.
//! 원본 Frame만 읽으며 게임 helper를 호출하거나 게임 메모리를 쓰지 않는다.
//! 기본 단계/원본값/주체 회수 실패는 공용 dispatch에서 원본으로 우회한다.
use crate::micro::Frame;

fn n(v: i64, min: i64, max: i64) -> Option<u64> {
    if v < min || v > max { None } else { Some(v as u64) }
}
pub(crate) fn tower_hits(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(0)?.wrapping_mul(n(v, 1, 10)?))
}
pub(crate) fn chase_ratio_rdx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(2)?.wrapping_mul(n(v, 1, 20)?))
}
pub(crate) fn chase_ratio_rcx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_mul(n(v, 1, 20)?))
}
pub(crate) fn radius_square(f: &Frame, v: i64) -> Option<u64> {
    let _ = f;
    let r = n(v, 1_000, 65_535)?;
    Some(r * r)
}
pub(crate) fn radius_square_minus_one(f: &Frame, v: i64) -> Option<u64> {
    Some(radius_square(f, v)? - 1)
}
pub(crate) fn trade_hp_divisor(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)? / n(v, 1, 32)?)
}
/// 0.8.0b: 구 `shr rcx,2` 창이 둘로 갈림 — 117bec0 @117c5af `shr rdx,2`(옛 식 · 2타 갈래) (0.8.0b 창판정 G1).
pub(crate) fn trade_hp_divisor_rdx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(2)? / n(v, 1, 32)?)
}
/// 0.8.0b: 117af50 @117be0e `shr rax,2`(새 식 = 포탑 화력 합 + 최대HP/값 · 1타 갈래·막판 30초 창).
pub(crate) fn trade_hp_divisor_rax(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(0)? / n(v, 1, 32)?)
}
pub(crate) fn heal_r8(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_add(f.reg(8)?.wrapping_mul(n(v, 0, 10)?)))
}
pub(crate) fn shield_r8(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(8)?.wrapping_mul(n(v, 0, 10)? + 1))
}
pub(crate) fn heal_r14(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_add(f.reg(14)?.wrapping_mul(n(v, 0, 10)?)))
}
pub(crate) fn shield_r14(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(14)?.wrapping_mul(n(v, 0, 10)? + 1))
}
/// 0.7.1: 아군 대상 함수 창 0x1084e1a `lea rcx,[rcx+rsi*2]` — 피해평가 합 rsi.
pub(crate) fn heal_rsi(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_add(f.reg(6)?.wrapping_mul(n(v, 0, 10)?)))
}
/// 0.7.1: 아군 대상 함수 창 0x1084e2c `lea rcx,[rsi+rsi*2]`.
pub(crate) fn shield_rsi(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(6)?.wrapping_mul(n(v, 0, 10)? + 1))
}
/// 0.7.1: 자기 대상 함수 창 0x1089788 `lea rdx,[rdx+rcx*2]` — 잃은 체력 rdx · 합 rcx · 결과 rdx.
pub(crate) fn heal_rdx_rcx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(2)?.wrapping_add(f.reg(1)?.wrapping_mul(n(v, 0, 10)?)))
}
/// 0.7.1: 자기 대상 함수 창 0x108979a `lea rcx,[rcx+rcx*2]`.
pub(crate) fn shield_rcx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_mul(n(v, 0, 10)? + 1))
}
pub(crate) fn buff_arrival_ticks(f: &Frame, v: i64) -> Option<u64> {
    let twice_tps = f.reg(1)?;
    // 원래 입력은 직전 ADD RCX,RCX의 결과다. 홀수는 계약 밖이므로 원본 복귀.
    if twice_tps & 1 != 0 { return None; }
    Some((twice_tps / 2).wrapping_mul(n(v, 1, 30)?))
}
pub(crate) fn isolated_percent(f: &Frame, v: i64) -> Option<u64> {
    // 직전 LEA가 5X를 만든다. 5의 역원으로 wrap64의 X를 정확히 회수한다.
    const INV5: u64 = 0xcccc_cccc_cccc_cccd;
    Some(f.reg(0)?.wrapping_mul(INV5).wrapping_mul(n(v, 0, 1_000)?))
}
pub(crate) fn front_ally_distance_score(f: &Frame, v: i64) -> Option<u64> {
    let k = n(v, 1, 400)?;
    // 원래 unsigned /4000 뒤에 배율을 적용한다. 상한도 같은 배율로 바꾼다.
    Some(((f.reg(0)? / 4_000) as u128 * k as u128 / 100) as u64)
}
pub(crate) fn front_ally_cap(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 1, 400)? * 25 / 100)
}
pub(crate) fn front_ally_total_cap(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 1, 400)? * 60 / 100)
}
/// 0.7.2: 창 0x112c3eb 나눌 위험값 r13 (0.7.1 = r14 · 0.7.0 = r9). 창이 위치평가 바깥 함수로 옮겨 갔다.
// 0.8.0: 피제수 r10(0.8.0b = r13 · 0.8.0 창판정 G2).
pub(crate) fn wave_risk_divisor(f: &Frame, v: i64) -> Option<u64> {
    Some(((f.reg(10)? as i64) / n(v, 1, 32)? as i64) as u64)
}
pub(crate) fn risk_retreat_high(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 1, 50)? * 24 / 10)
}
/// 0.7.1: 창 0x107afff 시점 H 는 rax (0.7.0 = rcx · 0.6.5 = rax).
// 0.8.0: H 는 rdx(0.8.0b = rax · 0.8.0 창판정 G2).
pub(crate) fn risk_retreat_pressure(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(2)?.wrapping_mul(n(v, 1, 50)? * 2))
}
/// 0.7.2: 피제수 rdi 판(0.7.1 = r12 · 0.7.0 = r14 · 0.6.5 = rdi). 몫은 dyn 이 rax 로 넣는다(창 0x1156e2f).
pub(crate) fn unseen_risk_divisor(f: &Frame, v: i64) -> Option<u64> {
    Some(((f.reg(7)? as i64) / n(v, 1, 32)? as i64) as u64)
}
pub(crate) fn relocate_inner(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 25, 200)? * 8_000 / 100)
}
pub(crate) fn relocate_mid(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 25, 200)? * 30_000 / 100)
}
pub(crate) fn relocate_outer(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 25, 200)? * 70_000 / 100)
}
pub(crate) fn relocate_self_near(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 25, 200)? * 24_000 / 100)
}
pub(crate) fn relocate_self_far(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 25, 200)? * 48_000 / 100)
}
/// 0.7.0: lea rax,[rdx+rcx+0x7530] — 합 레지스터 rcx (0.6.5 = rsi).
pub(crate) fn relocate_mid_result(f: &Frame, v: i64) -> Option<u64> {
    // 0.8.0: 합 r14 · 대상 rdx(0.8.0b = rdi · 0.8.0 창판정 G2) · 0.8.0b: f68d1d lea rax,[rdi+rdx+0x7530] (0.7.x = rdx+rcx)
    Some(f.reg(14)?.wrapping_add(f.reg(2)?).wrapping_add(relocate_mid(f, v)?))
}
/// 0.7.0: lea rcx,[rdx+rcx+0x11170] — 합 레지스터 rcx (0.6.5 = rsi).
pub(crate) fn relocate_outer_result(f: &Frame, v: i64) -> Option<u64> {
    // 0.8.0: 합 r14 · 대상 rdx(0.8.0b = rdi · 0.8.0 창판정 G2) · 0.8.0b: f68d25 lea rcx,[rdi+rdx+0x11170]
    Some(f.reg(14)?.wrapping_add(f.reg(2)?).wrapping_add(relocate_outer(f, v)?))
}
pub(crate) fn candidate_move_budget(f: &Frame, v: i64) -> Option<u64> {
    // 동적 명령은 원래 LEA로 RCX=2M을 만들고 마지막 SUB로 뺀다.
    // 32M을 (K+2)M으로 바꿔 결과와 마지막 SUB의 flags를 보존한다.
    Some(f.reg(0)?.wrapping_mul(n(v, 0, 120)? + 2))
}
/// 0.7.2: 첫 창 0xf05073 `lea r8,[rcx+rcx]; shl rcx,5; sub rcx,r8` — M 이 rcx 인 판(나머지 두 창은 rax 판 그대로).
pub(crate) fn candidate_move_budget_rcx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(1)?.wrapping_mul(n(v, 0, 120)? + 2))
}
/// 0.7.2: 현위치 피해 rdi 판(0.7.0~0.7.1 = r14 · 0.6.5 = rdi). 창 0x1157891 `shr rdi,1`.
pub(crate) fn forward_credit_percent(f: &Frame, v: i64) -> Option<u64> {
    Some((f.reg(7)? as u128 * n(v, 0, 100)? as u128 / 100) as u64)
}
pub(crate) fn move_penalty_negative(_f: &Frame, v: i64) -> Option<u64> {
    Some(n(v, 0, 1_000)?.wrapping_neg())
}
/// 0.7.2: 창 0x1010b66 `lea r13,[r12-6]` — 기준 점수 r12(0.7.1 = r13).
pub(crate) fn move_penalty_result(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(12)?.wrapping_sub(n(v, 0, 1_000)?))
}
/// 0.8.0b: 창 fa2d67 `lea rbx,[rsi-6]` — 점수가 rsi(구 r12) (0.8.0b 창판정 G1).
pub(crate) fn move_penalty_result_rsi(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(6)?.wrapping_sub(n(v, 0, 1_000)?))
}
// ───── 0.8.0 신설(0.8.0 창판정 G1 · 레지스터만 바뀐 판 — 구 판은 이전 버전 기록용으로 둔다) ─────
/// 0.8.0 support_cap_multiplier: 지원 계산이 0x11bb310 으로 분리 · 치유 합 rax + r8*v(0.8.0b heal_rsi = rcx + rsi*v).
#[allow(dead_code)]
pub(crate) fn heal_rax_r8(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(0)?.wrapping_add(f.reg(8)?.wrapping_mul(n(v, 0, 10)?)))
}
/// 0.8.0 support_cap_multiplier: 자기 대상 치유 rax + rdx*v(0.8.0b heal_rdx_rcx = rdx + rcx*v).
#[allow(dead_code)]
pub(crate) fn heal_rax_rdx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(0)?.wrapping_add(f.reg(2)?.wrapping_mul(n(v, 0, 10)?)))
}
/// 0.8.0 support_cap_multiplier: 보호막 rdx*(v+1)(0.8.0b shield_rcx = rcx*(v+1)).
#[allow(dead_code)]
pub(crate) fn shield_rdx(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(2)?.wrapping_mul(n(v, 0, 10)? + 1))
}
/// 0.8.0 unseen_self_risk_divisor: 피제수 r12(0.8.0b unseen_risk_divisor = rdi).
#[allow(dead_code)]
pub(crate) fn unseen_risk_divisor_r12(f: &Frame, v: i64) -> Option<u64> {
    Some(((f.reg(12)? as i64) / n(v, 1, 32)? as i64) as u64)
}
/// 0.8.0 forward_damage_credit_percent: 원값 r14(0.8.0b forward_credit_percent = rdi).
#[allow(dead_code)]
pub(crate) fn forward_credit_percent_r14(f: &Frame, v: i64) -> Option<u64> {
    Some((f.reg(14)? as u128 * n(v, 0, 100)? as u128 / 100) as u64)
}
/// 0.8.0 battle_move_candidate_penalty: 기준 점수 r14(0.8.0b move_penalty_result_rsi = rsi).
#[allow(dead_code)]
pub(crate) fn move_penalty_result_r14(f: &Frame, v: i64) -> Option<u64> {
    Some(f.reg(14)?.wrapping_sub(n(v, 0, 1_000)?))
}
