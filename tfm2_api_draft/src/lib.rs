mod api;
mod data;
mod plan;
mod ui;

use data::{Champion, Fixture};
use mod_api_stable::{
    declare_stable_mod, ClientSceneKindV1, CommandResultV1, LogLevel, SceneKindV1, SimOriginKindV1,
    StableClient, StableCommand, StableDraftContext, StableDraftDecision, StableDraftHook,
    StableExtension, StableHost, StableMatchHook, StableMod, StableServerCtx,
    StableServerExtension, StableSim,
};
use plan::{Board, Phase, Plan};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

const MOD_ID: &str = "tfm2_api_draft";
const COMMAND: &str = "tfm2_api_draft.prepare";
static LOCAL_NONCE: OnceLock<Option<[u8; 16]>> = OnceLock::new();
static CLIENT: Mutex<Option<ClientState>> = Mutex::new(None);
static STATE: OnceLock<Mutex<Session>> = OnceLock::new();
static DRAFT_WINDOW: AtomicBool = AtomicBool::new(false);

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(algorithm: usize, buffer: *mut u8, size: u32, flags: u32) -> i32;
}

fn nonce() -> Option<[u8; 16]> {
    *LOCAL_NONCE.get_or_init(|| {
        let mut bytes = [0; 16];
        // System-preferred RNG. Requests are accepted only by this game process.
        (unsafe { BCryptGenRandom(0, bytes.as_mut_ptr(), 16, 2) } == 0).then_some(bytes)
    })
}

fn state() -> MutexGuard<'static, Session> {
    STATE
        .get_or_init(|| Mutex::new(Session::default()))
        .lock()
        .unwrap_or_else(|err| err.into_inner())
}

fn status(message: &str) {
    if let Some(dir) = api::data_dir() {
        let _ = std::fs::write(dir.join("status.txt"), message);
    }
}

#[derive(Default)]
struct Session {
    generation: u64,
    active: Option<Fixture>,
    attempts: HashMap<usize, Attempt>,
    vanilla_series: BTreeSet<usize>,
    pending_vanilla: Option<(usize, String)>,
    next_scan: Option<(String, Instant)>,
}

