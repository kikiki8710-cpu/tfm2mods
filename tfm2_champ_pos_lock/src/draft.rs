//! draft — AI/코치 픽 게이트 (`StableDraftHook`).
//! 규칙(클래식과 동일): 후보 마스크 cand 가 "내 팀이 이미 픽한 마스크(pinned) + cand" 로도 서로 다른 포지션 배정이 되면 허용,
//!   아니면 (자유 슬롯이 남아 있으면 허용) 아니면 차단. 어떤 후보도 합법이 아니면 fail-open(개입 없음).
//! 개입 방식: `score_pick` 은 점수를 캡처만 하고(Pass), `decide_pick` 에서 게임이 고를 후보(점수 최대)가 불법일 때만
//!   **합법 후보 중 게임 점수 최대**를 돌려준다. (클래식 09-13 2차 수정과 같은 원칙 — 정렬 첫 챔프 폴백 금지.)
//!   ⚠`score_pick` 의 Replace(-1e9) 는 top-K 랜덤 때문에 배제가 아니라 확률 감소일 뿐(RE 09-15) → decide 가 정본.
//! 인덱스 = ctx 의 챔피언 id(모델 공간) → `champion_name(id)` 로 이름을 얻어 마스크 조회(클래식 인덱스 공간 불일치 문제 원천 제거).
//! 밴 단계: ★v0.7.9(12-02) 상대 팀이 규칙상 고를 수 없는 챔피언은 AI 밴 후보에서 뺀다(`score_ban`/`decide_ban` — 파일 끝 「밴 게이트」).
use crate::assign;
use crate::config::{self, MASK_ALL};
use mod_api_stable::{DraftPhaseV1, StableDraftContext, StableDraftDecision, StableDraftHook};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub static CNT_SCORE: AtomicU64 = AtomicU64::new(0);
pub static CNT_DECIDE: AtomicU64 = AtomicU64::new(0);
pub static CNT_REPLACE: AtomicU64 = AtomicU64::new(0);
pub static CNT_FAILOPEN: AtomicU64 = AtomicU64::new(0);
static LOGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
fn qlog(s: String) { let mut g = LOGS.lock().unwrap_or_else(|e| e.into_inner()); if g.len() < 200 { g.push(s); } }
/// 메인 스레드에서 호출 — 워커 스레드가 쌓은 로그를 파일로.
pub fn drain_logs() {
    let v: Vec<String> = std::mem::take(&mut *LOGS.lock().unwrap_or_else(|e| e.into_inner()));
    for l in v { config::dlog(&l); }
}

thread_local! {
    /// 이번 결정의 (후보 id, 게임 점수) — score_pick 이 채우고 decide_pick 이 소비. 스레드로컬 = 같은 스레드에서 연속 호출.
    static SCORES: RefCell<Vec<(usize, f32)>> = RefCell::new(Vec::new());
    static SCORE_KEY: RefCell<u64> = RefCell::new(0);
}
fn ctx_key(ctx: &StableDraftContext<'_>) -> u64 {
    // 같은 결정인지 식별: 픽/밴 수 + 가용 수 (결정마다 바뀜)
    ((ctx.ally_picks().len() as u64) << 48) | ((ctx.enemy_picks().len() as u64) << 40) | ((ctx.ally_bans().len() as u64) << 32) | (ctx.available_champions().len() as u64)
}

fn mask_of_id(ctx: &StableDraftContext<'_>, id: usize) -> u8 {
    ctx.champion_name(id).map(|n| crate::mask_of(&n.to_ascii_lowercase())).unwrap_or(MASK_ALL)
}


/// 모델 인덱스 공간 이름표(champion_briefs 순서) → legacy_assign(hookA). 길이가 바뀔 때만 게시.
fn publish_model(ctx: &StableDraftContext<'_>) {
    let briefs = ctx.champion_briefs();
    if briefs.is_empty() || briefs.len() == crate::legacy_assign::model_len() { return; }
    let names: Vec<String> = briefs.iter().map(|b| unsafe { b.name.as_str() }.to_ascii_lowercase()).collect();
    crate::legacy_assign::publish_model_names(names);
}

