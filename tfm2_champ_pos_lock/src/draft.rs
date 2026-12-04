//! draft — AI/코치 픽 게이트 (`StableDraftHook`).
//! 규칙(클래식과 동일): 후보 마스크 cand 가 "내 팀이 이미 픽한 마스크(pinned) + cand" 로도 서로 다른 포지션 배정이 되면 허용,
//!   아니면 (자유 슬롯이 남아 있으면 허용) 아니면 차단. 어떤 후보도 합법이 아니면 fail-open(개입 없음).
//! 개입 방식: ~~`score_pick` 은 점수를 캡처만 하고(Pass), `decide_pick` 에서 게임이 고를 후보(점수 최대)가 불법일 때만
//!   합법 후보 중 게임 점수 최대를 돌려준다~~ → ★v0.7.11: `decide_pick`(게임이 먼저 부름)이 합법 후보를 계산·저장,
//!   `score_pick` 이 불법 후보를 -inf 로 강등, 합법 후보 < 6 이면 `decide_pick` 이 직접 고름(파일 중간 「v0.7.11」 주석).
//!   ⚠`score_pick` 의 Replace 는 top-K 랜덤 때문에 합법 후보가 K 이상일 때만 배제와 같다(RE 09-15) → 적으면 decide.
//! 인덱스 = ctx 의 챔피언 id(모델 공간) → `champion_name(id)` 로 이름을 얻어 마스크 조회(클래식 인덱스 공간 불일치 문제 원천 제거).
//! 밴 단계: ★v0.7.9(12-02) 상대 팀이 규칙상 고를 수 없는 챔피언은 AI 밴 후보에서 뺀다(`score_ban`/`decide_ban` — 파일 끝 「밴 게이트」).
use crate::assign;
use crate::config::{self, MASK_ALL};
use mod_api_stable::{DifficultyV1, DraftPhaseV1, StableDraftContext, StableDraftDecision, StableDraftHook};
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

// ~~thread_local SCORES/SCORE_KEY(score_pick 이 채우고 decide_pick 이 소비)~~ → v0.7.11 폐지: decide_pick 이 먼저 불려 늘 직전 결정 점수였다.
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
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pick_score(ctx, candidate, base_score)));
        r.unwrap_or(StableDraftDecision::Pass)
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

// ★v0.7.11(12-03 · 0.8.0b): 픽 게이트를 밴 게이트(v0.7.10)와 같은 구조로 다시 짰다.
//   v0.7.10 까지: score_pick 은 점수만 모으고(Pass) decide_pick 이 「모아 둔 점수의 1위가 불법이면 합법 1위로 교체」.
//   그런데 게임은 decide_pick 을 score_pick 보다 **먼저** 부른다(픽 드라이버 0x2cf0a30 · RE 2026-12-03) →
//   decide 시점의 점수표는 **직전 결정**의 것 → 키(픽·밴·가용 수)가 다르면 개입 0, 우연히 같으면 남의 점수로 판단
//   (1호기 0.8.0b 로그 전체 `decide:` 3회뿐). ⟹ 지금: decide_pick 이 합법 후보를 계산해 저장 → score_pick 이
//   불법 후보를 -inf 로 강등(게임 판단·랜덤 유지 · 탐색 표본 is_finite 필터에서도 빠짐). 합법 후보 < ~~6~~ 난이도별
//   top-K(Easy 6/Normal 4/Hard 2)일 때만 decide_pick 이 직접 고른다(decide() 끝 주석).
//   합법 후보 0 = fail-open(개입 없음) · 전부 합법 = 개입 없음.
struct PickGate {
    key: u64,
    avail: Vec<usize>,
    /// 합법 후보. None = 이 결정엔 개입 안 함.
    legal: Option<Vec<usize>>,
    picks_at_decide: usize,
    /// 이 결정의 top-K(직접 결정 기준·누수 경고 기준)
    k: usize,
    scored: u32,
    demoted: u32,
    scores: Vec<(usize, f32)>,
}
thread_local! {
    static PICK_GATE: RefCell<Option<PickGate>> = RefCell::new(None);
    /// (팀 id, 챔프, 마지막 게임 픽 원점수) — 직접 고를 때의 대용. 스레드로컬 · 1024 상한.
    static PICK_LAST: RefCell<Vec<(usize, usize, f32)>> = RefCell::new(Vec::new());
}
/// 같은 픽 결정 식별 = 양 팀 밴 목록 + 가용 수 (decide_pick 직후 같은 스레드에서 score_pick 이 이어진다).
fn pick_key(ctx: &StableDraftContext<'_>) -> u64 {
    bans_key(ctx) ^ 0x9C3_0000_0000 ^ (ctx.available_champions().len() as u64)
}