enum Attempt {
    Pending,
    Failed,
    Ready {
        plan: Arc<Plan>,
        persisted: bool,
        evidence: Vec<Lineups>,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct PlanRecord {
    human: usize,
    cpu: usize,
    date: String,
    plan: Option<Plan>,
}

impl PlanRecord {
    fn for_fixture(fixture: &Fixture, plan: Option<Plan>) -> Self {
        Self {
            human: fixture.human,
            cpu: fixture.cpu,
            date: fixture.date.clone(),
            plan,
        }
    }

    fn matches(&self, fixture: &Fixture) -> bool {
        self.human == fixture.human && self.cpu == fixture.cpu && self.date == fixture.date
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Lineups {
    cpu: Vec<String>,
    human: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Prepare {
    proof: [u8; 16],
    human: usize,
    today: String,
    champions: Vec<Champion>,
    retry: bool,
}

struct ClientState {
    last_sent: Instant,
    scene: Option<ClientSceneKindV1>,
    human: usize,
    today: String,
    champions: Vec<Champion>,
}

struct Client;
impl StableExtension for Client {
    fn on_end(&self) {
        ui::reset();
        DRAFT_WINDOW.store(false, Ordering::Relaxed);
        *CLIENT.lock().unwrap_or_else(|err| err.into_inner()) = None;
    }

    fn post_update(&self, ctx: &mut StableClient<'_>, _dt: u64) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            prepare_tick(ctx);
            ui::tick(ctx);
        }));
    }
}

fn prepare_tick(ctx: &mut StableClient<'_>) {
    if ctx.scene_kind() != Some(SceneKindV1::InGame) {
        DRAFT_WINDOW.store(false, Ordering::Relaxed);
        *CLIENT.lock().unwrap_or_else(|err| err.into_inner()) = None;
        return;
    }
    let scene = ctx.client_scene_kind();
    let is_draft_window = matches!(
        scene,
        Some(ClientSceneKindV1::StadiumEntrance | ClientSceneKindV1::Match)
    );
    if is_draft_window && ui::starting_without_plan() {
        start_without_plan(ctx);
    }
    DRAFT_WINDOW.store(is_draft_window, Ordering::Relaxed);
    let Some((human, today)) = client_day(ctx) else {
        return;
    };
    let now = Instant::now();
    let mut slot = CLIENT.lock().unwrap_or_else(|err| err.into_inner());
    let open = ui::match_screen(ctx) || scene == Some(ClientSceneKindV1::Lineup);
    let continuing = slot
        .as_ref()
        .is_some_and(|old| old.human == human && old.today == today)
        && is_draft_window;
    if !open && !continuing {
        *slot = None;
        return;
    }
    let retry = ui::take_retry();
    if slot.as_ref().is_some_and(|old| {
        old.human == human
            && old.today == today
            && old.scene == scene
            && now.duration_since(old.last_sent) < Duration::from_secs(2)
    }) && !retry
    {
        return;
    }
    let champions = if let Some(old) = slot
        .as_mut()
        .filter(|old| old.human == human && old.today == today && !old.champions.is_empty())
    {
        std::mem::take(&mut old.champions)
    } else if api::key_exists() {
        ctx.champion_names()
            .into_iter()
            .take(256)
            .map(|key| {
                let brief = ctx.champion_brief(&key);
                let category = brief
                    .as_ref()
                    .and_then(|champ| champ.category)
                    .map(|category| format!("{category:?}"));
                let tags = brief
                    .map(|champ| {
                        champ
                            .tags
                            .into_iter()
                            .map(|tag| format!("{tag:?}"))
                            .collect()
                    })
                    .unwrap_or_default();
                Champion {
                    key,
                    category,
                    tags,
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let payload = nonce().filter(|_| !champions.is_empty()).and_then(|proof| {
        serde_json::to_vec(&Prepare {
            proof,
            human,
            today: today.clone(),
            champions: champions.clone(),
            retry,
        })
        .ok()
    });
    *slot = Some(ClientState {
        last_sent: now,
        scene,
        human,
        today,
        champions,
    });
    drop(slot);
    if let Some(payload) = payload {
        ctx.send_command(COMMAND, &payload);
    }
}

fn client_day(ctx: &StableClient<'_>) -> Option<(usize, String)> {
    let human = ctx.player_team_id()?;
    let (year, month, day) = ctx.game_date()?;
    Some((human, format!("{year:04}-{month:02}-{day:02}")))
}

fn fixture_is_current(fixture: &Fixture, human: usize, today: &str) -> bool {
    fixture.human == human && fixture.date.get(..10) == Some(today)
}

fn api_gate(ctx: &StableClient<'_>) -> Option<ui::Gate> {
    let (human, today) = client_day(ctx)?;
    let session = state();
    if let Some(fixture) = session
        .active
        .as_ref()
        .filter(|fixture| fixture_is_current(fixture, human, &today))
    {
        if session.vanilla_series.contains(&fixture.id) {
            return None;
        }
        return Some(match session.attempts.get(&fixture.id) {
            Some(Attempt::Ready { .. }) => ui::Gate::Ready,
            Some(Attempt::Failed) => ui::Gate::Failed,
            _ => ui::Gate::Waiting,
        });
    }
    let client = CLIENT.lock().unwrap_or_else(|err| err.into_inner());
    client
        .as_ref()
        .filter(|current| {
            current.human == human && current.today == today && !current.champions.is_empty()
        })
        .map(|_| ui::Gate::Waiting)
}

fn start_without_plan(ctx: &StableClient<'_>) {
    let lineup_day = CLIENT
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .as_ref()
        .map(|old| (old.human, old.today.clone()));
    let Some((human, today)) = lineup_day.or_else(|| client_day(ctx)) else {
        return;
    };
    let mut session = state();
    if let Some(match_id) = session
        .active
        .as_ref()
        .filter(|fixture| fixture_is_current(fixture, human, &today))
        .map(|fixture| fixture.id)
    {
        session.vanilla_series.insert(match_id);
        status(&format!("경기 {match_id} · 기존 AI로 시작"));
    } else {
        session.pending_vanilla = Some((human, today));
        status("기존 AI로 시작");
    }
}

struct Server;
impl StableServerExtension for Server {
    fn on_server_start(&self, _ctx: &mut StableServerCtx<'_>) {
        let mut session = state();
        *session = Session {
            generation: session.generation.wrapping_add(1),
            ..Session::default()
        };
        drop(session);
        DRAFT_WINDOW.store(false, Ordering::Relaxed);
        *CLIENT.lock().unwrap_or_else(|err| err.into_inner()) = None;
    }

    fn handle_command(
        &self,
        ctx: &mut StableServerCtx<'_>,
        cmd: &StableCommand<'_>,
    ) -> CommandResultV1 {
        if cmd.command != COMMAND {
            return CommandResultV1::Pass;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if cmd.payload.len() > 64 * 1024 {
                return;
            }
            let Ok(req) = serde_json::from_slice::<Prepare>(cmd.payload) else {
                return;
            };
            if nonce() != Some(req.proof)
                || !api::key_exists()
                || cmd.sender_team_id.or_else(|| {
                    cmd.sender_player_id
                        .and_then(|player| ctx.player_team_id(player))
                }) != Some(req.human)
                || req.champions.is_empty()
                || req.champions.len() > 256
            {
                return;
            }
            prepare_match(ctx, req);
        }));
        CommandResultV1::Handled
    }
}

fn save_plan(ctx: &mut StableServerCtx<'_>, key: &str, saved: &PlanRecord) -> bool {
    serde_json::to_string(saved).is_ok_and(|value| ctx.save_set_string(key, &value))
}

fn prepare_match(ctx: &mut StableServerCtx<'_>, req: Prepare) {
    let now = Instant::now();
    let existing = state().active.clone();
    let current = existing
        .as_ref()
        .and_then(|fixture| data::read_fixture(ctx, fixture.id, req.human, &req.today));
    let fixture = if let Some(fixture) = current {
        fixture
    } else {
        let mut session = state();
        session.active = None;
        if session
            .next_scan
            .as_ref()
            .is_some_and(|(date, at)| date == &req.today && now < *at)
        {
            return;
        }
        session.next_scan = Some((req.today.clone(), now + Duration::from_secs(12)));
        drop(session);
        let Some(fixture) = data::find_fixture(ctx, req.human, &req.today) else {
            return;
        };
        fixture
    };

    let mut session = state();
    session.active = Some(fixture.clone());
    if session
        .pending_vanilla
        .as_ref()
        .is_some_and(|(human, today)| fixture_is_current(&fixture, *human, today))
    {
        session.pending_vanilla = None;
        session.vanilla_series.insert(fixture.id);
    }
    if session.vanilla_series.contains(&fixture.id) {
        return;
    }
    let save_key = format!("plan_v1_{}", fixture.id);
    let retry = req.retry && matches!(session.attempts.get(&fixture.id), Some(Attempt::Failed));
    if let Some(existing) = session.attempts.get_mut(&fixture.id).filter(|_| !retry) {
        if let Attempt::Ready {
            plan, persisted, ..
        } = existing
        {
            if !*persisted {
                *persisted = save_plan(
                    ctx,
                    &save_key,
                    &PlanRecord::for_fixture(&fixture, Some((**plan).clone())),
                );
            }
        }
        return;
    }

    let catalog: BTreeSet<_> = req
        .champions
        .iter()
        .map(|champion| champion.key.clone())
        .collect();
    if let Some(saved) = (!retry)
        .then(|| ctx.save_get_string(&save_key))
        .flatten()
        .and_then(|saved| serde_json::from_str::<PlanRecord>(&saved).ok())
        .filter(|saved| saved.matches(&fixture))
    {
        let entry =
            saved
                .plan
                .filter(|plan| plan.validate(&catalog))
                .map_or(Attempt::Failed, |plan| Attempt::Ready {
                    plan: Arc::new(plan),
                    persisted: true,
                    evidence: Vec::new(),
                });
        let ready = matches!(entry, Attempt::Ready { .. });
        session.attempts.insert(fixture.id, entry);
        status(&format!(
            "경기 {} · {}",
            fixture.id,
            if ready {
                "저장된 계획 사용"
            } else {
                "저장된 API 계획 없음 · 다시 보내기 가능"
            }
        ));
        return;
    }
    drop(session);

    let key = match api::read_key() {
        Ok(key) => key,
        Err(message) => {
            state().attempts.insert(fixture.id, Attempt::Failed);
            status(&message);
            return;
        }
    };
    // Create a complete owned snapshot before leaving the game callback.
    let input = data::snapshot(ctx, &fixture, &req.champions, &catalog);
    let _ = save_plan(ctx, &save_key, &PlanRecord::for_fixture(&fixture, None));
    let mut session = state();
    if session.vanilla_series.contains(&fixture.id)
        || (session.attempts.contains_key(&fixture.id)
            && !(retry && matches!(session.attempts.get(&fixture.id), Some(Attempt::Failed))))
    {
        return;
    }
    let generation = session.generation;
    let match_id = fixture.id;
    session.attempts.insert(match_id, Attempt::Pending);
    drop(session);
    status(&format!("경기 {match_id} · 계획 요청 중"));
    let worker = std::thread::Builder::new()
        .name("tfm2-draft-api".to_owned())
        .spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(|| api::generate(&key, &input, &catalog)))
                .unwrap_or_else(|_| Err("계획 처리 오류".into()));
            finish_request(generation, match_id, result);
        });
    if worker.is_err() {
        finish_request(
            generation,
            match_id,
            Err("백그라운드 작업을 시작할 수 없습니다.".into()),
        );
    }
}

fn finish_request(generation: u64, match_id: usize, result: Result<Plan, String>) {
    let mut session = state();
    if session.generation != generation
        || !matches!(session.attempts.get(&match_id), Some(Attempt::Pending))
    {
        return;
    }
    let late = session.vanilla_series.contains(&match_id);
    let (attempt, message) = match result {
        Ok(_) if late => (
            Attempt::Failed,
            format!("경기 {match_id} · 기존 AI로 시작한 뒤 응답 도착"),
        ),
        Ok(plan) => {
            let message = format!(
                "경기 {match_id} · 계획 준비 완료 · 밴픽 규칙 {}개, 전술 규칙 {}개",
                plan.draft.len(),
                plan.tactics.len()
            );
            (
                Attempt::Ready {
                    plan: Arc::new(plan),
                    persisted: false,
                    evidence: Vec::new(),
                },
                message,
            )
        }
        Err(error) => (
            Attempt::Failed,
            format!("경기 {match_id} · {error} · 다시 보내기 가능"),
        ),
    };
    session.attempts.insert(match_id, attempt);
    if session
        .active
        .as_ref()
        .is_some_and(|fixture| fixture.id == match_id)
    {
        status(&message);
    }
}

struct Draft;
impl StableDraftHook for Draft {
    fn id(&self) -> String {
        MOD_ID.into()
    }