pub struct PosLockDraft;
impl StableDraftHook for PosLockDraft {
    fn id(&self) -> String { "tfm2_champ_pos_lock.pick_gate".into() }
    fn priority(&self) -> i32 { 100 }
    fn score_pick(&self, ctx: &StableDraftContext<'_>, candidate: usize, base_score: f32) -> StableDraftDecision {
        CNT_SCORE.fetch_add(1, Ordering::Relaxed);
        let _s = crate::perf::sec(crate::perf::SCORE);
        publish_model(ctx);
        let key = ctx_key(ctx);
        SCORE_KEY.with(|k| { let mut k = k.borrow_mut(); if *k != key { *k = key; SCORES.with(|s| s.borrow_mut().clear()); } });
        SCORES.with(|s| { let mut s = s.borrow_mut(); if let Some(e) = s.iter_mut().find(|e| e.0 == candidate) { e.1 = base_score; } else if s.len() < 512 { s.push((candidate, base_score)); } });
        StableDraftDecision::Pass
    }
    fn decide_pick(&self, ctx: &StableDraftContext<'_>) -> Option<usize> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decide(ctx)));
        match r { Ok(v) => v, Err(_) => { qlog("decide_pick 패닉".into()); None } }
    }
    /// ★12-02(v0.7.9): AI 밴 — 상대 팀이 규칙상 지금 고를 수 없는 챔피언은 밴 후보에서 뺀다(점수 최하위).
    fn score_ban(&self, ctx: &StableDraftContext<'_>, candidate: usize, base_score: f32) -> StableDraftDecision {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ban_score(ctx, candidate, base_score)));
        r.unwrap_or(StableDraftDecision::Pass)
    }
    fn decide_ban(&self, ctx: &StableDraftContext<'_>) -> Option<usize> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ban_decide(ctx)));
        match r { Ok(v) => v, Err(_) => { qlog("decide_ban 패닉".into()); None } }
    }
    /// ★0.6.4(ABI 10): AI 팀 포지션 배정 — 구 RVA 2축(legacy_assign·ai_swap) 대체 = `ai_position.rs`.
    fn decide_positions(&self, ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::ai_position::decide(ctx)));
        match r { Ok(v) => v, Err(_) => { qlog("decide_positions 패닉".into()); None } }
    }
}

fn decide(ctx: &StableDraftContext<'_>) -> Option<usize> {
    CNT_DECIDE.fetch_add(1, Ordering::Relaxed);
    let _s = crate::perf::sec(crate::perf::DECIDE);
    let cfg = config::get();
    if !cfg.enabled || !cfg.ai_pick_gate || !config::any_restricted() { return None; }
    if ctx.phase() != Some(DraftPhaseV1::Pick) { return None; }
    let avail = ctx.available_champions();
    if avail.is_empty() { return None; }
    let pinned_all: Vec<u8> = ctx.ally_picks().iter().map(|&i| mask_of_id(ctx, i)).collect();
    let team = 5usize;
    if pinned_all.len() >= team { return None; }
    let pool: Vec<u8> = avail.iter().map(|&i| mask_of_id(ctx, i)).collect();
    let key = ctx_key(ctx);
    let scores: Vec<(usize, f32)> = SCORE_KEY.with(|k| if *k.borrow() == key { SCORES.with(|s| s.borrow().clone()) } else { Vec::new() });
    // 게임이 고를 후보(점수 최대). 점수를 못 봤으면 개입 근거가 없다 → 그대로.
    let Some(&(top, top_score)) = scores.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)) else { return None };
    let legal = |id: usize| assign::pick_allowed(&pinned_all, &pool, team, mask_of_id(ctx, id)).0;
    if legal(top) { return None; }
    // 합법 후보 중 점수 최대(점수표에 있는 것 우선, 없으면 가용 순서 첫 합법)
    let mut best: Option<(usize, f32)> = None;
    for &(id, sc) in &scores { if avail.contains(&id) && legal(id) && best.map(|b| sc > b.1).unwrap_or(true) { best = Some((id, sc)); } }
    if best.is_none() { if let Some(&id) = avail.iter().find(|&&id| legal(id)) { best = Some((id, f32::NEG_INFINITY)); } }
    match best {
        Some((id, sc)) => {
            CNT_REPLACE.fetch_add(1, Ordering::Relaxed);
            if cfg.debug { qlog(format!("decide: {}({:.3}) 불법 → {}({:.3}) | ally={:?}", ctx.champion_name(top).unwrap_or("?"), top_score, ctx.champion_name(id).unwrap_or("?"), sc, ctx.ally_picks().iter().map(|&i| ctx.champion_name(i).unwrap_or("?")).collect::<Vec<_>>())); }
            if cfg.ai_observe_only { None } else { Some(id) }
        }
        None => { CNT_FAILOPEN.fetch_add(1, Ordering::Relaxed); None } // 합법 후보 0 = fail-open
    }
}