fn pick_legal(ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
    let cfg = config::get();
    if !cfg.enabled || !cfg.ai_pick_gate || !config::any_restricted() { return None; }
    if ctx.phase() != Some(DraftPhaseV1::Pick) { return None; }
    let avail = ctx.available_champions();
    if avail.is_empty() { return None; }
    let pinned_all: Vec<u8> = ctx.ally_picks().iter().map(|&i| mask_of_id(ctx, i)).collect();
    let team = 5usize;
    if pinned_all.len() >= team { return None; }
    let pool: Vec<u8> = avail.iter().map(|&i| mask_of_id(ctx, i)).collect();
    let legal: Vec<usize> = avail.iter().zip(&pool).filter(|(_, &m)| assign::pick_allowed(&pinned_all, &pool, team, m).0).map(|(&i, _)| i).collect();
    if legal.is_empty() { CNT_FAILOPEN.fetch_add(1, Ordering::Relaxed); return None; } // 합법 후보 0 = fail-open
    if legal.len() == avail.len() { return None; }
    if cfg.debug {
        let names = |v: &[usize]| v.iter().map(|&i| ctx.champion_name(i).unwrap_or("?").to_string()).collect::<Vec<_>>();
        let illegal: Vec<usize> = avail.iter().copied().filter(|i| !legal.contains(i)).collect();
        qlog(format!("pick: 팀 {:?} 아군 픽 {:?} → 후보 {} 중 불법 {}개 {:?}", ctx.ally_team(), names(ctx.ally_picks()), avail.len(), illegal.len(), names(&illegal)));
    }
    Some(legal)
}

fn pick_summary(ctx: &StableDraftContext<'_>, g: &PickGate) {
    let Some(l) = g.legal.as_ref() else { return };
    let top = g.scores.iter().max_by(by_score);
    let top_s = top.map(|&(i, sc)| format!("{}({:.3}){}", ctx.champion_name(i).unwrap_or("?"), sc, if l.contains(&i) { "" } else { " = 불법 → 강등" })).unwrap_or_else(|| "-".into());
    let left = g.scored.saturating_sub(g.demoted) as usize;
    let warn = if g.demoted > 0 && left < g.k { " ⚠남은 후보 < top-K = 누수 가능" } else { "" };
    qlog(format!("pick: 직전 결정 score_pick {}회 · 강등 {}회 · 원점수 1위 {}{}", g.scored, g.demoted, top_s, warn));
}

fn pick_score(ctx: &StableDraftContext<'_>, candidate: usize, base_score: f32) -> StableDraftDecision {
    track_pick(ctx); // v0.7.12: 밴 단계 상대 픽 복원용(같은 결정의 반복 호출은 바로 건너뜀)
    let team = ctx.ally_team().unwrap_or(usize::MAX);
    PICK_LAST.with(|s| { let mut s = s.borrow_mut(); if let Some(e) = s.iter_mut().find(|e| e.0 == team && e.1 == candidate) { e.2 = base_score; } else { if s.len() >= 1024 { s.remove(0); } s.push((team, candidate, base_score)); } });
    let key = pick_key(ctx);
    let dbg = config::get().debug;
    let illegal = PICK_GATE.with(|g| {
        let mut g = g.borrow_mut();
        let Some(gt) = g.as_mut().filter(|gt| gt.key == key) else { return false };
        if dbg && gt.scored == 0 && gt.legal.is_some() {
            qlog(format!("pick: score_pick ctx 아군 픽 {}개·가용 {} (decide_pick ctx 아군 픽 {}개·가용 {}) → decide_pick 판정 사용",
                ctx.ally_picks().len(), ctx.available_champions().len(), gt.picks_at_decide, gt.avail.len()));
        }
        gt.scored += 1;
        if gt.scores.len() < 512 { gt.scores.push((candidate, base_score)); }
        let bad = match gt.legal.as_ref() { Some(l) => gt.avail.contains(&candidate) && !l.contains(&candidate), None => false };
        if bad { gt.demoted += 1; }
        bad
    });
    if !illegal { return StableDraftDecision::Pass; }
    CNT_REPLACE.fetch_add(1, Ordering::Relaxed);
    if config::get().ai_observe_only { StableDraftDecision::Pass } else { StableDraftDecision::Replace(f32::NEG_INFINITY) }
}