    fn score_ban(
        &self,
        ctx: &StableDraftContext<'_>,
        candidate: usize,
        base_score: f32,
    ) -> StableDraftDecision {
        catch_unwind(AssertUnwindSafe(|| {
            draft_score(ctx, candidate, base_score, Phase::Ban)
        }))
        .unwrap_or(StableDraftDecision::Pass)
    }

    fn score_pick(
        &self,
        ctx: &StableDraftContext<'_>,
        candidate: usize,
        base_score: f32,
    ) -> StableDraftDecision {
        catch_unwind(AssertUnwindSafe(|| {
            draft_score(ctx, candidate, base_score, Phase::Pick)
        }))
        .unwrap_or(StableDraftDecision::Pass)
    }

    fn decide_positions(&self, ctx: &StableDraftContext<'_>) -> Option<Vec<usize>> {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Some((match_id, _)) = draft_plan(ctx) {
                observe_lineups(
                    match_id,
                    names(ctx, ctx.ally_picks()),
                    names(ctx, ctx.enemy_picks()),
                );
            }
        }));
        None
    }
}

fn draft_plan(ctx: &StableDraftContext<'_>) -> Option<(usize, Arc<Plan>)> {
    if !DRAFT_WINDOW.load(Ordering::Relaxed) {
        return None;
    }
    let mut session = state();
    let fixture = session.active.as_ref()?;
    if !fixture.running
        || ctx.ally_team() != Some(fixture.cpu)
        || ctx.enemy_team() != Some(fixture.human)
    {
        return None;
    }
    let match_id = fixture.id;
    if session.vanilla_series.contains(&match_id) {
        return None;
    }
    if let Some(Attempt::Ready { plan, .. }) = session.attempts.get(&match_id) {
        return Some((match_id, Arc::clone(plan)));
    }
    session.vanilla_series.insert(match_id);
    None
}