// ── 밴 게이트(v0.7.9 · 2026-12-02 · 사용자 요청: 「포지션 제한 쓰면 내가 탑·정글·미드를 먼저 뽑았을 때
//    4·5픽엔 탑·정글·미드 챔프를 못 고르는데, 상대 AI 가 2차 밴에서 그런 챔프를 밴한다」) ──
// 규칙: 밴하는 팀(ally)의 상대(enemy)가 지금 이 후보를 픽할 수 있는가 = 픽 게이트와 같은 판정
//   `assign::pick_allowed(상대가 이미 고른 마스크, 남은 풀, 5, 후보 마스크)`. 못 고르면 밴해도 의미가 없다.
// 개입: score_ban 에서 그 후보 점수를 -1e9 로(게임은 점수 내림차순 top-K(6/4/2) 중 균등 랜덤 → 쓸모 있는 후보가
//   K 개 이상이면 사실상 배제, 게임의 밴 판단·랜덤은 그대로). 쓸모 있는 후보가 K 미만이면 새므로
//   decide_ban 이 「쓸모 있는 후보 중 게임 점수 최대」를 직접 고른다. 쓸모 있는 후보가 0 이거나 전부면 개입 없음.
// 상대가 내 팀이면 user_pick_block, AI 면 ai_pick_gate 가 켜져 있을 때만(그 팀이 실제로 막혀 있을 때만) 적용.
pub static CNT_BAN_DEMOTE: AtomicU64 = AtomicU64::new(0);
pub static CNT_BAN_DECIDE: AtomicU64 = AtomicU64::new(0);
const TOPK_MAX: usize = 6;

thread_local! {
    /// (결정 키, 쓸모 있는 후보 — None = 개입 안 함)
    static BAN_USEFUL: RefCell<(u64, Option<Vec<usize>>)> = RefCell::new((u64::MAX, None));
    static BAN_SCORES: RefCell<Vec<(usize, f32)>> = RefCell::new(Vec::new());
}
fn ban_key(ctx: &StableDraftContext<'_>) -> u64 {
    ctx_key(ctx) ^ ((ctx.enemy_bans().len() as u64) << 24) ^ ((ctx.enemy_team().unwrap_or(0xffff) as u64 & 0xffff) << 8) ^ 0xB4
}

/// 이번 밴 결정에서 쓸모 있는(상대가 고를 수 있는) 후보. 개입하지 않을 땐 None.
fn ban_useful(ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
    let cfg = config::get();
    if !cfg.enabled || !cfg.ai_ban_gate || !config::any_restricted() { return None; }
    if ctx.phase() != Some(DraftPhaseV1::Ban) { return None; }
    let player = crate::PLAYER_TEAM.load(Ordering::Relaxed);
    let enemy_is_player = player != u64::MAX && ctx.enemy_team().map(|t| t as u64) == Some(player);
    if enemy_is_player { if !cfg.user_pick_block { return None; } } else if !cfg.ai_pick_gate { return None; }
    let pinned: Vec<u8> = ctx.enemy_picks().iter().map(|&i| mask_of_id(ctx, i)).collect();
    if pinned.len() >= 5 { return None; }
    let avail = ctx.available_champions();
    if avail.is_empty() { return None; }
    let masks: Vec<u8> = avail.iter().map(|&i| mask_of_id(ctx, i)).collect();
    let useful: Vec<usize> = avail.iter().zip(&masks).filter(|(_, &m)| assign::pick_allowed(&pinned, &masks, 5, m).0).map(|(&i, _)| i).collect();
    if useful.is_empty() || useful.len() == avail.len() { return None; }
    if cfg.debug {
        let names = |v: &[usize]| v.iter().map(|&i| ctx.champion_name(i).unwrap_or("?").to_string()).collect::<Vec<_>>();
        qlog(format!("ban: 상대 팀 {:?}({}) 픽 {:?} → 밴 후보 {} 중 상대가 못 고름 {}개 제외",
            ctx.enemy_team(), if enemy_is_player { "내 팀" } else { "AI" }, names(ctx.enemy_picks()), avail.len(), avail.len() - useful.len()));
    }
    Some(useful)
}
fn ban_useful_cached(ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
    let key = ban_key(ctx);
    BAN_USEFUL.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 != key { *c = (key, ban_useful(ctx)); BAN_SCORES.with(|s| s.borrow_mut().clear()); }
        c.1.clone()
    })
}

