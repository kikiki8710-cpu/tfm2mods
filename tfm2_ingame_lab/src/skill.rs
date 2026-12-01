use crate::{log, replay};
use mod_api_stable::{
    InputKindV1, InputTargetV1, InputV1, LaneV1, StableAiContext, StableAiInit,
    StableMatchHook, StablePlayerAi, StableSim,
};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const CASTER_POS: (u64, u64) = (480_000, 480_000);
const STOP_TICK: usize = 600;
const UNSET_HP: usize = usize::MAX;

pub(crate) const LANES: [LaneV1; 5] = [
    LaneV1::Top, LaneV1::Jungle, LaneV1::Mid, LaneV1::Bottom, LaneV1::Support,
];
pub(crate) const LANE_NAMES: [&str; 5] = ["탑", "정글", "미드", "원딜", "서폿"];

#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub lanes: [usize; 2],
    pub distance: u64,
    pub cast_seconds: usize,
}

struct Run {
    seed: u64,
    athletes: [usize; 2],
    settings: Settings,
    placed: AtomicBool,
    sent: AtomicBool,
    target_hp: AtomicUsize,
}

#[derive(Clone, Copy)]
pub(crate) struct ResultSummary {
    pub sent: bool,
    pub hp_before: usize,
    pub hp_after: usize,
}

static RUN: Mutex<Option<Arc<Run>>> = Mutex::new(None);
static RESULT: Mutex<Option<ResultSummary>> = Mutex::new(None);
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn current() -> Option<Arc<Run>> {
    RUN.lock().unwrap_or_else(|err| err.into_inner()).clone()
}

pub(crate) fn clear() {
    *RUN.lock().unwrap_or_else(|err| err.into_inner()) = None;
}

pub(crate) fn take_result() -> Option<ResultSummary> {
    RESULT.lock().unwrap_or_else(|err| err.into_inner()).take()
}

pub(crate) fn start(record: &replay::Replay, destination: usize, settings: Settings) {
    let (Some(blue), Some(red)) = (
        record.blue.iter().find(|athlete| athlete.position == LANES[settings.lanes[0]].code()),
        record.red.iter().find(|athlete| athlete.position == LANES[settings.lanes[1]].code()),
    ) else {
        log(format_args!("skill rejected no player at selected lane id={}", record.id));
        return;
    };
    let serial = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let seed = 0x4c41_4200_0000_0000 ^ (u64::from(std::process::id()) << 24) ^ serial;
    if !replay::write_seed(destination, seed) {
        log(format_args!("skill rejected seed write id={}", record.id));
        return;
    }
    *RUN.lock().unwrap_or_else(|err| err.into_inner()) = Some(Arc::new(Run {
        seed,
        athletes: [blue.id as usize, red.id as usize],
        settings,
        placed: AtomicBool::new(false),
        sent: AtomicBool::new(false),
        target_hp: AtomicUsize::new(UNSET_HP),
    }));
    log(format_args!("skill queued id={} seed={seed} caster={} target={} lanes={:?} distance={} cast_seconds={}",
        record.id, blue.champion, red.champion, settings.lanes, settings.distance, settings.cast_seconds));
}

fn player(sim: &StableSim<'_>, team: usize, lane: LaneV1) -> Option<(usize, (u64, u64), usize)> {
    let entity = (0..sim.player_count())
        .filter_map(|index| sim.player_at(index))
        .find(|player| player.team() == team && player.lane() == Some(lane))?
        .champion()?;
    Some((entity.id(), entity.pos(), entity.hp().0))
}

pub(crate) struct Match;

impl StableMatchHook for Match {
    fn on_match_start(&self, sim: &mut StableSim<'_>) {
        if let Some(run) = current().filter(|run| run.seed == sim.seed()) {
            log(format_args!("skill match start seed={} players={}", run.seed, sim.player_count()));
        }
    }

    fn on_match_tick(&self, sim: &mut StableSim<'_>, _rng_seed: u64) {
        let Some(run) = current().filter(|run| run.seed == sim.seed()) else { return };
        let tick = sim.tick();
        let caster = player(sim, 0, LANES[run.settings.lanes[0]]);
        let target = player(sim, 1, LANES[run.settings.lanes[1]]);
        if let (Some((caster, _, _)), Some((target, _, hp))) = (caster, target) {
            let target_x = CASTER_POS.0 + run.settings.distance * 1_000;
            if !run.placed.load(Ordering::Acquire)
                && sim.entity_set_pos(caster, CASTER_POS.0, CASTER_POS.1)
                && sim.entity_set_pos(target, target_x, CASTER_POS.1)
            {
                run.target_hp.store(hp, Ordering::Relaxed);
                run.placed.store(true, Ordering::Release);
                log(format_args!("skill placed tick={tick} caster={caster} target={target} hp={hp}"));
            }
        }
        if tick == STOP_TICK {
            let before = run.target_hp.load(Ordering::Relaxed);
            let sent = run.sent.load(Ordering::Relaxed);
            // A missing entity after placement means the target died.
            let hp = target.map_or(0, |(_, _, hp)| hp);
            log(format_args!("skill end tick={tick} input={sent} target_hp={before}->{hp}"));
            *RESULT.lock().unwrap_or_else(|err| err.into_inner()) = Some(ResultSummary {
                sent, hp_before: before, hp_after: hp,
            });
        }
        if tick >= STOP_TICK {
            sim.force_end(true);
        }
    }
}

#[derive(Clone)]
pub(crate) struct Input;

impl StablePlayerAi for Input {
    fn clone_box(&self) -> Box<dyn StablePlayerAi> { Box::new(self.clone()) }

    fn id(&self) -> String { "tfm2_ingame_lab.skill".into() }

    fn matches(&self, init: &StableAiInit) -> bool {
        current().is_some_and(|run| {
            run.athletes.get(init.team) == Some(&init.athlete_id)
                && init.lane == Some(LANES[run.settings.lanes[init.team]])
        })
    }

    fn think(&mut self, ctx: &mut StableAiContext<'_>, base: Option<InputV1>) -> Option<InputV1> {
        let Some(run) = current() else { return base };
        let team = ctx.team();
        if run.athletes.get(team) != Some(&ctx.athlete_id()) {
            return base;
        }
        let Some(sim) = ctx.sim() else { return base };
        if sim.seed() != run.seed {
            return base;
        }
        let tick = sim.tick();
        let Some((_, (x, y), _)) = player(&sim, team, LANES[run.settings.lanes[team]]) else { return base };
        let hold = Some(InputV1::move_to(x, y));
        if team != 0 || tick < 60 * run.settings.cast_seconds || !run.placed.load(Ordering::Acquire)
            || run.sent.load(Ordering::Relaxed)
        {
            return hold;
        }
        let Some((target, (tx, ty), _)) = player(&sim, 1, LANES[run.settings.lanes[1]]) else { return hold };
        let targets = [
            InputTargetV1::target(target),
            InputTargetV1::pos(tx, ty),
            InputTargetV1::dir(tx as i64 - x as i64, ty as i64 - y as i64),
            InputTargetV1::NONE,
        ];
        let cast = targets.into_iter().map(|target| InputV1::action(InputKindV1::Skill, target))
            .find(|input| ctx.is_valid_input(input));
        if let Some(input) = cast {
            run.sent.store(true, Ordering::Relaxed);
            log(format_args!("skill input tick={tick} target_kind={}", input.target.kind));
            return Some(input);
        }
        hold
    }
}