fn names(ctx: &StableDraftContext<'_>, ids: &[usize]) -> Vec<String> {
    ids.iter()
        .filter_map(|&id| ctx.champion_name(id).map(str::to_owned))
        .collect()
}

fn observe_lineups(match_id: usize, mut cpu: Vec<String>, mut human: Vec<String>) {
    if cpu.len() < 3 {
        return;
    }
    cpu.sort_unstable();
    human.sort_unstable();
    let mut session = state();
    let Some(Attempt::Ready { evidence, .. }) = session.attempts.get_mut(&match_id) else {
        return;
    };
    let pair = Lineups { cpu, human };
    if evidence.last() != Some(&pair) {
        evidence.push(pair);
        if evidence.len() > 24 {
            evidence.remove(0);
        }
    }
}

fn draft_score(
    ctx: &StableDraftContext<'_>,
    candidate: usize,
    base_score: f32,
    phase: Phase,
) -> StableDraftDecision {
    if !base_score.is_finite() || !ctx.available_champions().contains(&candidate) {
        return StableDraftDecision::Pass;
    }
    let Some((match_id, plan)) = draft_plan(ctx) else {
        return StableDraftDecision::Pass;
    };
    let Some(name) = ctx.champion_name(candidate) else {
        return StableDraftDecision::Pass;
    };
    let ally = names(ctx, ctx.ally_picks());
    let enemy = names(ctx, ctx.enemy_picks());
    let mut bans = names(ctx, ctx.ally_bans());
    bans.extend(names(ctx, ctx.enemy_bans()));
    let available = names(ctx, ctx.available_champions());
    let early_ban = ctx.ally_bans().len() + ctx.enemy_bans().len() < 2
        && ctx.ally_picks().is_empty()
        && ctx.enemy_picks().is_empty();
    let bonus = plan.draft_bonus(
        phase,
        name,
        &Board {
            ally: &ally,
            enemy: &enemy,
            bans: &bans,
            available: (available.len() == ctx.available_champions().len())
                .then_some(available.as_slice()),
            early_ban,
        },
    );
    if phase == Phase::Pick {
        observe_lineups(match_id, ally, enemy);
    }
    if bonus > 0.0 {
        StableDraftDecision::Add(bonus)
    } else {
        StableDraftDecision::Pass
    }
}