fn decide(ctx: &StableDraftContext<'_>) -> Option<usize> {
    CNT_DECIDE.fetch_add(1, Ordering::Relaxed);
    let _s = crate::perf::sec(crate::perf::DECIDE);
    publish_model(ctx);
    track_pick(ctx); // v0.7.12
    let cfg = config::get();
    if let Some(prev) = PICK_GATE.with(|g| g.borrow_mut().take()) { if cfg.debug { pick_summary(ctx, &prev); } }
    let legal = pick_legal(ctx);
    let k = topk_pick(ctx);
    PICK_GATE.with(|g| *g.borrow_mut() = Some(PickGate {
        key: pick_key(ctx), avail: ctx.available_champions().to_vec(), legal: legal.clone(),
        picks_at_decide: ctx.ally_picks().len(), k, scored: 0, demoted: 0, scores: Vec::new(),
    }));
    // 직접 결정은 「합법 후보 < 난이도별 K」일 때만(★0.8.0b 실측 12-03):
    //   게임이 score_pick 에 넘기는 후보 벡터는 대개 이미 포지션으로 걸러져 오지만(점수 받은 결정 대부분 강등 0)
    //   **항상은 아니다** — 후보 7 중 불법 4 가 그대로 오고 원점수 1위가 불법인 결정이 있었다(강등이 막음).
    //   합법이 K 이상이면 -inf 강등만으로 배제와 같으므로 게임 판단을 그대로 둔다. ~~6 고정~~ 은 1차 시험에서
    //   직접 결정 180회 = 남의 점수로 덮기라 난이도별 K 로 줄였다. 대용 점수 = 같은 팀이 전에 받은 같은 챔프 원점수.
    let l = legal?;
    if l.len() >= k { return None; }
    let team = ctx.ally_team().unwrap_or(usize::MAX);
    let best = PICK_LAST.with(|s| s.borrow().iter().filter(|e| e.0 == team && l.contains(&e.1)).max_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)).map(|e| e.1)).or_else(|| l.first().copied())?;
    if cfg.debug { qlog(format!("decide: 합법 후보 {}개 < top-K {}({:?}) → 직접 {} | ally={:?}", l.len(), k, ctx.difficulty(), ctx.champion_name(best).unwrap_or("?"), ctx.ally_picks().iter().map(|&i| ctx.champion_name(i).unwrap_or("?")).collect::<Vec<_>>())); }
    if cfg.ai_observe_only { None } else { Some(best) }
}

