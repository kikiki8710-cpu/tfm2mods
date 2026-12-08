use crate::format::{Bracket, Fixture, Format, Seed, Slot};
use crate::native::Game;
use crate::season::{self, get, load_match, CupSchedule, Day, Schedule};
use mod_api_stable::{RecordKindV1 as Kind, StableServerCtx};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const RULE_PREFIX: &str = "cup_rules.v1.";
/// ★v0.2.15 2팀 진출 플레이인이 든 규칙은 이 키에 둔다. v0.2.14 이하는 `cup_rules.v1.` 만 읽어 이 규칙을 아예 못 본다 —
/// 같은 키에 두면 옛 판이 `second_seed` 를 버린 채 읽어 참가팀 수 검증에 실패하고, 옛 `refresh` 는 그 자리에서 멈춰
/// **다른 국제대회 규칙 갱신까지** 멈춘다(`rule.validate()?`). 키를 나누면 옛 판에선 이 규칙만 빠진다.
const RULE_PREFIX_V2: &str = "cup_rules.v2.";
pub const MAX_CUP_ENTRANTS: Seed = 24;
pub const MAX_PLAY_IN_TEAMS: Seed = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CupSeed {
    Default(Seed),
    League { id: usize, rank: Seed },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub format: Format,
    pub entrants: Vec<CupSeed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_in: Option<PlayIn>,
    pub applied: Option<usize>,
    pub skip: Option<usize>,
    /// false = 게임 기준(게임이 정한 진출 자리 안에서만) · true = 자유 지정.
    /// v0.2.2 이전 규칙에는 이 필드가 없고 자유 지정으로 동작했으므로 기본값은 true.
    #[serde(default = "legacy_free")]
    pub free: bool,
}

fn legacy_free() -> bool {
    true
}

/// 게임이 이 국제대회에 배정한 (리그, 리그 안 순위) 자리 — 게임의 시드 순서(순위, 지역 레이팅 순)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Berths {
    pub slots: Vec<(usize, Seed)>,
    pub source: BerthSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BerthSource {
    /// 이번 대회 대진이 이미 만들어져 실제 진출팀이 정해짐
    Drawn,
    /// 게임이 이번 시즌 배정을 이미 계산해 둠(시즌 개막 직전)
    Season { year: usize, season: u8 },
    /// 이번 시즌 배정이 아직 없어 가장 최근 배정으로 짐작함
    Estimate { year: usize, season: u8 },
}

fn first_division_leagues(ctx: &StableServerCtx<'_>) -> BTreeMap<usize, usize> {
    let mut regions = BTreeMap::new();
    for id in ctx.record_ids(Kind::League) {
        let Ok(record) = get::<Value>(ctx, Kind::League, id, "") else {
            continue;
        };
        let number = |key: &str| record.get(key).and_then(Value::as_u64);
        if number("division") != Some(0) {
            continue;
        }
        if let Some(region) = number("region").or_else(|| number("region_id")) {
            regions.entry(region as usize).or_insert(id);
        }
    }
    regions
}