struct Match;
impl StableMatchHook for Match {
    fn on_match_start(&self, sim: &mut StableSim<'_>) {
        let _ = catch_unwind(AssertUnwindSafe(|| apply_tactics(sim)));
    }

    fn on_match_tick(&self, sim: &mut StableSim<'_>, _seed: u64) {
        if matches!(sim.tick(), 1 | 2 | 4 | 8 | 15 | 30) {
            let _ = catch_unwind(AssertUnwindSafe(|| apply_tactics(sim)));
        }
    }
}

fn cpu_side(evidence: &[Lineups], teams: &[Vec<String>; 2]) -> Option<usize> {
    let mut best = 0;
    let mut side = None;
    for lineup in evidence.iter().rev() {
        let specificity = lineup.cpu.len() + lineup.human.len();
        if specificity < best {
            continue;
        }
        for cpu in 0..2 {
            let human = 1 - cpu;
            if lineup
                .cpu
                .iter()
                .all(|champion| teams[cpu].contains(champion))
                && lineup
                    .human
                    .iter()
                    .all(|champion| teams[human].contains(champion))
            {
                if specificity > best {
                    best = specificity;
                    side = Some(cpu);
                } else if side != Some(cpu) {
                    side = None;
                }
            }
        }
    }
    side
}

fn apply_tactics(sim: &mut StableSim<'_>) {
    let Some(origin) = sim.sim_origin() else {
        return;
    };
    if !matches!(
        SimOriginKindV1::from_code(origin.kind),
        Some(SimOriginKindV1::ServerPresim | SimOriginKindV1::ClientMatchView)
    ) {
        return;
    }
    let Ok(match_id) = usize::try_from(origin.match_id) else {
        return;
    };
    let (plan, evidence) = {
        let session = state();
        let Some(Attempt::Ready { plan, evidence, .. }) = session.attempts.get(&match_id) else {
            return;
        };
        if evidence.is_empty() {
            return;
        }
        (Arc::clone(plan), evidence.clone())
    };
    let mut teams = [Vec::new(), Vec::new()];
    for index in 0..sim.player_count() {
        let Some(player) = sim.player_at(index) else {
            return;
        };
        let Some(champion) = player.champion().and_then(|entity| entity.name()) else {
            return;
        };
        let Some(team) = teams.get_mut(player.team()) else {
            return;
        };
        team.push(champion);
    }
    if teams.iter().any(|team| team.len() != 5) {
        return;
    }
    let Some(cpu) = cpu_side(&evidence, &teams) else {
        return;
    };
    let board = Board {
        ally: &teams[cpu],
        enemy: &teams[1 - cpu],
        bans: &[],
        available: None,
        early_ban: false,
    };
    let Some(tactics) = plan.tactics(&board) else {
        return;
    };
    let Some(raw) = sim.strategy_get_json(cpu, "") else {
        return;
    };
    let Ok(mut game_strategy) = serde_json::from_str(&raw) else {
        return;
    };
    if tactics.apply_to(&mut game_strategy) {
        let _ = sim.strategy_set_json(cpu, "", &game_strategy.to_string());
    }
}