// ── 밴 게이트(v0.7.9 · 2026-12-02 · 사용자 요청: 「포지션 제한 쓰면 내가 탑·정글·미드를 먼저 뽑았을 때
//    4·5픽엔 탑·정글·미드 챔프를 못 고르는데, 상대 AI 가 2차 밴에서 그런 챔프를 밴한다」) ──
// 규칙: 밴하는 팀(ally)의 상대(enemy)가 지금 이 후보를 픽할 수 있는가 = 픽 게이트와 같은 판정
//   `assign::pick_allowed(상대가 이미 고른 마스크, 남은 풀, 5, 후보 마스크)`. 못 고르면 밴해도 의미가 없다.
// 개입: score_ban 에서 그 후보 점수를 ~~-1e9~~ → -inf(v0.7.10) 로(게임은 점수 내림차순 top-K(6/4/2) 중 균등 랜덤 → 쓸모 있는 후보가
//   K 개 이상이면 사실상 배제, 게임의 밴 판단·랜덤은 그대로). 쓸모 있는 후보가 K 미만이면 새므로
//   decide_ban 이 「쓸모 있는 후보 중 게임 점수 최대」를 직접 고른다. 쓸모 있는 후보가 0 이거나 전부면 개입 없음.
// 상대가 내 팀이면 user_pick_block, AI 면 ai_pick_gate 가 켜져 있을 때만(그 팀이 실제로 막혀 있을 때만) 적용.
// ★v0.7.10(12-03 · 0.8.0b 1호기 FAIL 수정 · 근거 REPORT `RE\2026-12-03_0.8.0b-밴결정경로-탐색표본.md`):
//   ① 0.8.0 밴 경로에 **「탐색 표본」 단계**(0x2baef20)가 새로 생겼다 — 확률 p(사람 팀 상대 AI 0.3~0.93)로
//     점수 내림차순 K+1~K+3 위 중 `is_finite` 인 후보를 균등 선택. -1e9 는 유한값이라 쓸모 있는 후보가 적으면 뽑힌다.
//     → 강등 값을 **-inf** 로(필터에서 빠짐 · 남는 게 없으면 None → 보통 top-K 로 넘어감 = 패닉 없음, 정적 확인).
//   ② 게임은 **decide_ban 을 score_ban 보다 먼저** 부른다 → v0.7.9 의 decide_ban 은 이번 결정 점수를 못 봤다
//     (「원래 1순위」 로그 0회의 원인). 직접 고를 때는 직전에 본 같은 챔프의 원점수를 대용으로 쓴다.
//   ③ ★실제 원인: score_ban 이 받는 ctx 는 **상대 픽이 0개**로 온다(1호기 0.8.0b 런타임 97/97회 ·
//     「score_ban ctx 상대 픽 0개 (decide_ban ctx 상대 픽 3개)」 · 정적 RE 의 「두 ctx 같음」은 런타임으로 반증).
//     v0.7.9 는 score_ban 이 자기 ctx 로 쓸모 후보를 다시 계산해 「전부 쓸모 있음 → 강등 0」이었다.
//     → decide_ban 판정(쓸모 후보)을 스레드로컬에 저장하고 score_ban 은 같은 결정(같은 밴 목록)이면 그것을 쓴다.
pub static CNT_BAN_DEMOTE: AtomicU64 = AtomicU64::new(0);
pub static CNT_BAN_DECIDE: AtomicU64 = AtomicU64::new(0);
const TOPK_MAX: usize = 6;
/// ★v0.7.11: 게임 top-K = max(1, min(6-2*난이도, n)) (Easy 6 / Normal 4 / Hard 2 · 0.5.8 IR · 0.8.0b RE 0x2cf2920 L898~).
///   합법(쓸모) 후보가 K 이상이면 -inf 강등만으로 배제와 같다 → 그보다 적을 때만 decide 가 직접 고른다
///   (v0.7.10 은 6 고정 → 25챔프 세이브 4·5픽에서 직접 결정이 너무 잦았다 · 직접 결정은 남의 결정 점수 대용이라 품질↓).
///   ctx 난이도를 모르면 6(보수). 일부 모드는 게임이 난이도를 Hard 로 고정(K=2)하는데 그건 K 를 줄일 뿐이라 안전.
fn topk_pick(ctx: &StableDraftContext<'_>) -> usize {
    match ctx.difficulty() { Some(DifficultyV1::Hard) => 2, Some(DifficultyV1::Normal) => 4, _ => TOPK_MAX }
}
/// 밴: 상대모델 경로(A)의 band top-K 가 난이도와 무관하게 최대 4 라 최소 4.
fn topk_ban(ctx: &StableDraftContext<'_>) -> usize { topk_pick(ctx).max(4) }

/// decide_ban 이 본 한 번의 밴 결정. score_ban 이 같은 결정(같은 밴 목록)에서 읽는다.
struct BanGate {
    key: u64,
    avail: Vec<usize>,
    /// 쓸모 있는(상대가 고를 수 있는) 후보. None = 이 결정엔 개입 안 함.
    useful: Option<Vec<usize>>,
    picks_at_decide: usize,
    /// 이 결정의 top-K(직접 결정 기준·누수 경고 기준)
    k: usize,
    scored: u32,
    demoted: u32,
    /// (후보, 게임 원점수) — 디버그 요약용
    scores: Vec<(usize, f32)>,
}
thread_local! {
    static BAN_GATE: RefCell<Option<BanGate>> = RefCell::new(None);
    /// 저장분이 없을 때(decide_ban 없이 score_ban 만 불린 경로) 자기 ctx 로 계산한 결과 캐시.
    static BAN_USEFUL: RefCell<(u64, Option<Vec<usize>>)> = RefCell::new((u64::MAX, None));
    /// 챔프별 마지막 게임 밴 원점수(직접 고를 때의 대용). 스레드로컬 · 512 상한.
    static BAN_LAST: RefCell<Vec<(usize, f32)>> = RefCell::new(Vec::new());
}
fn ban_key(ctx: &StableDraftContext<'_>) -> u64 {
    ctx_key(ctx) ^ ((ctx.enemy_bans().len() as u64) << 24) ^ ((ctx.enemy_team().unwrap_or(0xffff) as u64 & 0xffff) << 8) ^ 0xB4
}
/// 같은 밴 결정 식별 = 양 팀 밴 목록(내용). decide_ban 과 score_ban ctx 에 똑같이 들어오는 것만 쓴다
/// (픽·가용 수·팀 id 는 두 ctx 가 다를 수 있어 제외).
fn bans_key(ctx: &StableDraftContext<'_>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &i in ctx.ally_bans() { h = (h ^ i as u64).wrapping_mul(0x100_0000_01b3); }
    h = (h ^ 0xB4B4).wrapping_mul(0x100_0000_01b3);
    for &i in ctx.enemy_bans() { h = (h ^ i as u64).wrapping_mul(0x100_0000_01b3); }
    h ^ ((ctx.ally_bans().len() as u64) << 56) ^ ((ctx.enemy_bans().len() as u64) << 48)
}

// ── ★v0.7.12(12-04 · 게임 0.7.4): 밴 단계 상대 픽 복원 ──
// 0.7.4 stable 호스트(host_abi 11)는 밴 단계 ctx 의 `ally_picks()`·`enemy_picks()` 를 **늘 빈 목록**으로 준다
//   (1호기 진단 빌드: decide_ban 2,240회·score_ban 표본 1,622회 전부 빔 · 양 팀 3픽 뒤 2차 밴 포함 · 밴·가용·팀 id 는 정상).
//   0.8.0b 는 decide_ban ctx 에 픽이 보인다. ⟹ 밴 ctx 에 상대 픽이 없으면 다른 출처로 복원한다:
//   ① 상대가 사람 팀 = 밴픽 화면 카드 스캔의 내 팀 픽(`ui_block::player_picks`).
//   ② 상대가 AI(배경 경기 등) = 대전(팀 쌍)별 추적: 픽 훅(아군 픽은 0.7.4 에서도 보임)이 「아군 픽 / 지금 픽된 것 − 아군 픽」으로
//      두 팀 픽을 나눠 적고, 그 뒤 새로 생긴 픽은 **마지막으로 픽을 결정한 팀** 몫(그 결정의 결과)으로 돌린다.
//   「지금 픽된 것」 = 처음 본 결정의 전체(가용 ∪ 밴 ∪ 픽) − 지금 가용 − 지금 밴. 두 출처 모두 이 집합 안의 것만 쓴다(옛 세트 값 차단).
//   못 맞히는 경우(사람 팀 픽이 마지막 AI 결정 뒤에 생겼는데 화면 스캔이 없을 때): 그 픽이 밴하는 AI 팀 몫으로 잘못 가
//   상대(사람) 픽을 **덜** 알게 된다 → 제외 후보가 줄 뿐(쓸모 있는 챔프를 「못 고름」으로 오판하지 않음). AI 팀의 픽은 늘 그 팀
//   픽 훅 뒤에 생기므로(last_team = 그 팀) AI 픽이 상대 몫으로 잘못 가는 일은 없다. 추적은 전역 Mutex(배경 경기가 여러 스레드에서 돌 수 있음).
struct PickTrack {
    pair: (usize, usize),
    universe: Vec<usize>,
    navail: usize,
    picks: Vec<(usize, Vec<usize>)>,
    /// 마지막 픽 훅 때 「지금 픽된 것」 — 이후 새 픽 = 그 뒤의 픽
    snap: Vec<usize>,
    last_team: Option<usize>,
    age: u64,
}
static TRACKS: Mutex<Vec<PickTrack>> = Mutex::new(Vec::new());
static TRACK_AGE: AtomicU64 = AtomicU64::new(0);
thread_local! { static TRACK_LASTKEY: std::cell::Cell<u64> = std::cell::Cell::new(u64::MAX); }

fn all_bans(ctx: &StableDraftContext<'_>) -> Vec<usize> { ctx.ally_bans().iter().chain(ctx.enemy_bans()).copied().collect() }

/// 이 대전의 추적 항목을 찾거나(새 세트면) 새로 만들고, 「지금 픽된 것」을 돌려준다.
fn track_with<R>(ctx: &StableDraftContext<'_>, f: impl FnOnce(&mut PickTrack, &[usize]) -> R) -> Option<R> {
    let (a, e) = (ctx.ally_team()?, ctx.enemy_team()?);
    let pair = (a.min(e), a.max(e));
    let avail = ctx.available_champions();
    let bans = all_bans(ctx);
    let mut g = TRACKS.lock().unwrap_or_else(|e| e.into_inner());
    let age = TRACK_AGE.fetch_add(1, Ordering::Relaxed);
    let idx = g.iter().position(|t| t.pair == pair);
    // 새 세트 = 가용이 늘었거나 처음 보는 챔프가 가용에 있음. (밴 수로는 판정하지 않는다 — 픽 단계 ctx 의 밴 목록이
    //   0.7.4 에서 차 있는지 미확인. 비어 와도 밴 결정 쪽이 「지금 픽된 것」 안의 것만 쓰므로 결과는 같다.)
    let stale = |t: &PickTrack| avail.len() > t.navail || avail.iter().any(|i| !t.universe.contains(i));
    let idx = match idx {
        Some(i) if !stale(&g[i]) => i,
        other => {
            let mut universe: Vec<usize> = avail.iter().chain(&bans).chain(ctx.ally_picks()).chain(ctx.enemy_picks()).copied().collect();
            universe.sort_unstable(); universe.dedup();
            let t = PickTrack { pair, universe, navail: usize::MAX, picks: Vec::new(), snap: Vec::new(), last_team: None, age };
            match other { Some(i) => { g[i] = t; i } None => {
                if g.len() >= 64 { if let Some(old) = g.iter().enumerate().min_by_key(|(_, t)| t.age).map(|(i, _)| i) { g.swap_remove(old); } }
                g.push(t); g.len() - 1
            } }
        }
    };
    let t = &mut g[idx];
    t.age = age; t.navail = avail.len();
    let picked: Vec<usize> = t.universe.iter().copied().filter(|i| !avail.contains(i) && !bans.contains(i)).collect();
    Some(f(t, &picked))
}
fn track_set(t: &mut PickTrack, team: usize, v: Vec<usize>) {
    if let Some(e) = t.picks.iter_mut().find(|e| e.0 == team) { e.1 = v; } else { t.picks.push((team, v)); }
}
/// 픽 훅(decide_pick·score_pick)에서 — 아군 픽으로 두 팀 픽을 나눠 적는다. 같은 결정의 반복 호출은 건너뜀.
fn track_pick(ctx: &StableDraftContext<'_>) {
    if ctx.phase() != Some(DraftPhaseV1::Pick) || !config::any_restricted() { return; }
    let key = pick_key(ctx) ^ ((ctx.ally_picks().len() as u64) << 40) ^ ((ctx.ally_team().unwrap_or(0xffff) as u64 & 0xffff) << 16);
    if TRACK_LASTKEY.with(|c| c.replace(key)) == key { return; }
    let (Some(a), Some(e)) = (ctx.ally_team(), ctx.enemy_team()) else { return };
    track_with(ctx, |t, picked| {
        let mine: Vec<usize> = ctx.ally_picks().to_vec();
        let theirs: Vec<usize> = if ctx.enemy_picks().is_empty() { picked.iter().copied().filter(|i| !mine.contains(i)).collect() } else { ctx.enemy_picks().to_vec() };
        track_set(t, a, mine); track_set(t, e, theirs);
        t.snap = picked.to_vec(); t.last_team = Some(a);
    });
}
/// 밴 결정에서 상대(enemy) 픽. (픽 목록, 출처) — ctx 에 있으면 그대로.
fn ban_enemy_picks(ctx: &StableDraftContext<'_>, enemy_is_player: bool) -> (Vec<usize>, &'static str) {
    if !ctx.enemy_picks().is_empty() { return (ctx.enemy_picks().to_vec(), "ctx"); }
    let Some(e) = ctx.enemy_team() else { return (Vec::new(), "없음") };
    let r = track_with(ctx, |t, picked| {
        // 마지막 픽 훅 뒤에 생긴 픽 = 마지막으로 픽을 결정한 팀 몫
        let new: Vec<usize> = picked.iter().copied().filter(|i| !t.snap.contains(i)).collect();
        if let (false, Some(lt)) = (new.is_empty(), t.last_team) {
            let mut v = t.picks.iter().find(|x| x.0 == lt).map(|x| x.1.clone()).unwrap_or_default();
            for i in new { if !v.contains(&i) { v.push(i); } }
            track_set(t, lt, v);
            t.snap = picked.to_vec();
        }
        let tracked: Vec<usize> = t.picks.iter().find(|x| x.0 == e).map(|x| x.1.iter().copied().filter(|i| picked.contains(i)).collect()).unwrap_or_default();
        if enemy_is_player {
            if let Some(ui) = crate::ui_block::player_picks() {
                let v: Vec<usize> = picked.iter().copied().filter(|&i| ctx.champion_name(i).map(|n| ui.iter().any(|u| u.eq_ignore_ascii_case(n))).unwrap_or(false)).collect();
                if v.len() >= tracked.len() { return (v, "화면"); }
            }
        }
        (tracked, "추적")
    });
    r.unwrap_or((Vec::new(), "없음"))
}

/// 이번 밴 결정에서 쓸모 있는(상대가 고를 수 있는) 후보. 개입하지 않을 땐 None.
fn ban_useful(ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
    let cfg = config::get();
    if !cfg.enabled || !cfg.ai_ban_gate || !config::any_restricted() { return None; }
    if ctx.phase() != Some(DraftPhaseV1::Ban) { return None; }
    let player = crate::PLAYER_TEAM.load(Ordering::Relaxed);
    let enemy_is_player = player != u64::MAX && ctx.enemy_team().map(|t| t as u64) == Some(player);
    if enemy_is_player { if !cfg.user_pick_block { return None; } } else if !cfg.ai_pick_gate { return None; }
    // ★v0.7.12: 0.7.4 는 밴 ctx 에 픽이 없다 → 화면(사람 팀)·추적(AI)으로 복원(ctx 에 있으면 그대로 · 위 「밴 단계 상대 픽 복원」)
    let (enemy_picks, src) = ban_enemy_picks(ctx, enemy_is_player);
    let pinned: Vec<u8> = enemy_picks.iter().map(|&i| mask_of_id(ctx, i)).collect();
    if pinned.is_empty() || pinned.len() >= 5 { return None; } // 상대 픽 0 = 전부 고를 수 있음(개입 없음)
    let avail = ctx.available_champions();
    if avail.is_empty() { return None; }
    let masks: Vec<u8> = avail.iter().map(|&i| mask_of_id(ctx, i)).collect();
    let useful: Vec<usize> = avail.iter().zip(&masks).filter(|(_, &m)| assign::pick_allowed(&pinned, &masks, 5, m).0).map(|(&i, _)| i).collect();
    if useful.is_empty() || useful.len() == avail.len() { return None; }
    if cfg.debug {
        let names = |v: &[usize]| v.iter().map(|&i| ctx.champion_name(i).unwrap_or("?").to_string()).collect::<Vec<_>>();
        let excluded: Vec<usize> = avail.iter().copied().filter(|i| !useful.contains(i)).collect();
        qlog(format!("ban: 상대 팀 {:?}({}) 픽 {:?}(출처 {}) → 밴 후보 {} 중 상대가 못 고름 {}개 제외 {:?} | 밴한 팀의 기존 밴 {:?}",
            ctx.enemy_team(), if enemy_is_player { "내 팀" } else { "AI" }, names(&enemy_picks), src, avail.len(), excluded.len(), names(&excluded), names(ctx.ally_bans())));
    }
    Some(useful)
}
/// 저장분이 없을 때의 폴백 — 자기 ctx 로 계산(결정당 1회 캐시).
fn ban_useful_cached(ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
    let key = ban_key(ctx);
    BAN_USEFUL.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 != key { *c = (key, ban_useful(ctx)); }
        c.1.clone()
    })
}
fn by_score(a: &&(usize, f32), b: &&(usize, f32)) -> std::cmp::Ordering { a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal) }