pub fn berths(ctx: &StableServerCtx<'_>, tournament: usize) -> Option<Berths> {
    let ty = cup_type(ctx, tournament).ok()?;
    if let Some(competition) = latest_competition(ctx, tournament).ok().flatten() {
        let record: Value = get(ctx, Kind::TournamentCompetition, competition, "").ok()?;
        if record.get("finalized").and_then(Value::as_bool) == Some(false) {
            let original = season::original_cup_seeds(ctx, competition);
            if let Some(seeds) = original.as_ref().or_else(|| record.get("team_seeds")) {
                if let Ok(roster) = cup_roster(ctx, seeds) {
                    if !roster.is_empty() {
                        return Some(Berths {
                            slots: roster.into_iter().map(|(_, rank, league)| (league, rank)).collect(),
                            source: BerthSource::Drawn,
                        });
                    }
                }
            }
        }
    }
    let game = Game::open(ctx).ok()?;
    let year = (game.date()? >> 13) as usize;
    let cache = game.seed_cache()?;
    let wanted = if ty < 2 {
        Some(ty)
    } else {
        cache.iter().filter(|entry| entry.year == year).map(|entry| entry.season).max()
    };
    let exact = wanted.and_then(|season| {
        cache.iter().find(|entry| entry.year == year && entry.season == season)
    });
    let (entry, source) = match exact {
        Some(entry) => (entry, BerthSource::Season { year, season: entry.season }),
        None => {
            let entry = cache
                .iter()
                .filter(|entry| wanted.is_none_or(|season| entry.season == season))
                .max_by_key(|entry| (entry.year, entry.season))
                .or_else(|| cache.iter().max_by_key(|entry| (entry.year, entry.season)))?;
            (entry, BerthSource::Estimate { year: entry.year, season: entry.season })
        }
    };
    let leagues = first_division_leagues(ctx);
    let group = match ty {
        0 | 1 => 0,
        2 => 1,
        _ => 2,
    };
    let mut slots = vec![];
    for (order, slot) in entry.groups[group].iter().enumerate() {
        let Some(&league) = leagues.get(&slot.region) else {
            continue;
        };
        // Challengers take the ranks right after that region's Champions·Masters berths.
        let offset = if group == 0 {
            0
        } else {
            entry.groups[0]
                .iter()
                .find(|cm| cm.region == slot.region)
                .map_or(0, |cm| cm.slots)
        };
        for rank in offset + 1..=offset + slot.slots {
            let rank = Seed::try_from(rank).ok().filter(|rank| (1..=16).contains(rank))?;
            slots.push((rank, order, league));
        }
    }
    slots.sort();
    (!slots.is_empty()).then(|| Berths {
        slots: slots.into_iter().map(|(rank, _, league)| (league, rank)).collect(),
        source,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlayIn {
    pub bracket: Bracket,
    pub main_seed: Seed,
    /// ★v0.2.15 2팀 진출: 플레이인 결승을 치르지 않고 결승의 두 자리(slots[0] → `main_seed`, slots[1] → 이 자리)가 본선으로 간다.
    /// None = 1팀 진출(결승 승자 → `main_seed`, v0.2.14 까지와 같음).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_seed: Option<Seed>,
}

impl PlayIn {
    pub fn validate(&self, main_teams: Seed) -> Result<(), String> {
        self.bracket.validate()?;
        if !(2..=MAX_PLAY_IN_TEAMS).contains(&self.bracket.seeds)
            || !(1..=main_teams).contains(&self.main_seed)
        {
            return Err(crate::lang::l("플레이인 참가 팀 수 또는 본선 진출 자리를 확인하세요.", "Check the play-in team count or the main-stage slot for its winner.").into());
        }
        if let Some(second) = self.second_seed {
            if !(1..=main_teams).contains(&second) || second == self.main_seed {
                return Err(crate::lang::l("플레이인 두 진출팀의 본선 자리를 서로 다르게 고르세요.", "Pick two different main-stage slots for the two play-in qualifiers.").into());
            }
            let last = self.bracket.matches.last().expect("validated bracket has a final");
            if last.slots.iter().any(|slot| matches!(slot, Slot::Seed(_))) {
                return Err(crate::lang::l(
                    "플레이인에서 2팀이 진출하려면 결승의 두 자리가 모두 앞 경기 결과여야 합니다. 플레이인 팀 수를 늘리세요.",
                    "For two play-in qualifiers both final slots must come from earlier matches. Add more play-in teams.",
                ).into());
            }
        }
        Ok(())
    }

    /// 본선에 올라가는 팀 수(1 또는 2)
    pub fn advance(&self) -> usize {
        1 + usize::from(self.second_seed.is_some())
    }

    /// 실제로 치르는 플레이인 경기 — 2팀 진출이면 결승을 뺀다.
    pub fn played(&self) -> &[Fixture] {
        let matches = &self.bracket.matches[..];
        if self.second_seed.is_some() { &matches[..matches.len().saturating_sub(1)] } else { matches }
    }

    /// 치르는 경기의 라운드 수
    pub fn rounds(&self) -> usize {
        self.played().last().map_or(0, |fixture| usize::from(fixture.round))
    }

    /// 치르는 경기만 남긴 대진(순위 화면 대진표용 · 2팀 진출이면 끝이 두 갈래라 `Bracket::validate` 는 통과하지 않는다)
    pub fn played_bracket(&self) -> Bracket {
        Bracket { seeds: self.bracket.seeds, matches: self.played().to_vec() }
    }

    /// 플레이인에서 본선으로 가는 (본선 자리, 플레이인 대진 안 출처) — 1팀 진출 = [(main_seed, 결승 승자)]
    pub fn exits(&self) -> Vec<(Seed, Slot)> {
        let count = self.bracket.matches.len();
        match (self.second_seed, self.bracket.matches.last()) {
            (Some(second), Some(last)) => vec![(self.main_seed, last.slots[0]), (second, last.slots[1])],
            _ => vec![(self.main_seed, Slot::Winner(count))],
        }
    }

    pub fn is_exit(&self, seed: Seed) -> bool {
        seed == self.main_seed || self.second_seed == Some(seed)
    }

    /// 본선 직행 자리 → 참가팀 목록 칸(플레이인 진출 자리는 None)
    pub fn direct_index(&self, seed: Seed) -> Option<usize> {
        if self.is_exit(seed) {
            return None;
        }
        let before = [Some(self.main_seed), self.second_seed].into_iter().flatten().filter(|&exit| exit < seed).count();
        Some(usize::from(seed - 1) - before)
    }

    /// 본선 직행 자리를 참가팀 목록 순서대로
    pub fn direct_seeds(&self, main_teams: Seed) -> Vec<Seed> {
        (1..=main_teams).filter(|&seed| !self.is_exit(seed)).collect()
    }
}

pub fn entrant_count(format: &Format, play_in: Option<&PlayIn>) -> usize {
    usize::from(format.entrants())
        + play_in.map_or(0, |stage| {
            usize::from(stage.bracket.seeds).saturating_sub(stage.advance())
        })
}

impl Rule {
    fn validate(&self) -> Result<(), String> {
        self.format.validate()?;
        if let Some(play_in) = &self.play_in {
            play_in.validate(self.format.entrants())?;
        }
        let count = entrant_count(&self.format, self.play_in.as_ref());
        if self.entrants.len() != count
            || self.entrants.iter().collect::<BTreeSet<_>>().len() != count
            || self.entrants.iter().any(|seed| match seed {
                CupSeed::Default(index) => !(1..=MAX_CUP_ENTRANTS).contains(index),
                CupSeed::League { rank, .. } => !(1..=16).contains(rank),
            })
        {
            return Err(crate::lang::l("국제대회 참가 시드를 중복 없이 지정하세요.", "Pick each international entrant only once.").into());
        }
        Ok(())
    }
}

fn rule_key(id: usize, rule: &Rule) -> String {
    let two = rule.play_in.as_ref().is_some_and(|stage| stage.second_seed.is_some());
    format!("{}{id}", if two { RULE_PREFIX_V2 } else { RULE_PREFIX })
}

fn read_rule(ctx: &StableServerCtx<'_>, key: &str) -> Option<Rule> {
    serde_json::from_str(&ctx.save_get_string(key)?).ok()
}

/// 저장된 국제대회 규칙(v2 키 우선)
pub fn current_rule(ctx: &StableServerCtx<'_>, id: usize) -> Option<Rule> {
    read_rule(ctx, &format!("{RULE_PREFIX_V2}{id}")).or_else(|| read_rule(ctx, &format!("{RULE_PREFIX}{id}")))
}

/// 규칙이 저장된 국제대회 id(v1·v2 키 합침)
fn rule_ids(ctx: &StableServerCtx<'_>) -> BTreeSet<usize> {
    ctx.save_keys().iter()
        .filter_map(|key| key.strip_prefix(RULE_PREFIX_V2).or_else(|| key.strip_prefix(RULE_PREFIX))?.parse::<usize>().ok())
        .collect()
}

/// ★v0.2.11 이 국제대회 회차(TournamentCompetition)에 적용된 규칙의 플레이인 — v0.2.10 이하로 적용해 계획에 플레이인 대진이
/// 없는 세이브의 순위 화면 대진표용. 적용 뒤 규칙을 바꿨을 수 있어 호출자가 경기 수를 맞춰 본다.
pub(crate) fn applied_play_in(ctx: &StableServerCtx<'_>, competition: usize) -> Option<PlayIn> {
    rule_ids(ctx).into_iter()
        .filter_map(|id| current_rule(ctx, id))
        .find(|rule| rule.applied == Some(competition))?
        .play_in
}

pub(crate) fn store_rule(ctx: &mut StableServerCtx<'_>, id: usize, rule: &Rule) -> Result<(), String> {
    let key = rule_key(id, rule);
    if !serde_json::to_string(rule).is_ok_and(|json| ctx.save_set_string(&key, &json)) {
        return Err(crate::lang::l("국제대회 설정을 세이브에 기록하지 못했습니다.", "Could not write the international rules to the save.").into());
    }
    // 다른 쪽 키에 남은 옛 규칙을 치운다(1팀 ↔ 2팀 진출을 바꿨을 때). 지우지 못하면 읽을 수 없는 값으로 덮는다
    // (옛 판·새 판 모두 읽기 실패 = 규칙 없음으로 본다).
    for prefix in [RULE_PREFIX, RULE_PREFIX_V2] {
        let other = format!("{prefix}{id}");
        if other != key && ctx.save_get_string(&other).is_some()
            && !ctx.save_remove_key(&other) && !ctx.save_set_string(&other, "")
        {
            return Err(crate::lang::l("이전 국제대회 설정을 지우지 못했습니다.", "Could not remove the previous international rules.").into());
        }
    }
    Ok(())
}

fn cup_type(ctx: &StableServerCtx<'_>, tournament: usize) -> Result<u8, String> {
    match get::<String>(ctx, Kind::Tournament, tournament, "ty")?.as_str() {
        "Masters" => Ok(0),
        "Champions" => Ok(1),
        "ChallengersEastern" => Ok(2),
        "ChallengersWestern" => Ok(3),
        _ => Err(crate::lang::l("이 국제대회 유형의 일정을 읽을 수 없습니다.", "Cannot read the schedule of this international event type.").into()),
    }
}

fn latest_competition(
    ctx: &StableServerCtx<'_>,
    tournament: usize,
) -> Result<Option<usize>, String> {
    let competitions: Vec<usize> = get(ctx, Kind::Tournament, tournament, "competitions")?;
    Ok(competitions.last().copied())
}

pub(crate) fn regular_positions(ctx: &StableServerCtx<'_>, competition: usize) -> Result<Vec<usize>, String> {
    let standings: BTreeMap<usize, BTreeMap<String, i64>> =
        get(ctx, Kind::LeagueCompetition, competition, "standings")?;
    let mut standings: Vec<_> = standings.into_iter().collect();
    standings.sort_by_key(|(id, row)| {
        let value = |field| row.get(field).copied().unwrap_or(0);
        (
            Reverse(value("win")),
            Reverse(value("set_win") - value("set_lose")),
            *id,
        )
    });
    Ok(standings.into_iter().map(|(id, _)| id).collect())
}

fn additional_seed(ctx: &StableServerCtx<'_>, league: usize, rank: Seed) -> Result<usize, String> {
    let ids: Vec<usize> = get(ctx, Kind::League, league, "competitions")?;
    for competition in ids.into_iter().rev() {
        if !get::<bool>(ctx, Kind::LeagueCompetition, competition, "finalized")? {
            continue;
        }
        let regular = regular_positions(ctx, competition)?;
        let ids: Vec<usize> = get(ctx, Kind::LeagueCompetition, competition, "playoffs")?;
        let mut last_results = BTreeMap::new();
        for id in ids {
            let (game, _) = load_match(ctx, id)?;
            let Some(end) = game.running_state.get("End") else {
                continue;
            };
            for (field, won) in [("winner", true), ("loser", false)] {
                if let Some(team) = end.get(field).and_then(Value::as_u64) {
                    let key = (game.date.clone(), won);
                    let slot = last_results
                        .entry(team as usize)
                        .or_insert_with(|| key.clone());
                    if *slot < key {
                        *slot = key;
                    }
                }
            }
        }
        let mut positions: Vec<_> = regular.iter().enumerate().collect();
        positions.sort_by(|(index_a, a), (index_b, b)| {
            last_results
                .get(b)
                .cmp(&last_results.get(a))
                .then_with(|| index_a.cmp(index_b))
        });
        if let Some((_, team)) = positions.get(usize::from(rank) - 1) {
            return Ok(**team);
        }
    }
    Err(crate::tr!(
        "리그 {league}의 {rank}위 팀이 아직 확정되지 않았습니다.", "League {league} rank {rank} is not decided yet."
    ))
}

fn cup_roster(
    ctx: &StableServerCtx<'_>,
    team_seeds: &Value,
) -> Result<Vec<(usize, Seed, usize)>, String> {
    let mut roster = vec![];
    let seeds = team_seeds
        .as_object()
        .ok_or(crate::lang::l("국제대회 참가 시드를 읽을 수 없습니다.", "Cannot read the international seeds."))?;
    for (team, seed) in seeds {
        let team: usize = team
            .parse()
            .map_err(|_| crate::lang::l("국제대회의 팀 ID를 읽을 수 없습니다.", "Cannot read a team id of the international event."))?;
        let rank = seed
            .as_u64()
            .and_then(|rank| Seed::try_from(rank).ok())
            .ok_or(crate::lang::l("국제대회 시드를 읽을 수 없습니다.", "Cannot read an international seed."))?;
        let league = ctx
            .team_get_i64(team, "league_id")
            .and_then(|id| usize::try_from(id).ok())
            .unwrap_or(usize::MAX);
        roster.push((team, rank, league));
    }
    roster.sort_by_key(|&(team, rank, league)| (rank, league, team));
    Ok(roster)
}

fn resolve_entrants(
    ctx: &StableServerCtx<'_>,
    team_seeds: &Value,
    selections: &[CupSeed],
) -> Result<Vec<(usize, Seed)>, String> {
    let stock = cup_roster(ctx, team_seeds)?;
    let mut seen = BTreeSet::new();
    let mut result = vec![];
    // Explicit selections take priority over automatic stock berths.
    for selection in selections {
        let participant = match *selection {
            CupSeed::League { id, rank } => {
                let team = match stock
                    .iter()
                    .find(|&&(_, place, league)| league == id && place == rank)
                {
                    Some(&(team, _, _)) => team,
                    None => additional_seed(ctx, id, rank)?,
                };
                if !seen.insert(team) {
                    return Err(crate::lang::l("같은 팀을 국제대회에 두 번 배정했습니다.", "The same team was entered twice.").into());
                }
                Some((team, rank))
            }
            CupSeed::Default(_) => None,
        };
        result.push(participant);
    }
    for (selection, participant) in selections.iter().zip(&mut result) {
        if let CupSeed::Default(index) = selection {
            let pick = stock
                .get(usize::from(*index) - 1)
                .filter(|&&(team, _, _)| !seen.contains(&team))
                .or_else(|| stock.iter().find(|&&(team, _, _)| !seen.contains(&team)))
                .ok_or(
                    crate::lang::l("게임 기본 진출팀이 부족합니다. 참가팀 탭에서 리그와 순위를 추가로 지정하세요.", "Not enough default qualifiers. Pick more leagues and ranks on the Entrants tab."),
                )?;
            seen.insert(pick.0);
            *participant = Some((pick.0, pick.1));
        }
    }
    Ok(result.into_iter().flatten().collect())
}

/// try_schedule 결과
enum Outcome {
    /// 이번 대회에 규칙을 적용했다 (대회 id, 안내 문구)
    Applied(usize, String),
    /// ★v0.2.10 이번 대회는 이미 시작돼(경기가 진행됐거나 날짜가 지났다) 다시는 적용할 수 없다 — 다음 대회를 기다린다.
    /// 되돌릴 수 없는 상태만 여기로 온다(경기 상태는 Wait 로 돌아가지 않고 날짜는 앞으로만 간다).
    Started(usize),
    /// 아직 판단할 수 없다(대진 생성 전·날짜 미정 등) — 다음 틱에 다시 본다.
    Waiting,
}

fn try_schedule(
    ctx: &mut StableServerCtx<'_>,
    id: usize,
    rule: &Rule,
) -> Result<Outcome, String> {
    let Some(competition) = latest_competition(ctx, id)? else {
        return Ok(Outcome::Waiting);
    };
    if Some(competition) == rule.skip || Some(competition) == rule.applied {
        return Ok(Outcome::Waiting);
    }
    // ★v0.2.10 대회 레코드 전체는 적용할 때만 읽는다(매 틱 확인은 필드만)
    let finalized: Value = get(ctx, Kind::TournamentCompetition, competition, "finalized")?;
    if finalized.as_bool() != Some(false) {
        return Ok(Outcome::Waiting);
    }
    let mut old = vec![];
    for field in ["group_matches", "tournament_matches"] {
        let ids: Value = get(ctx, Kind::TournamentCompetition, competition, field)?;
        let ids = ids
            .as_array()
            .ok_or(crate::lang::l("국제대회 경기 목록을 읽을 수 없습니다.", "Cannot read the international match list."))?;
        for id in ids {
            let id = id.as_u64().ok_or(crate::lang::l("국제대회 경기 ID를 읽을 수 없습니다.", "Cannot read an international match id."))?;
            old.push(load_match(ctx, id as usize)?);
        }
    }
    if old.is_empty() {
        return Ok(Outcome::Waiting);
    }
    let game = Game::open(ctx)?;
    let today = Day::native(game.date().ok_or(crate::lang::l("현재 게임 날짜를 읽을 수 없습니다.", "Cannot read the current game date."))?);
    // 시작된 경기·지난 날짜는 되돌릴 수 없다 → 이 대회는 포기(Started). 날짜를 못 읽는 경기는 나중에 정해질 수 있어 Waiting.
    if old.iter().any(|(game, _)| {
        !game.editable() || Day::read(&game.date).is_some_and(|date| date <= today)
    }) {
        return Ok(Outcome::Started(competition));
    }
    if old.iter().any(|(game, _)| Day::read(&game.date).is_none()) {
        return Ok(Outcome::Waiting);
    }
    let record: Value = get(ctx, Kind::TournamentCompetition, competition, "")?;
    let final_day = game
        .cup_deadline(cup_type(ctx, id)?)
        .map(Day::native)
        .or_else(|| {
            old.iter()
                .filter_map(|(game, _)| Day::read(&game.date))
                .max()
        })
        .ok_or(crate::lang::l("국제대회 결승일을 확인할 수 없습니다.", "Cannot find the date of the international final."))?;
    let original = season::original_cup_seeds(ctx, competition);
    let seeds = original
        .as_ref()
        .or_else(|| record.get("team_seeds"))
        .ok_or(crate::lang::l("국제대회 참가 시드를 읽을 수 없습니다.", "Cannot read the international seeds."))?;
    let entrants = resolve_entrants(ctx, seeds, &rule.entrants)?;
    let schedule = Schedule {
        competition,
        old,
        earliest: today,
        cup: Some(CupSchedule {
            record,
            final_day,
            entrants,
            play_in: rule.play_in.clone(),
        }),
    };
    let message = season::apply_schedule(ctx, &game, schedule, rule.format.clone())?;
    Ok(Outcome::Applied(competition, message))
}

pub fn apply(
    ctx: &mut StableServerCtx<'_>,
    id: usize,
    format: Format,
    entrants: Vec<CupSeed>,
    play_in: Option<PlayIn>,
    free: bool,
) -> Result<String, String> {
    cup_type(ctx, id)?;
    let mut rule = Rule {
        format,
        entrants,
        play_in,
        applied: None,
        skip: None,
        free,
    };
    rule.validate()?;
    let message = match try_schedule(ctx, id, &rule)? {
        Outcome::Applied(competition, message) => {
            rule.applied = Some(competition);
            message
        }
        Outcome::Started(comp) => {
            // ★v0.2.10 이미 시작된 대회는 그대로 두고 다음 대회를 기다린다(refresh 가 매 틱 다시 읽지 않게 기록)
            rule.skip = Some(comp);
            crate::lang::l("국제대회 규칙을 저장했습니다. 새 대진이 생성되면 자동 적용됩니다.", "International rules saved. They apply automatically when the new bracket is drawn.").into()
        }
        Outcome::Waiting => {
            // A competition that already started is left playable while the next edition is queued.
            if let Some(comp) = latest_competition(ctx, id)? {
                let finished: bool = get(ctx, Kind::TournamentCompetition, comp, "finalized")?;
                if finished {
                    rule.skip = Some(comp);
                }
            }
            crate::lang::l("국제대회 규칙을 저장했습니다. 새 대진이 생성되면 자동 적용됩니다.", "International rules saved. They apply automatically when the new bracket is drawn.").into()
        }
    };
    store_rule(ctx, id, &rule)?;
    Ok(message)
}

pub fn refresh(ctx: &mut StableServerCtx<'_>) -> Result<(), String> {
    // ★v0.2.15 규칙 하나가 틀려도 나머지 대회는 계속 갱신한다(전: 첫 오류에서 `?` 로 멈춰 뒤 대회 규칙이 적용되지 않았다).
    let mut errors = vec![];
    for id in rule_ids(ctx) {
        if let Err(error) = refresh_one(ctx, id) {
            errors.push(error);
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n")) }
}

fn refresh_one(ctx: &mut StableServerCtx<'_>, id: usize) -> Result<(), String> {
    {
        let Some(mut rule) = current_rule(ctx, id) else {
            return Ok(());
        };
        rule.validate()?;
        match try_schedule(ctx, id, &rule)? {
            Outcome::Applied(competition, _) => {
                rule.applied = Some(competition);
                rule.skip = None;
                store_rule(ctx, id, &rule)?;
            }
            // ★v0.2.10(12-07) 시작된 대회를 기록해 둔다 — 전에는 대회가 끝날 때까지 매 관리 틱(두 번)마다 대회 전 경기를
            // 통째로 다시 읽어 국제대회 기간 날짜 진행이 크게 느려졌다(디시 제보: MSI 플레이인~본선).
            Outcome::Started(competition) => {
                rule.skip = Some(competition);
                store_rule(ctx, id, &rule)?;
            }
            Outcome::Waiting => {}
        }
    }
    Ok(())
}