fn init(host: &StableHost) -> StableMod {
    host.log(LogLevel::Info, "TFM2 API Draft 0.1.2");
    let mut declared = StableMod::new(MOD_ID);
    declared.set_extension(Client);
    declared.set_server_extension(Server);
    declared.add_draft_score_hook(Draft);
    declared.set_match_hook(Match);
    declared
}

declare_stable_mod!(init, requires = mod_api_stable::ABI_LEVEL);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn contextual_score_uses_strongest_rule_and_reacts_to_live_picks() {
        let prepared: Plan = serde_json::from_value(json!({
            "draft": [
                {"phase":"pick","candidate":"ninja","bonus":"low","when":[{"kind":"available","champion":"witch"}]},
                {"phase":"pick","candidate":"ninja","bonus":"high","when":[{"kind":"enemy_picked","champion":"witch"}]}
            ],
            "tactics":[]
        })).unwrap();
        let catalog = BTreeSet::from(["ninja".into(), "witch".into()]);
        assert!(prepared.validate(&catalog));
        let names = ["witch".to_owned()];
        let mut board = Board {
            ally: &[],
            enemy: &[],
            bans: &[],
            available: Some(&names),
            early_ban: false,
        };
        assert_eq!(prepared.draft_bonus(Phase::Pick, "ninja", &board), 0.005);
        board.enemy = &names;
        assert_eq!(prepared.draft_bonus(Phase::Pick, "ninja", &board), 0.020);
        assert_eq!(prepared.draft_bonus(Phase::Pick, "warrior", &board), 0.0);
        assert!(!prepared.validate(&BTreeSet::from(["ninja".into()])));
    }

    #[test]
    fn identifies_cpu_by_final_champions_after_side_swap() {
        let cpu = vec!["ninja".into(), "warrior".into(), "bard".into()];
        let human = vec!["witch".into(), "pirate".into(), "mage".into()];
        let evidence = [Lineups {
            cpu: cpu.clone(),
            human: human.clone(),
        }];
        assert_eq!(cpu_side(&evidence, &[human.clone(), cpu.clone()]), Some(1));
        assert_eq!(cpu_side(&evidence, &[cpu.clone(), human]), Some(0));
        assert_eq!(cpu_side(&evidence, &[cpu.clone(), cpu]), None);
    }

    #[test]
    fn updates_only_supported_tactics_fields() {
        let mut doc = json!({"focused":"All","early_jungle":"Ganking","unrelated":3});
        let options: plan::Tactics = serde_json::from_value(
            json!({"focused":"Bottom","early_jungle":null,"early_serpen":"Must"}),
        )
        .unwrap();
        assert!(options.apply_to(&mut doc));
        assert_eq!(
            doc,
            json!({"focused":"Bottom","early_jungle":"Ganking","unrelated":3})
        );
        assert!(!options.apply_to(&mut doc));
    }
}