/// 디버그: 한 결정이 끝난 뒤(다음 decide_ban 때) 강등 수와 원점수 1위가 쓸모없는 후보였는지.
fn ban_summary(ctx: &StableDraftContext<'_>, g: &BanGate) {
    let Some(u) = g.useful.as_ref() else { return };
    let top = g.scores.iter().max_by(by_score);
    let top_s = top.map(|&(i, sc)| format!("{}({:.3}){}", ctx.champion_name(i).unwrap_or("?"), sc, if u.contains(&i) { "" } else { " = 상대가 못 고름 → 강등" })).unwrap_or_else(|| "-".into());
    // 남은(강등 안 된) 후보가 top-K(≤6) 보다 적으면 보통 선택에서 -inf 후보가 섞일 수 있다(후보 벡터가 available 보다 작을 때).
    let left = g.scored.saturating_sub(g.demoted) as usize;
    let warn = if g.demoted > 0 && left < g.k { " ⚠남은 후보 < top-K = 누수 가능" } else { "" };
    qlog(format!("ban: 직전 결정 score_ban {}회 · 강등 {}회 · 원점수 1위 {}{}", g.scored, g.demoted, top_s, warn));
}

fn ban_score(ctx: &StableDraftContext<'_>, candidate: usize, base_score: f32) -> StableDraftDecision {
    BAN_LAST.with(|s| { let mut s = s.borrow_mut(); if let Some(e) = s.iter_mut().find(|e| e.0 == candidate) { e.1 = base_score; } else if s.len() < 512 { s.push((candidate, base_score)); } });
    let key = bans_key(ctx);
    let dbg = config::get().debug;
    // Some(쓸모없음 여부) = decide_ban 저장분으로 판정 / None = 저장분이 이 결정 것이 아님
    let from_gate: Option<bool> = BAN_GATE.with(|g| {
        let mut g = g.borrow_mut();
        let gt = g.as_mut().filter(|gt| gt.key == key)?;
        if dbg && gt.scored == 0 && gt.useful.is_some() {
            qlog(format!("ban: score_ban ctx 상대 픽 {}개·가용 {} (decide_ban ctx 상대 픽 {}개·가용 {}) → decide_ban 판정 사용",
                ctx.enemy_picks().len(), ctx.available_champions().len(), gt.picks_at_decide, gt.avail.len()));
        }
        gt.scored += 1;
        if gt.scores.len() < 512 { gt.scores.push((candidate, base_score)); }
        let useless = match gt.useful.as_ref() {
            Some(u) => gt.avail.contains(&candidate) && !u.contains(&candidate), // 모르는 후보는 건드리지 않음
            None => false,
        };
        if useless { gt.demoted += 1; }
        Some(useless)
    });
    let useless = match from_gate {
        Some(x) => x,
        None => ban_useful_cached(ctx).map(|u| !u.contains(&candidate)).unwrap_or(false),
    };
    if !useless { return StableDraftDecision::Pass; }
    CNT_BAN_DEMOTE.fetch_add(1, Ordering::Relaxed);
    // -inf: 0.8.0 탐색 표본(is_finite 필터)에서 빠진다. NaN 은 정렬을 깨므로 쓰지 않는다.
    if config::get().ai_observe_only { StableDraftDecision::Pass } else { StableDraftDecision::Replace(f32::NEG_INFINITY) }
}

