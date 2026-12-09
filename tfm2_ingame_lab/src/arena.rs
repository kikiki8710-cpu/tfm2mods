use crate::{arena_native, log};
use mod_api_stable::{EntityHandleV1, InputKindV1, InputTargetV1, InputV1, SkillSlotV1, StableAiContext, StableAiInit,
    StableMatchHook, StablePlayerAi, StableSim};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub(crate) type Position = (u64, u64);
pub(crate) const INITIAL_POSITIONS: [Position; 2] = [(480_000, 480_000), (494_000, 480_000)];
pub(crate) const CAMERA_CENTER: (f32, f32) = (487.0, 480.0);
pub(crate) const WORLD_SIZE: u64 = 960_000;
const PREVIEW_TICK: usize = 24;
const CAST_GRACE: usize = 45;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action { Attack, Skill, Skill2, Ultimate }

impl Action {
    pub(crate) const ALL: [Self; 4] = [Self::Attack, Self::Skill, Self::Skill2, Self::Ultimate];
    pub(crate) fn name(self) -> &'static str {
        match self { Self::Attack => "평타", Self::Skill => "스킬1", Self::Skill2 => "스킬2", Self::Ultimate => "궁극기" }
    }

    pub fn input(self) -> InputKindV1 {
        match self { Self::Attack => InputKindV1::Attack, Self::Skill => InputKindV1::Skill,
            Self::Skill2 => InputKindV1::Skill2, Self::Ultimate => InputKindV1::Ult }
    }

    fn skill_slot(self) -> SkillSlotV1 {
        match self { Self::Attack => SkillSlotV1::Attack, Self::Skill => SkillSlotV1::Skill,
            Self::Skill2 => SkillSlotV1::Skill2, Self::Ultimate => SkillSlotV1::Ult }
    }

    pub fn level(self) -> usize {
        match self { Self::Attack | Self::Skill => 1, Self::Skill2 => 3, Self::Ultimate => 5 }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Aim { #[default] Auto, Target, Position, Direction }
impl Aim {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Target, Self::Position, Self::Direction];
    pub fn name(self) -> &'static str {
        match self { Self::Auto => "자동", Self::Target => "대상", Self::Position => "좌표", Self::Direction => "방향" }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Cast {
    pub tick: usize,
    pub action: Action,
    pub target: usize,
    pub aim: Aim,
}

#[derive(Clone)]
pub(crate) struct Unit {
    pub name: String,
    pub team: usize,
    pub pos: Position,
    pub level: usize,
    pub hp: usize,
}

#[derive(Clone)]
pub(crate) struct Scenario {
    pub units: Vec<Unit>,
    pub casts: Vec<Cast>,
    pub end_tick: usize,
    pub minions: bool,
    pub moves: Vec<(usize, usize, Position)>,
    pub showcase: bool,
}

impl Default for Scenario {
    fn default() -> Self {
        let units = ["executioner", "gunner"].into_iter().enumerate().map(|(team, name)| Unit {
            name: name.to_owned(), team, pos: INITIAL_POSITIONS[team], level: usize::from(team != 0), hp: 0,
        }).collect();
        Self { units, casts: Vec::new(), end_tick: 700, minions: false,
            moves: Vec::new(), showcase: false }
    }
}

#[derive(Clone, Copy, Default)]
struct Actor {
    player: usize,
    entity: usize,
    level: usize,
    hp: usize,
}

pub(crate) struct Run {
    pub seed: u64,
    pub scenario: Scenario,
    pub preview: bool,
    team_order: [Vec<usize>; 2],
    selected: [AtomicUsize; 2],
    preview_positions: Mutex<Vec<Position>>,
    preview_changed: AtomicBool,
    actors: Mutex<Vec<Actor>>,
    placed: AtomicBool,
    inputs: Mutex<Vec<Option<usize>>>,
    confirmed: Mutex<Vec<Option<usize>>>,
    final_health: Mutex<Option<Vec<usize>>>,
    latest_cast: AtomicUsize,
}

impl Run {
    pub fn team_size(&self, team: usize) -> usize { self.team_order[team].len() }
    pub fn next_champion(&self, team: usize) -> Option<&str> {
        self.team_order[team].get(self.selected[team].load(Ordering::Relaxed))
            .map(|&index| self.scenario.units[index].name.as_str())
    }
    pub fn confirm_selection(&self, team: usize) { self.selected[team].fetch_add(1, Ordering::Relaxed); }
    pub fn selection_ready(&self) -> bool {
        self.selected.iter().enumerate().all(|(team, count)| count.load(Ordering::Relaxed) == self.team_size(team))
    }
    pub fn last_tick(&self) -> usize { if self.preview { PREVIEW_TICK } else { self.scenario.end_tick } }
    pub fn take_preview_change(&self) -> bool { self.preview_changed.swap(false, Ordering::Relaxed) }

    fn position(&self, index: usize) -> Position {
        if self.preview {
            self.preview_positions.lock().unwrap_or_else(|err| err.into_inner())[index]
        } else {
            self.scenario.units[index].pos
        }
    }

    fn required_level(&self, index: usize) -> usize {
        let level = self.scenario.units[index].level;
        if level != 0 { return level; }
        self.scenario.casts.iter().map(|cast| cast.action.level()).max().unwrap_or(1)
    }

    fn bind_actors(&self, sim: &StableSim<'_>) -> Option<Vec<Actor>> {
        let mut team_lists = [Vec::new(), Vec::new()];
        for player in (0..sim.player_count()).filter_map(|index| sim.player_at(index)) {
            let entity = player.champion()?;
            let list = team_lists.get_mut(player.team())?;
            list.push(Actor { player: player.id(), entity: entity.id(), level: entity.level(), hp: entity.hp().0 });
        }
        let mut actors = vec![Actor::default(); self.scenario.units.len()];
        for (team, list) in team_lists.iter().enumerate() {
            if list.len() != self.team_size(team) { return None; }
            for (&index, &actor) in self.team_order[team].iter().zip(list) { actors[index] = actor; }
        }
        Some(actors)
    }

    pub fn caster_entity(&self) -> Option<usize> {
        self.actors.lock().unwrap_or_else(|err| err.into_inner()).first().map(|actor| actor.entity)
    }

    pub fn confirm_cast(&self, tick: usize, action: usize) {
        let inputs = self.inputs.lock().unwrap_or_else(|err| err.into_inner());
        let mut confirmed = self.confirmed.lock().unwrap_or_else(|err| err.into_inner());
        let next = self.scenario.casts.iter().enumerate().find(|(index, cast)| {
            cast.action.skill_slot().code() as usize == action && confirmed[*index].is_none()
                && inputs[*index].is_some_and(|sent| tick.saturating_sub(sent) <= CAST_GRACE)
        });
        if let Some((index, cast)) = next {
            confirmed[index] = Some(tick);
            log(format_args!("arena cast confirmed tick={tick} step={} action={} target={}", index + 1,
                cast.action.name(), cast.target));
        }
    }

    pub fn show_result(&self) {
        if let Some(hp) = self.final_health.lock().unwrap_or_else(|err| err.into_inner()).take() {
            finish(self, &hp);
        }
    }
}

#[derive(Default)]
struct State {
    run: Option<Arc<Run>>,
    queued: bool,
    restore: bool,
    status: Option<String>,
}

static STATE: Mutex<State> = Mutex::new(State { run: None, queued: false, restore: false, status: None });
static COUNT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn request(scenario: Scenario, preview: bool) {
    let serial = COUNT.fetch_add(1, Ordering::Relaxed);
    let seed = 0x4152_454e_0000_0000 ^ (u64::from(std::process::id()) << 24) ^ serial;
    crate::arena_playback::reset(scenario.end_tick);
    enqueue(scenario, preview, seed);
}

pub(crate) fn enqueue(mut scenario: Scenario, preview: bool, seed: u64) {
    crate::arena_range::clear();
    scenario.casts.sort_by_key(|cast| cast.tick);
    let mut team_order = [Vec::new(), Vec::new()];
    for (index, unit) in scenario.units.iter().enumerate() { team_order[unit.team].push(index); }
    let count = scenario.casts.len();
    let positions: Vec<_> = scenario.units.iter().map(|unit| unit.pos).collect();
    log(format_args!("arena requested seed={seed} preview={preview} actors={:?} positions={positions:?} casts={count} end={} minions={}",
        scenario.units.iter().map(|unit| (&unit.name, unit.team, unit.level, unit.hp)).collect::<Vec<_>>(),
        scenario.end_tick, scenario.minions));
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    *state = State { run: Some(Arc::new(Run { seed, scenario, preview, team_order,
        selected: std::array::from_fn(|_| AtomicUsize::new(0)),
        preview_positions: Mutex::new(positions), preview_changed: AtomicBool::new(false),
        actors: Mutex::new(Vec::new()), placed: AtomicBool::new(false),
        inputs: Mutex::new(vec![None; count]), confirmed: Mutex::new(vec![None; count]),
        final_health: Mutex::new(None),
        latest_cast: AtomicUsize::new(0),
    })), queued: true, restore: false, status: (!preview).then(|| "시험 장면 준비 중…".to_string()) };
}

pub(crate) fn move_preview(positions: &[Position]) {
    if let Some(run) = current().filter(|run| run.preview && positions.len() == run.scenario.units.len()) {
        run.preview_positions.lock().unwrap_or_else(|err| err.into_inner()).copy_from_slice(positions);
        run.preview_changed.store(true, Ordering::Relaxed);
    }
}

pub(crate) fn close() {
    crate::arena_playback::reset(0);
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    *state = State { restore: true, ..State::default() };
}

pub(crate) fn take_restore() -> bool {
    std::mem::take(&mut STATE.lock().unwrap_or_else(|err| err.into_inner()).restore)
}

pub(crate) fn playing() -> bool { current().is_some_and(|run| !run.preview) }

pub(crate) fn current() -> Option<Arc<Run>> {
    STATE.lock().unwrap_or_else(|err| err.into_inner()).run.clone()
}

pub(crate) fn pending() -> Option<Arc<Run>> {
    let state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    if state.queued { state.run.clone() } else { None }
}

pub(crate) fn consume_pending() {
    STATE.lock().unwrap_or_else(|err| err.into_inner()).queued = false;
}

fn set_status(seed: u64, message: String) {
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    if state.run.as_ref().is_some_and(|run| run.seed == seed) { state.status = Some(message); }
}

pub(crate) fn status() -> Option<String> {
    STATE.lock().unwrap_or_else(|err| err.into_inner()).status.clone()
}

pub(crate) fn cast_report(index: usize) -> Option<String> {
    let run = current().filter(|run| !run.preview)?;
    let cast = run.scenario.casts.get(index)?;
    let confirmed = run.confirmed.lock().unwrap_or_else(|err| err.into_inner());
    let (tick, result) = match confirmed[index] {
        Some(tick) => (tick.saturating_sub(1), "시전 확인"),
        None if crate::arena_playback::displayed_tick() > cast.tick + CAST_GRACE => (cast.tick, "시전 조건 미충족"),
        None => (cast.tick, "대기"),
    };
    Some(format!("{tick}틱 · {} · 대상 {} · {result}", cast.action.name(), cast.target))
}

pub(crate) fn reject(message: &str) {
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    *state = State { status: Some(message.to_string()), ..State::default() };
}

pub(crate) struct Match;

impl StableMatchHook for Match {
    fn on_match_tick(&self, sim: &mut StableSim<'_>, _rng: u64) {
        let Some(run) = current().filter(|run| run.seed == sim.seed()) else { return };
        let tick = sim.tick();
        if tick == 1 {
            let Some(mut actors) = run.bind_actors(sim) else {
                set_status(run.seed, "챔피언 배치에 실패했습니다.".into());
                return;
            };
            for (index, actor) in actors.iter_mut().enumerate() {
                let level = run.required_level(index);
                if actor.level < level { arena_native::grant_level(run.seed, actor.player, level); }
                let (x, y) = run.position(index);
                sim.entity_set_pos(actor.entity, x, y);
                let hp = run.scenario.units[index].hp;
                if hp != 0 {
                    let max = sim.entity(EntityHandleV1::from_id(actor.entity)).map_or(hp, |entity| entity.hp().1);
                    sim.entity_set_hp(actor.entity, hp.min(max));
                }
                if let Some(entity) = sim.entity(EntityHandleV1::from_id(actor.entity)) {
                    actor.hp = entity.hp().0;
                    actor.level = entity.level();
                }
                log(format_args!("arena actor seed={} index={index} entity={} lv={} hp={} pos=({x},{y})",
                    run.seed, actor.entity, actor.level, actor.hp));
            }
            if run.scenario.showcase {
                let towers: Vec<_> = (0..sim.entity_count()).filter_map(|index| sim.entity_at(index))
                    .filter(|entity| entity.is_tower()).map(|entity| (entity.id(), entity.team())).collect();
                for (index, (tower, team)) in towers.into_iter().enumerate() {
                    let side = if team == 0 { 110_000 } else { 850_000 };
                    sim.entity_set_pos(tower, side, 250_000 + index as u64 * 24_000);
                }
            }
            *run.actors.lock().unwrap_or_else(|err| err.into_inner()) = actors;
            run.placed.store(true, Ordering::Release);
            if !run.preview { set_status(run.seed, format!("시전 순서 {}개 · {}틱", run.scenario.casts.len(), run.last_tick())); }
        }
        if !run.placed.load(Ordering::Acquire) { return; }
        let actors = run.actors.lock().unwrap_or_else(|err| err.into_inner());
        if tick > 1 && (run.preview || (!run.scenario.showcase && run.latest_cast.load(Ordering::Relaxed) == 0)) {
            for (index, actor) in actors.iter().enumerate() {
                let (x, y) = run.position(index);
                sim.entity_set_pos(actor.entity, x, y);
            }
        }
        if tick == 1 || tick % 10 == 0 || tick == run.last_tick() {
            let readings = actors.iter().map(|actor| {
                let Some(entity) = sim.entity(EntityHandleV1::from_id(actor.entity)) else { return Default::default() };
                crate::arena_range::Reading { pos: entity.pos(), hp: entity.hp(),
                    range: arena_native::action_ranges(run.seed, actor.entity) }
            }).collect();
            crate::arena_range::update_readings(readings);
        }
        if !run.preview {
            if let Some(actor) = crate::arena_playback::follow_unit().and_then(|index| actors.get(index)) {
                if let Some(entity) = sim.entity(EntityHandleV1::from_id(actor.entity)) {
                    crate::arena_placement::focus(entity.pos());
                }
            }
            for cast in run.scenario.casts.iter().filter(|cast| cast.tick == tick + 1) {
                if !sim.entity_reduce_cooldown(actors[0].entity, cast.action.skill_slot(), usize::MAX / 2) {
                    arena_native::reset_cooldown(run.seed, actors[0].player, cast.action.skill_slot().code() as usize);
                }
            }
            if tick == run.last_tick() {
                let health = actors.iter().map(|actor| sim.entity(EntityHandleV1::from_id(actor.entity))
                    .map_or(0, |entity| entity.hp().0)).collect();
                *run.final_health.lock().unwrap_or_else(|err| err.into_inner()) = Some(health);
            }
        }
    }
}

fn finish(run: &Run, hp: &[usize]) {
    let confirmed = run.confirmed.lock().unwrap_or_else(|err| err.into_inner());
    let casts = confirmed.iter().filter(|value| value.is_some()).count();
    let actors = run.actors.lock().unwrap_or_else(|err| err.into_inner());
    let changes = actors.iter().zip(hp).skip(1).enumerate().map(|(index, (actor, &after))| {
        format!("{}번 {}→{}", index + 1, actor.hp, after)
    }).collect::<Vec<_>>().join("  ");
    log(format_args!("arena finished seed={} cast={casts}/{} hp={changes}", run.seed, confirmed.len()));
    set_status(run.seed, format!("시전 {casts}/{} · {}", confirmed.len(), changes));
}

#[derive(Clone)]
pub(crate) struct Input;

impl StablePlayerAi for Input {
    fn clone_box(&self) -> Box<dyn StablePlayerAi> { Box::new(self.clone()) }
    fn id(&self) -> String { "tfm2_ingame_lab.arena".into() }

    fn matches(&self, init: &StableAiInit) -> bool {
        arena_native::building() && pending().is_some_and(|run| run.scenario.units.iter()
            .any(|unit| unit.team == init.team && unit.name == init.champion_name))
    }

    fn think(&mut self, ctx: &mut StableAiContext<'_>, base: Option<InputV1>) -> Option<InputV1> {
        let Some(run) = current().filter(|run| run.placed.load(Ordering::Acquire)) else { return base };
        let player = ctx.player_id();
        let Some(sim) = ctx.sim() else { return base };
        if sim.seed() != run.seed { return base; }
        let actors = run.actors.lock().unwrap_or_else(|err| err.into_inner());
        let index = actors.iter().position(|actor| actor.player == player)?;
        let tick = sim.tick();
        let (hold_x, hold_y) = run.scenario.moves.iter().rev()
            .find(|&&(when, actor, _)| actor == index && when <= tick)
            .map_or_else(|| run.position(index), |&(_, _, destination)| destination);
        let idle = Some(InputV1::move_to(hold_x, hold_y));
        if run.preview || index != 0 { return idle; }
        let mut inputs = run.inputs.lock().unwrap_or_else(|err| err.into_inner());
        let selected = run.scenario.casts.iter().enumerate().rev().find(|(index, cast)| {
            let lead = if run.scenario.showcase { 20 } else { 0 };
            inputs[*index].is_none() && (cast.tick.saturating_sub(lead)..=cast.tick + CAST_GRACE).contains(&tick)
        });
        let Some((step, cast)) = selected else { return idle };
        if run.scenario.showcase && run.scenario.units[0].name == "sylas" && step > 0 && inputs[0].is_none() {
            return idle;
        }
        let Some(entity) = sim.entity(EntityHandleV1::from_id(actors[0].entity)) else { return idle };
        let Some(target) = actors.get(cast.target).and_then(|actor| sim.entity(EntityHandleV1::from_id(actor.entity))) else { return idle };
        let (x, y) = entity.pos();
        let (tx, ty) = target.pos();
        let dx = x as f64 - tx as f64;
        let dy = y as f64 - ty as f64;
        let distance = dx.hypot(dy);
        let approach = |desired: f64| {
            let coord = |center: u64, delta: f64| {
                (center as f64 + delta * desired / distance).clamp(0.0, WORLD_SIZE as f64) as u64
            };
            Some(InputV1::move_to(coord(tx, dx), coord(ty, dy)))
        };
        let edge = if run.scenario.showcase && (cast.action != Action::Ultimate || cast.target == 3 || cast.target == 4) {
            let stolen_finisher = cast.action == Action::Ultimate && cast.target == 4
                && run.scenario.units[0].name == "sylas";
            let source = if stolen_finisher { actors[3].entity } else { entity.id() };
            let taking_from_ghost = cast.action == Action::Ultimate && cast.target == 3
                && run.scenario.units[3].name == "ghost";
            arena_native::action_ranges(run.seed, source)[cast.action as usize]
                .filter(|range| range.0 > 0)
                .map(|range| {
                    let maximum = if taking_from_ghost { 54_000 }
                        else if stolen_finisher { 75_000 }
                        else { range.1 };
                    range.1.min(maximum) as f64
                })
        } else { None };
        if let Some(reach) = edge.filter(|_| distance > 1.0) {
            if distance > reach * 0.91 || (tick < cast.tick && distance < reach * 0.79) {
                return approach(reach * 0.87);
            }
        }
        if tick < cast.tick { return Some(InputV1::move_to(x, y)); }
        let candidates = [InputTargetV1::target(target.id()), InputTargetV1::pos(tx, ty),
            InputTargetV1::dir(tx as i64 - x as i64, ty as i64 - y as i64),
            InputTargetV1::target(entity.id()), InputTargetV1::NONE];
        let targets = match cast.aim {
            Aim::Auto => &candidates[..], Aim::Target => &candidates[0..1],
            Aim::Position => &candidates[1..2], Aim::Direction => &candidates[2..3],
        };
        let target_status = (run.scenario.showcase && tick == cast.tick)
            .then(|| (target.is_alive(), target.is_targetable()));
        let input = targets.iter().copied().map(|target| InputV1::action(cast.action.input(), target))
            .find(|input| ctx.is_valid_input(input));
        if let Some(input) = input {
            inputs[step] = Some(tick);
            run.latest_cast.store(tick, Ordering::Relaxed);
            log(format_args!("arena input tick={tick} step={} slot={} target_kind={}", step + 1, input.kind, input.target.kind));
            if let Some(reach) = edge {
                log(format_args!("arena showcase range tick={tick} distance={distance:.0} reach={reach:.0}"));
            }
            Some(input)
        } else {
            if let Some((alive, targetable)) = target_status {
                log(format_args!("arena showcase blocked tick={tick} step={} position=({x},{y}) target=({tx},{ty}) alive={} targetable={}",
                    step + 1, alive, targetable));
            }
            if let Some(reach) = edge.filter(|&reach| distance > reach * 0.67) {
                return approach(reach * 0.67);
            }
            if run.scenario.showcase { Some(InputV1::move_to(x, y)) } else { idle }
        }
    }
}