fn ban_score(ctx: &StableDraftContext<'_>, candidate: usize, base_score: f32) -> StableDraftDecision {
    let useful = ban_useful_cached(ctx);
    BAN_SCORES.with(|s| { let mut s = s.borrow_mut(); if let Some(e) = s.iter_mut().find(|e| e.0 == candidate) { e.1 = base_score; } else if s.len() < 512 { s.push((candidate, base_score)); } });
    let Some(u) = useful else { return StableDraftDecision::Pass };
    if u.contains(&candidate) { return StableDraftDecision::Pass; }
    CNT_BAN_DEMOTE.fetch_add(1, Ordering::Relaxed);
    if config::get().ai_observe_only { StableDraftDecision::Pass } else { StableDraftDecision::Replace(-1e9) }
}

fn ban_decide(ctx: &StableDraftContext<'_>) -> Option<usize> {
    let u = ban_useful_cached(ctx)?;
    let scores: Vec<(usize, f32)> = BAN_SCORES.with(|s| s.borrow().clone());
    let cfg = config::get();
    if cfg.debug {
        // 게임 원점수 1위가 쓸모없는 밴이었나(= 이 모드가 없었다면 그걸 밴했을 가능성이 가장 높다)
        if let Some(&(top, sc)) = scores.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)) {
            if !u.contains(&top) { qlog(format!("ban: 원래 1순위 {}({:.3}) = 상대가 못 고름 → 제외", ctx.champion_name(top).unwrap_or("?"), sc)); }
        }
    }
    if u.len() >= TOPK_MAX { return None; } // 점수 최하위로 충분(게임 top-K 랜덤 유지)
    let best = scores.iter().filter(|e| u.contains(&e.0)).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)).map(|e| e.0).or_else(|| u.first().copied())?;
    CNT_BAN_DECIDE.fetch_add(1, Ordering::Relaxed);
    if cfg.debug { qlog(format!("ban: 쓸모 있는 후보 {}개 < {} → 직접 {}", u.len(), TOPK_MAX, ctx.champion_name(best).unwrap_or("?"))); }
    if cfg.ai_observe_only { None } else { Some(best) }
}

#[cfg(test)]
mod ban_tests {
    use crate::assign::pick_allowed;
    // 사용자 사례: 내 팀이 탑·정글·미드 전용 챔프를 1~3픽 → 남은 자리는 원딜·서폿 → 탑 전용 챔프는 못 고른다.
    #[test]
    fn top_only_is_useless_after_tjm() {
        let (top, jg, mid, bot, sup) = (1u8, 2u8, 4u8, 8u8, 16u8);
        let pinned = [top, jg, mid];
        let pool = vec![top, top, jg, mid, bot, bot, sup, sup, top | bot, 31];
        assert!(!pick_allowed(&pinned, &pool, 5, top).0);
        assert!(!pick_allowed(&pinned, &pool, 5, jg | mid).0);
        assert!(pick_allowed(&pinned, &pool, 5, bot).0);
        assert!(pick_allowed(&pinned, &pool, 5, top | bot).0);
        assert!(pick_allowed(&pinned, &pool, 5, 31).0);
    }
}