fn ban_decide(ctx: &StableDraftContext<'_>) -> Option<usize> {
    let cfg = config::get();
    // 직전 결정 정리(+디버그 요약). 이 결정 판정은 decide_ban ctx(픽이 보이는 쪽)로만 계산한다.
    if let Some(prev) = BAN_GATE.with(|g| g.borrow_mut().take()) { if cfg.debug { ban_summary(ctx, &prev); } }
    let useful = ban_useful(ctx);
    let k = topk_ban(ctx);
    BAN_GATE.with(|g| *g.borrow_mut() = Some(BanGate {
        key: bans_key(ctx), avail: ctx.available_champions().to_vec(), useful: useful.clone(),
        picks_at_decide: ctx.enemy_picks().len(), k, scored: 0, demoted: 0, scores: Vec::new(),
    }));
    let u = useful?;
    if u.len() >= k { return None; } // score_ban 강등으로 충분(게임 top-K 랜덤 유지)
    // 이번 결정의 게임 점수는 아직 없다(decide_ban 이 먼저) → 직전에 본 같은 챔프의 원점수 중 최대, 없으면 첫 후보.
    let best = BAN_LAST.with(|s| s.borrow().iter().filter(|e| u.contains(&e.0)).max_by(by_score).map(|e| e.0)).or_else(|| u.first().copied())?;
    CNT_BAN_DECIDE.fetch_add(1, Ordering::Relaxed);
    if cfg.debug { qlog(format!("ban: 쓸모 있는 후보 {}개 < top-K {}({:?}) → 직접 {}", u.len(), k, ctx.difficulty(), ctx.champion_name(best).unwrap_or("?"))); }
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
