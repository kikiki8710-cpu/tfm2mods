use crate::format::{self, Format, Pair, ResultOfMatch, Seed, Slot};
use crate::native::{Game, NewMatch, TeamSource};
use mod_api_stable::{RecordKindV1 as Kind, StableServerCtx};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Id = usize;
type Error = String;
const PLAN_PREFIX: &str = "playoffs.v1.";
const CUP_PLAN_PREFIX: &str = "cups.v1.";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub(crate) struct Day {
    year: u32,
    ordinal: u32,
}

impl Day {
    fn month_days(year: u32) -> [u32; 12] {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        [31, 28 + u32::from(leap), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    }

    pub(crate) fn read(text: &str) -> Option<Self> {
        let mut parts = text.get(..10)?.split('-');
        let year = parts.next()?.parse().ok()?;
        let month: usize = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        let days = Self::month_days(year);
        if !(1..=12).contains(&month) || !(1..=days[month - 1]).contains(&day) {
            return None;
        }
        Some(Self { year, ordinal: day + days[..month - 1].iter().sum::<u32>() })
    }

    pub(crate) fn native(date: u32) -> Self {
        Self { year: date >> 13, ordinal: (date >> 4) & 0x1ff }
    }

    fn date_string(self) -> String {
        let mut day = self.ordinal;
        for (i, count) in Self::month_days(self.year).into_iter().enumerate() {
            if day <= count {
                return format!("{:04}-{:02}-{day:02}", self.year, i + 1);
            }
            day -= count;
        }
        unreachable!("invalid ordinal")
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Start {
    day: Day,
    hour: u8,
}

impl Start {
    fn stamp(self) -> String {
        format!("{}T{:02}:00:00", self.day.date_string(), self.hour)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Plan {
    competition: Id,
    #[serde(default)]
    cup: bool,
    format: Format,
    lead: Vec<Vec<Id>>,
    knockout: Vec<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    play_in: Vec<Id>,
    #[serde(default)]
    play_in_group: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original_cup_seeds: Option<Value>,
    ready_lead_rounds: usize,
    bracket_ready: bool,
    #[serde(default)]
    original_first: Option<Day>,
    original_final: Day,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Match {
    pub id: Id,
    pub date: String,
    pub running_state: Value,
    pub team1: Value,
    pub team2: Value,
    need_win: u8,
    replays: Vec<Id>,
    is_practice: bool,
    is_room_practice: bool,
}

impl Match {
    pub(crate) fn editable(&self) -> bool {
        self.running_state == "Wait" && self.replays.is_empty() && !self.is_practice && !self.is_room_practice
    }
}

#[derive(Debug, Deserialize)]
struct League {
    competitions: Vec<Id>,
}

pub(crate) fn get<T: DeserializeOwned>(ctx: &StableServerCtx<'_>, kind: Kind, id: Id, path: &str) -> Result<T, Error> {
    ctx.record_get_json(kind, id, path)
        .and_then(|text| serde_json::from_str(&text).ok())
        .ok_or_else(|| crate::tr!("게임 기록 {id}의 {path} 값을 읽지 못했습니다.", "Could not read {path} of game record {id}."))
}

pub(crate) fn load_match(ctx: &StableServerCtx<'_>, id: Id) -> Result<(Match, Value), Error> {
    let raw: Value = get(ctx, Kind::Match, id, "")?;
    let record: Match = serde_json::from_value(raw.clone())
        .map_err(|e| crate::tr!("경기 {id}의 저장 형식을 확인하지 못했습니다. {e}", "Could not read the stored format of match {id}. {e}"))?;
    if record.id != id {
        return Err(crate::tr!("경기 {id}의 식별자가 일치하지 않습니다.", "The id of match {id} does not match."));
    }
    Ok((record, raw))
}

fn set_json<T: Serialize>(
    ctx: &mut StableServerCtx<'_>, kind: Kind, id: Id, path: &str, value: &T,
) -> bool {
    serde_json::to_string(value).is_ok_and(|text| ctx.record_set_json(kind, id, path, &text))
}

fn key(competition: Id, cup: bool) -> String {
    let prefix = if cup { CUP_PLAN_PREFIX } else { PLAN_PREFIX };
    format!("{prefix}{competition}")
}

fn save_plan(ctx: &mut StableServerCtx<'_>, plan: &Plan) -> bool {
    serde_json::to_string(plan)
        .is_ok_and(|text| ctx.save_set_string(&key(plan.competition, plan.cup), &text))
}

pub(crate) fn saved_format(ctx: &StableServerCtx<'_>, competition: Id, cup: bool) -> Option<Format> {
    let plan: Plan = serde_json::from_str(&ctx.save_get_string(&key(competition, cup))?).ok()?;
    Some(plan.format)
}

pub(crate) fn original_cup_seeds(ctx: &StableServerCtx<'_>, competition: Id) -> Option<Value> {
    let plan: Plan = serde_json::from_str(&ctx.save_get_string(&key(competition, true))?).ok()?;
    plan.original_cup_seeds
}

fn match_edit(mut raw: Value, sources: [TeamSource; 2], need_win: u8, start: Start) -> Value {
    raw["team1"] = sources[0].json();
    raw["team2"] = sources[1].json();
    raw["need_win"] = need_win.into();
    raw["date"] = start.stamp().into();
    raw
}

fn set_matches(ctx: &mut StableServerCtx<'_>, edits: &[(Id, Value, Value)]) -> Result<(), Error> {
    for (i, (id, _, updated)) in edits.iter().enumerate() {
        if !set_json(ctx, Kind::Match, *id, "", updated) {
            rollback_matches(ctx, &edits[..i])?;
            return Err(crate::tr!("게임이 경기 {id}의 변경을 거부했습니다.", "The game rejected the change to match {id}."));
        }
    }
    Ok(())
}

fn rollback_matches(ctx: &mut StableServerCtx<'_>, edits: &[(Id, Value, Value)]) -> Result<(), Error> {
    let mut failed = vec![];
    for (id, prior, _) in edits.iter().rev() {
        if !set_json(ctx, Kind::Match, *id, "", prior) {
            failed.push(*id);
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(crate::tr!("경기 {failed:?}의 원복이 거부됐습니다. 이 세션을 저장하기 전에 기존 세이브를 다시 불러오세요.", "Restoring match {failed:?} was rejected. Reload your save before saving this session."))
    }
}

fn match_ids(ctx: &StableServerCtx<'_>, competition: Id, path: &str) -> Result<Vec<Id>, Error> {
    get(ctx, Kind::LeagueCompetition, competition, path)
}

pub(crate) enum FixtureTiming {
    Editable,
    Started,
    Unscheduled,
}

pub(crate) fn fixture_timing(
    ctx: &StableServerCtx<'_>, kind: Kind, competition: Id, fields: &[&str], today: Day,
) -> Option<FixtureTiming> {
    let mut scheduled = false;
    for field in fields {
        for id in get::<Vec<Id>>(ctx, kind, competition, field).ok()? {
            scheduled = true;
            let (fixture, _) = load_match(ctx, id).ok()?;
            if !fixture.editable() || Day::read(&fixture.date)? <= today {
                return Some(FixtureTiming::Started);
            }
        }
    }
    Some(if scheduled { FixtureTiming::Editable } else { FixtureTiming::Unscheduled })
}

fn final_index(match_count: usize) -> usize {
    // The 0.7.4 league final lookup uses the eighth slot for larger records.
    match_count.saturating_sub(1).min(7)
}

fn engine_order(chronological: &[Id]) -> Vec<Id> {
    put_final_at(chronological, final_index(chronological.len()))
}

fn put_final_at(chronological: &[Id], final_slot: usize) -> Vec<Id> {
    let mut matches = chronological.to_vec();
    if final_slot < matches.len().saturating_sub(1) {
        let final_match = matches.pop().unwrap();
        matches.insert(final_slot, final_match);
    }
    matches
}

fn cup_order(chronological: &[Id]) -> Vec<Id> {
    // TournamentCompetition resolves the final from at most the fourteenth slot.
    put_final_at(chronological, chronological.len().saturating_sub(1).min(13))
}

fn league_snapshot(
    ctx: &StableServerCtx<'_>, league_id: Id, today: Day,
) -> Result<(Id, Vec<(Match, Value)>), Error> {
    let league: League = get(ctx, Kind::League, league_id, "")?;
    for &competition in league.competitions.iter().rev() {
        let ids = match_ids(ctx, competition, "playoffs")?;
        if ids.is_empty() {
            continue;
        }
        let last: String = get(ctx, Kind::Match, ids[final_index(ids.len())], "date")?;
        if Day::read(&last).ok_or(crate::lang::l("결승 날짜의 형식을 확인할 수 없습니다.", "Cannot read the date of the final."))? < today {
            break;
        }
        let records = ids.into_iter().map(|id| load_match(ctx, id)).collect::<Result<Vec<_>, _>>()?;
        return Ok((competition, records));
    }
    Err(crate::lang::l("이 리그에 일정이 생성된 현재 시즌의 플레이오프가 없습니다.", "This league has no scheduled playoffs for the current season.").into())
}

pub(crate) fn regular_season(
    ctx: &StableServerCtx<'_>, competition: Id,
) -> Result<(Day, usize), Error> {
    let ids = match_ids(ctx, competition, "matches")?;
    let mut teams = BTreeSet::new();
    let mut last = None;
    for id in ids {
        let record = load_match(ctx, id)?.0;
        let day = Day::read(&record.date).ok_or(crate::lang::l("정규시즌 날짜를 읽을 수 없습니다.", "Cannot read the regular-season dates."))?;
        last = Some(last.map_or(day, |last: Day| last.max(day)));
        for slot in [&record.team1, &record.team2] {
            let team = slot.get("Normal").and_then(Value::as_u64).ok_or(crate::lang::l("정규시즌의 참가 팀 구성이 확정되지 않았습니다.", "The regular-season teams are not settled yet."))?;
            teams.insert(team);
        }
    }
    Ok((last.ok_or(crate::lang::l("정규시즌 경기 일정이 없습니다.", "There is no regular-season schedule."))?, teams.len()))
}

fn lead_rounds(format: &Format) -> Vec<Vec<Pair>> {
    match format {
        Format::Groups { groups, cycles, best_of, .. } => format::group_rounds(groups, *cycles, *best_of),
        Format::Swiss { .. } => vec![format::swiss_round(format, &[])],
        Format::Knockout { .. } => vec![],
    }
}

fn bracket_slots(
    slots: [Slot; 2], bracket: &[Id], source: impl Fn(Seed) -> TeamSource,
) -> [TeamSource; 2] {
    slots.map(|slot| match slot {
        Slot::Seed(seed) => source(seed),
        Slot::Winner(from) => TeamSource::Winner(bracket[from - 1]),
        Slot::Loser(from) => TeamSource::Loser(bracket[from - 1]),
    })
}

fn calendar(
    game: &Game, earliest: Day, deadline: Day, format: &Format, play_in_rounds: usize,
) -> Result<(Vec<Start>, Vec<Start>, Vec<Start>), Error> {
    let mut days = vec![];
    let now = game.date().ok_or(crate::lang::l("현재 게임 날짜를 읽을 수 없습니다.", "Cannot read the current game date."))?;
    for offset in 1..=370 {
        let day = Day::native(game.date_after(now, offset).ok_or(crate::lang::l("일정 날짜를 계산할 수 없습니다.", "Cannot calculate the schedule dates."))?);
        if day > deadline {
            break;
        }
        if day >= earliest {
            days.push(day);
        }
    }
    let lead = format.lead_match_counts().len();
    let knockout = format.bracket().rounds();
    let independent_days = if matches!(format, Format::Swiss { .. }) { lead } else { lead.div_ceil(2) };
    let play_in_min = play_in_rounds.div_ceil(2);
    let minimum = play_in_min + independent_days + knockout.div_ceil(2);
    if minimum > days.len() {
        return Err(crate::tr!("이 형식에는 최소 {minimum}일이 필요하며 결승일까지 {}일이 있습니다.", "This format needs at least {minimum} days, but only {} days remain before the final.", days.len()));
    }

    fn starts(days: &[Day], rounds: usize, compact: bool) -> Vec<Start> {
        let mut result = vec![];
        for (index, &day) in days.iter().enumerate() {
            if result.len() == rounds {
                break;
            }
            let two = compact && rounds - result.len() > days.len() - index;
            result.push(Start { day, hour: if two { 9 } else { 15 } });
            if two && result.len() < rounds {
                result.push(Start { day, hour: 17 });
            }
        }
        result
    }

    let reserve = knockout.min(days.len() - independent_days - play_in_min);
    let (head, tail) = days.split_at(days.len() - reserve);
    let (qualifying, head) = head.split_at(play_in_rounds.min(head.len() - independent_days));
    Ok((starts(qualifying, play_in_rounds, true),
        starts(head, lead, !matches!(format, Format::Swiss { .. })), starts(tail, knockout, true)))
}

struct Scheduled {
    teams: [TeamSource; 2],
    need_win: u8,
    start: Start,
}

fn empty_standing() -> Value {
    serde_json::json!({"win":0,"lose":0,"set_win":0,"set_lose":0,"kill":0,"death":0,"assist":0})
}

pub fn apply(
    ctx: &mut StableServerCtx<'_>, league_id: Id, format: Format,
) -> Result<String, Error> {
    let game = Game::open(ctx)?;
    let today = Day::native(game.date().ok_or(crate::lang::l("현재 게임 날짜를 읽을 수 없습니다.", "Cannot read the current game date."))?);
    let (competition, old) = league_snapshot(ctx, league_id, today)?;
    if old.iter().any(|(m, _)| !m.editable() || Day::read(&m.date).is_none_or(|day| day <= today)) {
        return Err(crate::lang::l("이 시즌의 플레이오프 일정이 시작되어 새 형식을 적용할 수 없습니다.", "This season's playoffs have started, so a new format cannot be applied.").into());
    }
    let (last_regular, teams) = regular_season(ctx, competition)?;
    if usize::from(format.entrants()) > teams {
        return Err(crate::tr!("이 리그는 {teams}팀이며 선택한 형식에는 {}팀이 필요합니다.", "This league has {teams} teams, but the selected format needs {}.", format.entrants()));
    }
    let mut earliest = last_regular;
    earliest.ordinal += 1;
    if earliest.ordinal > Day::month_days(earliest.year).iter().sum() {
        earliest = Day { year: earliest.year + 1, ordinal: 1 };
    }
    apply_schedule(ctx, &game, Schedule { competition, old, earliest, cup: None }, format)
}

pub(crate) struct Schedule {
    pub competition: Id,
    pub old: Vec<(Match, Value)>,
    pub earliest: Day,
    pub cup: Option<CupSchedule>,
}

pub(crate) struct CupSchedule {
    pub record: Value,
    pub final_day: Day,
    pub entrants: Vec<(Id, Seed)>,
    pub play_in: Option<crate::tournament::PlayIn>,
}

pub(crate) fn apply_schedule(
    ctx: &mut StableServerCtx<'_>, game: &Game, schedule: Schedule, format: Format,
) -> Result<String, Error> {
    format.validate()?;
    let Schedule { competition, old, earliest, cup } = schedule;
    let mut previous_dates = old.iter().filter_map(|(m, _)| Day::read(&m.date));
    let first_seen = previous_dates.next().ok_or(crate::lang::l("기존 대회 경기 날짜가 없습니다.", "The existing competition has no match dates."))?;
    let (previous_first, previous_final) = previous_dates.fold((first_seen, first_seen),
        |(first, last), day| (first.min(day), last.max(day)));
    let international = cup.is_some();
    let play_in = cup.as_ref().and_then(|cup| cup.play_in.as_ref());
    if let Some(stage) = play_in {
        stage.validate(format.entrants())?;
    }
    if cup.as_ref().is_some_and(|cup| cup.entrants.len() != crate::tournament::entrant_count(&format, play_in)) {
        return Err(crate::lang::l("국제대회 참가 팀 수가 대진에 맞지 않습니다.", "The number of international entrants does not fit the bracket.").into());
    }
    let store_key = key(competition, international);
    let prior_plan = ctx.save_get_string(&store_key)
        .and_then(|text| serde_json::from_str::<Plan>(&text).ok());
    let original_first = prior_plan.as_ref().and_then(|old| old.original_first).unwrap_or(previous_first);
    let original_final = prior_plan.as_ref().map_or(
        cup.as_ref().map_or(previous_final, |cup| cup.final_day.max(previous_final)),
        |old| old.original_final);
    if international { game.prepare_cup_draw()?; }
    let play_in_rounds = play_in.map_or(0, |stage| stage.bracket.rounds());
    let (play_in_starts, lead_starts, bracket_starts) =
        calendar(game, earliest.max(original_first), original_final, &format, play_in_rounds)?;
    let lead_counts = format.lead_match_counts();
    let lead_count: usize = lead_counts.iter().sum();
    let play_in_count = play_in.map_or(0, |stage| stage.bracket.matches.len());
    let num_matches = play_in_count + lead_count + format.bracket().matches.len();
    let first_new = game.next_match_id().ok_or(crate::lang::l("게임이 다음 경기 ID를 제공하지 않았습니다.", "The game did not provide the next match id."))?;
    let mut ids: Vec<_> = old.iter().take(num_matches).map(|(m, _)| m.id).collect();
    let extra = num_matches.saturating_sub(ids.len());
    for id in first_new..first_new + extra {
        if ctx.record_get_json(Kind::Match, id, "id").is_some() {
            return Err(crate::lang::l("새 플레이오프 경기 ID가 기존 경기와 겹칩니다.", "A new playoff match id overlaps an existing match.").into());
        }
        ids.push(id);
    }

    let (play_in_ids, rest) = ids.split_at(play_in_count);
    let (lead_ids, bracket_ids) = rest.split_at(lead_count);
    let mut start = 0;
    let lead_ids: Vec<Vec<_>> = lead_counts.iter().map(|&count| {
        let end = start + count;
        let round = lead_ids[start..end].to_vec();
        start = end;
        round
    }).collect();
    let confirmed_lead = lead_rounds(&format);
    let mut scheduled = vec![];
    if let (Some(cup), Some(stage)) = (&cup, play_in) {
        let first = usize::from(format.entrants()) - 1;
        for fixture in &stage.bracket.matches {
            scheduled.push(Scheduled {
                teams: bracket_slots(fixture.slots, play_in_ids, |seed|
                    TeamSource::Normal(cup.entrants[first + usize::from(seed) - 1].0)),
                need_win: fixture.best_of / 2 + 1,
                start: play_in_starts[usize::from(fixture.round) - 1],
            });
        }
    }
    let source = |seed: Seed| match (&cup, play_in) {
        (Some(cup), Some(stage)) => match stage.direct_index(seed) {
            Some(index) => TeamSource::Normal(cup.entrants[index].0),
            None => TeamSource::Winner(*play_in_ids.last().unwrap()),
        },
        (Some(cup), None) => TeamSource::Normal(cup.entrants[usize::from(seed) - 1].0),
        (None, _) => TeamSource::Rank(competition, seed),
    };
    for (i, date) in lead_starts.into_iter().enumerate() {
        for pick in 0..lead_counts[i] {
            let pair = confirmed_lead.get(i).and_then(|round| round.get(pick)).copied();
            scheduled.push(Scheduled {
                teams: pair.map_or([TeamSource::Pending; 2], |pair| pair.teams.map(source)),
                need_win: pair.map_or(1, |pair| pair.best_of / 2 + 1),
                start: date,
            });
        }
    }
    for fixture in &format.bracket().matches {
        let teams = bracket_slots(fixture.slots, bracket_ids, |seed| {
            if lead_count == 0 { source(seed) } else { TeamSource::Pending }
        });
        scheduled.push(Scheduled {
            teams,
            need_win: fixture.best_of / 2 + 1,
            start: bracket_starts[usize::from(fixture.round) - 1],
        });
    }
    let old_ids: Vec<_> = old.iter().map(|(m, _)| m.id).collect();
    let mut edits = vec![];
    for (i, (m, raw)) in old.iter().enumerate() {
        let revised = match scheduled.get(i) {
            Some(m) => match_edit(raw.clone(), m.teams, m.need_win, m.start),
            None => {
                let mut dormant = raw.clone();
                dormant["team1"] = TeamSource::Pending.json();
                dormant["team2"] = TeamSource::Pending.json();
                dormant
            }
        };
        edits.push((m.id, raw.clone(), revised));
    }
    let mut inserts: Vec<NewMatch> = vec![];
    let now = game.date().ok_or(crate::lang::l("현재 게임 날짜를 읽을 수 없습니다.", "Cannot read the current game date."))?;
    for new in scheduled.iter().skip(old.len()) {
        let native_date = (1..=370).filter_map(|d| game.date_after(now, d))
            .find(|&d| Day::native(d) == new.start.day)
            .ok_or(crate::lang::l("새 경기의 내부 날짜를 맞출 수 없습니다.", "Cannot set the internal date of a new match."))?;
        let mut record = game.template(old[0].0.id).ok_or(crate::lang::l("복제할 대기 상태 경기의 구조를 확인할 수 없습니다.", "Cannot verify the layout of the waiting match used as a template."))?;
        record.set_fixture(new.teams, new.need_win, native_date, u32::from(new.start.hour) * 3600);
        inserts.push(record);
    }
    let play_in_group = match (&format, play_in) {
        (Format::Groups { groups, .. }, Some(stage)) => groups.iter().position(|g| g.contains(&stage.main_seed)),
        _ => None,
    };
    let plan = Plan {
        competition, cup: international, format, lead: lead_ids, knockout: bracket_ids.to_vec(),
        play_in: play_in_ids.to_vec(), play_in_group,
        original_cup_seeds: prior_plan.and_then(|plan| plan.original_cup_seeds)
            .or_else(|| cup.as_ref().and_then(|cup| cup.record.get("team_seeds").cloned())),
        ready_lead_rounds: confirmed_lead.len(), bracket_ready: lead_count == 0,
        original_first: Some(original_first), original_final,
    };
    let (kind, field, before, after) = if let Some(cup) = &cup {
        let mut after = cup.record.clone();
        if let Format::Groups { groups, .. } = &plan.format {
            let standings: Vec<serde_json::Map<String, Value>> = groups.iter().map(|group| group.iter()
                .filter_map(|&seed| match source(seed) {
                    TeamSource::Normal(team) => Some((team.to_string(), empty_standing())),
                    _ => None,
                }).collect()).collect();
            after["groups"] = serde_json::json!(standings);
            after["group_matches"] = serde_json::json!(ids[play_in_count..play_in_count + lead_count]);
            after["tournament_matches"] = serde_json::json!(cup_order(&play_in_ids.iter().chain(bracket_ids).copied().collect::<Vec<_>>()));
        } else {
            after["group_matches"] = serde_json::json!([]);
            after["groups"] = serde_json::json!([]);
            after["tournament_matches"] = serde_json::json!(cup_order(&ids));
        }
        after["team_seeds"] = Value::Object(cup.entrants.iter().map(|&(team, rank)|
            (team.to_string(), serde_json::json!(rank))).collect());
        (Kind::TournamentCompetition, "", cup.record.clone(), after)
    } else {
        (Kind::LeagueCompetition, "playoffs", serde_json::json!(old_ids), serde_json::json!(engine_order(&ids)))
    };
    set_matches(ctx, &edits)?;
    if !set_json(ctx, kind, competition, field, &after) {
        rollback_matches(ctx, &edits)?;
        return Err(crate::lang::l("게임이 새 플레이오프 경기 목록을 거부했습니다.", "The game rejected the new playoff match list.").into());
    }
    if !save_plan(ctx, &plan) {
        if !set_json(ctx, kind, competition, field, &before) {
            return Err(crate::lang::l("경기 목록을 원복하지 못했습니다. 기존 세이브를 다시 불러오세요.", "Could not restore the match list. Reload your save.").into());
        }
        rollback_matches(ctx, &edits)?;
        return Err(crate::lang::l("게임이 플레이오프 진행 규칙의 저장을 거부했습니다.", "The game rejected saving the playoff progression rules.").into());
    }
    for (i, record) in inserts.into_iter().enumerate() {
        let id = game.insert(record);
        if id != first_new + i || get::<Id>(ctx, Kind::Match, id, "id").ok() != Some(id) {
            return Err(crate::lang::l("새 경기 등록을 확인하지 못했습니다. 이 세션을 저장하기 전에 기존 세이브를 다시 불러오세요.", "Could not confirm the new matches. Reload your save before saving this session.").into());
        }
    }
    if international { game.protect_cup(competition)?; }
    let name = if international { crate::lang::l("국제대회", "International") } else { crate::lang::l("플레이오프", "Playoffs") };
    Ok(crate::tr!("{name} {num_matches}경기 적용 완료. 일정 화면은 저장 후 다시 불러오면 갱신됩니다.", "{name}: {num_matches} matches applied. Save and reload to refresh the schedule screen."))
}

fn finished(
    record: &Match,
    pair: Pair,
    participants: &mut BTreeMap<Seed, Id>,
) -> Result<Option<ResultOfMatch>, Error> {
    let Some(end) = record.running_state.get("End") else {
        return Ok(None);
    };
    let field = |name| {
        end.get(name)
            .and_then(Value::as_u64)
            .ok_or_else(|| crate::tr!("종료 경기 {}의 {name} 값을 읽을 수 없습니다.", "Cannot read {name} of finished match {}.", record.id))
    };
    let bo = pair.best_of / 2 + 1;
    let scores = [field("team1_score")?, field("team2_score")?];
    if scores[0].max(scores[1]) != u64::from(bo)
        || scores[0] == scores[1]
        || usize::from(record.need_win) != usize::from(bo)
    {
        return Err(crate::tr!("경기 {}의 세트 점수가 설정과 일치하지 않습니다.", "The set score of match {} does not match its settings.", record.id));
    }
    let winner = field("winner")? as Id;
    let loser = field("loser")? as Id;
    let teams = if scores[0] > scores[1] { [winner, loser] } else { [loser, winner] };
    if winner == loser {
        return Err(crate::tr!("경기 {}의 두 참가 팀이 중복되었습니다.", "Match {} has the same team on both sides.", record.id));
    }
    for (seed, team) in pair.teams.into_iter().zip(teams) {
        if participants.insert(seed, team).is_some_and(|prior| prior != team) {
            return Err(crate::tr!("{seed}위 시드의 실제 팀이 경기 {}에서 달라졌습니다.", "The team for seed {seed} changed in match {}.", record.id));
        }
    }
    Ok(Some(ResultOfMatch { teams: pair.teams, games: scores.map(|n| n as u8) }))
}

fn stage_edit(
    ctx: &StableServerCtx<'_>, id: Id, teams: [TeamSource; 2], need_win: Option<u8>,
) -> Result<(Id, Value, Value), Error> {
    let (m, previous) = load_match(ctx, id)?;
    if !m.editable() {
        return Err(crate::tr!("경기 {id}가 시작되어 다음 라운드 대진을 반영할 수 없습니다.", "Match {id} has started, so the next round cannot be filled in."));
    }
    let mut next = previous.clone();
    next["team1"] = teams[0].json();
    next["team2"] = teams[1].json();
    if let Some(need_win) = need_win {
        next["need_win"] = need_win.into();
    }
    Ok((id, previous, next))
}

fn advance(ctx: &mut StableServerCtx<'_>, mut plan: Plan) -> Result<(), Error> {
    if let Some(group) = plan.play_in_group {
        let final_id = *plan.play_in.last().ok_or(crate::lang::l("저장한 플레이인 결승 경기 정보가 없습니다.", "The saved play-in final is missing."))?;
        let state: Value = get(ctx, Kind::Match, final_id, "running_state")?;
        let Some(end) = state.get("End") else { return Ok(()); };
        let winner = end.get("winner").and_then(Value::as_u64).ok_or(crate::lang::l("플레이인 우승 팀을 읽을 수 없습니다.", "Cannot read the play-in winner."))?;
        let old: Vec<serde_json::Map<String, Value>> = get(ctx, Kind::TournamentCompetition, plan.competition, "groups")?;
        let mut next = old.clone();
        next.get_mut(group).ok_or(crate::lang::l("플레이인 우승 팀의 조가 없습니다.", "The play-in winner's group is missing."))?
            .entry(winner.to_string()).or_insert_with(empty_standing);
        if !set_json(ctx, Kind::TournamentCompetition, plan.competition, "groups", &next) {
            return Err(crate::lang::l("조별 리그에 플레이인 우승 팀을 등록하지 못했습니다.", "Could not add the play-in winner to the group stage.").into());
        }
        plan.play_in_group = None;
        if !save_plan(ctx, &plan) {
            if !set_json(ctx, Kind::TournamentCompetition, plan.competition, "groups", &old) {
                return Err(crate::lang::l("플레이인 우승 팀을 원복하지 못했습니다. 기존 세이브를 다시 불러오세요.", "Could not undo the play-in winner. Reload your save.").into());
            }
            return Err(crate::lang::l("플레이인 결과를 저장하지 못했습니다.", "Could not save the play-in result.").into());
        }
    }
    let knockout_begun = plan.bracket_ready;
    if knockout_begun {
        return Ok(());
    }
    if plan.ready_lead_rounds == 0 || plan.ready_lead_rounds > plan.lead.len()
        || plan.knockout.len() != plan.format.bracket().matches.len()
    {
        return Err(crate::lang::l("세이브에 저장된 플레이오프 단계가 손상되었습니다.", "The playoff stage stored in the save is damaged.").into());
    }
    plan.format.validate()?;
    let chronological: Vec<_> = plan.play_in.iter().chain(plan.lead.iter().flatten()).chain(&plan.knockout).copied().collect();
    let (actual, expected) = if plan.cup {
        let mut actual: Vec<Id> = get(ctx, Kind::TournamentCompetition, plan.competition, "group_matches")?;
        let bracket: Vec<Id> = get(ctx, Kind::TournamentCompetition, plan.competition, "tournament_matches")?;
        actual.extend(bracket);
        let expected = if matches!(plan.format, Format::Groups { .. }) {
            let mut groups: Vec<_> = plan.lead.iter().flatten().copied().collect();
            groups.extend(cup_order(&plan.play_in.iter().chain(&plan.knockout).copied().collect::<Vec<_>>()));
            groups
        } else {
            cup_order(&chronological)
        };
        (actual, expected)
    } else {
        (match_ids(ctx, plan.competition, "playoffs")?, engine_order(&chronological))
    };
    if actual != expected {
        return Err(crate::lang::l("세이브의 플레이오프 경기 목록이 적용 당시와 달라졌습니다.", "The playoff matches in the save changed since the rules were applied.").into());
    }

    let newest = &plan.lead[plan.ready_lead_rounds - 1];
    for &id in newest {
        let state: Value = get(ctx, Kind::Match, id, "running_state")?;
        if state.get("End").is_none() {
            return Ok(());
        }
    }
    let known = lead_rounds(&plan.format);
    let mut results = vec![];
    let mut participants = BTreeMap::new();
    for i in 0..plan.ready_lead_rounds {
        let round = known.get(i).cloned().unwrap_or_else(|| format::swiss_round(&plan.format, &results));
        if round.len() != plan.lead[i].len() {
            return Err(crate::lang::l("스테이지 라운드의 경기 수가 저장된 일정과 다릅니다.", "The stage round has a different number of matches than the saved schedule.").into());
        }
        for (&id, pair) in plan.lead[i].iter().zip(round) {
            let record = load_match(ctx, id)?.0;
            let Some(result) = finished(&record, pair, &mut participants)? else {
                return Ok(());
            };
            results.push(result);
        }
    }

    let team = |seed| {
        participants.get(&seed).copied().map(TeamSource::Normal)
            .ok_or_else(|| crate::tr!("{seed}위 시드에 해당하는 팀을 찾지 못했습니다.", "Could not find the team for seed {seed}."))
    };
    let mut edits = vec![];
    if plan.ready_lead_rounds < plan.lead.len() {
        let pairs = format::swiss_round(&plan.format, &results);
        let ids = &plan.lead[plan.ready_lead_rounds];
        if ids.len() != pairs.len() {
            return Err(crate::lang::l("다음 스위스 라운드의 경기 수를 확인하지 못했습니다.", "Could not check the match count of the next Swiss round.").into());
        }
        for (&id, pair) in ids.iter().zip(pairs) {
            let teams = [team(pair.teams[0])?, team(pair.teams[1])?];
            edits.push(stage_edit(ctx, id, teams, Some(pair.best_of / 2 + 1))?);
        }
        plan.ready_lead_rounds += 1;
    } else {
        let qualified = match &plan.format {
            Format::Swiss { teams, advance_wins, .. } => format::swiss_qualifiers(*teams, *advance_wins, &results),
            Format::Groups { groups, advance_per_group, .. } => format::group_qualifiers(groups, *advance_per_group, &results),
            Format::Knockout { .. } => return Ok(()),
        };
        let qualifiers = qualified.into_iter().map(team).collect::<Result<Vec<_>, _>>()?;
        if qualifiers.len() != usize::from(plan.format.bracket().seeds) {
            return Err(crate::lang::l("녹아웃 진출 팀 수가 설정과 일치하지 않습니다.", "The number of knockout qualifiers does not match the settings.").into());
        }
        for (&id, fixture) in plan.knockout.iter().zip(&plan.format.bracket().matches) {
            if fixture.slots.iter().any(|slot| matches!(slot, Slot::Seed(_))) {
                let teams = bracket_slots(fixture.slots, &plan.knockout, |seed| qualifiers[usize::from(seed) - 1]);
                edits.push(stage_edit(ctx, id, teams, None)?);
            }
        }
        plan.bracket_ready = true;
    }

    set_matches(ctx, &edits)?;
    if !save_plan(ctx, &plan) {
        rollback_matches(ctx, &edits)?;
        return Err(crate::lang::l("다음 플레이오프 라운드를 저장하지 못했습니다.", "Could not save the next playoff round.").into());
    }
    Ok(())
}

pub fn refresh(ctx: &mut StableServerCtx<'_>) -> Result<(), Error> {
    let keys = ctx.save_keys();
    let mut errors = vec![];
    for key in keys.iter().filter(|key| key.starts_with(PLAN_PREFIX) || key.starts_with(CUP_PLAN_PREFIX)) {
        let Some(plan) = ctx.save_get_string(key).and_then(|s| serde_json::from_str::<Plan>(&s).ok()) else {
            errors.push(crate::lang::l("세이브의 플레이오프 규칙을 읽을 수 없습니다.", "Cannot read the playoff rules in the save.").to_string());
            continue;
        };
        if plan.cup && get::<bool>(ctx, Kind::TournamentCompetition, plan.competition, "finalized") == Ok(false) {
            if let Err(error) = Game::open(ctx).and_then(|game| game.protect_cup(plan.competition)) {
                errors.push(error);
                continue;
            }
        }
        if !plan.bracket_ready || plan.play_in_group.is_some() {
            if let Err(error) = advance(ctx, plan) {
                errors.push(error);
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

/// ★v0.2.5(12-03) 경기 id → 진행 순서(늦은 라운드일수록 큼): 앞 단계(조별·스위스) 라운드 i → i, 녹아웃 라운드 r → 앞 단계 수 + r.
/// 게임 순위 함수는 원래 대진의 고정 칸([2]·[3]·[5]·[6]·[7])을 읽어 커스텀 대진에선 3~6위가 틀리고 6·7경기 대진이면
/// 1~6위를 못 낸다(RE 2026-12-03) → 모드는 이 순서와 경기 결과로 순위를 낸다(native::place).
fn match_orders(plan: &Plan) -> BTreeMap<Id, usize> {
    let lead_rounds = plan.lead.len();
    let lead = plan.lead.iter().enumerate().flat_map(|(i, ids)| ids.iter().map(move |&id| (id, i)));
    let knockout = plan.knockout.iter().zip(&plan.format.bracket().matches)
        .map(|(&id, fixture)| (id, lead_rounds + usize::from(fixture.round)));
    lead.chain(knockout).collect()
}

/// ★v0.2.6(12-03) 순위 화면 대진표 — 모드가 바꾼 리그의 **현재 시즌**(리그 competitions 의 마지막)마다 하나.
pub(crate) fn bracket_views(ctx: &StableServerCtx<'_>) -> Vec<crate::bracket::View> {
    // 리그마다 현재 시즌(competitions 의 마지막)만 — 순위 화면은 현재 시즌을 보여 준다
    let mut current = BTreeSet::new();
    for id in ctx.record_ids(Kind::League) {
        let Ok(record) = get::<Value>(ctx, Kind::League, id, "") else { continue };
        if let Some(last) = record.get("competitions").and_then(Value::as_array).and_then(|c| c.last()).and_then(Value::as_u64) {
            current.insert(last as Id);
        }
    }
    let today = Game::open(ctx).ok().and_then(|game| game.date()).map(Day::native);
    let mut views = vec![];
    for key in ctx.save_keys().iter().filter(|key| key.starts_with(PLAN_PREFIX)) {
        let Some(plan) = ctx.save_get_string(key).and_then(|s| serde_json::from_str::<Plan>(&s).ok()) else { continue };
        if !current.contains(&plan.competition) {
            continue;
        }
        if plan.cup {
            continue;
        }
        if let Ok(view) = bracket_view(ctx, &plan, today) {
            views.push(view);
        }
    }
    views
}

/// 끝난 경기의 (team1 쪽 팀, team2 쪽 팀, team1 점수, team2 점수, 승자)
fn match_result(record: &Match) -> Option<(Id, Id, u8, u8, Id)> {
    let end = record.running_state.get("End")?;
    let number = |name: &str| end.get(name).and_then(Value::as_u64);
    let (winner, loser) = (number("winner")? as Id, number("loser")? as Id);
    let (a, b) = (number("team1_score").unwrap_or(0) as u8, number("team2_score").unwrap_or(0) as u8);
    let (first, second) = if a > b { (winner, loser) } else { (loser, winner) };
    Some((first, second, a, b, winner))
}

fn bracket_view(
    ctx: &StableServerCtx<'_>, plan: &Plan, today: Option<Day>,
) -> Result<crate::bracket::View, Error> {
    use crate::bracket::{Column, Game as Cell, Side, View};
    let chronological: Vec<Id> = plan.lead.iter().flatten().chain(&plan.knockout).copied().collect();
    let number: BTreeMap<Id, usize> = chronological.iter().enumerate().map(|(i, &id)| (id, i + 1)).collect();
    let mut records = BTreeMap::new();
    for &id in &chronological {
        records.insert(id, load_match(ctx, id)?.0);
    }
    // 정규시즌이 끝났으면(마지막 정규 경기일이 지남 · 또는 플레이오프 시작) 「정규 N위」 자리에 팀 이름을 보인다(모드 근사 순위).
    // 게임 기본 대진표도 경기 전부터 팀 이름을 보인다(메인 PC 12-03). 정규 경기 전부를 읽으니 끝난 시즌은 한 번만 확인해 기억한다.
    static REGULAR_DONE: std::sync::Mutex<BTreeSet<Id>> = std::sync::Mutex::new(BTreeSet::new());
    let started = today.is_some_and(|today| records.values().any(|m| Day::read(&m.date).is_some_and(|day| day <= today)));
    let done = started || REGULAR_DONE.lock().unwrap_or_else(|e| e.into_inner()).contains(&plan.competition) || today.is_some_and(|today| {
        regular_season(ctx, plan.competition).is_ok_and(|(last, _)| last < today)
    });
    if done {
        REGULAR_DONE.lock().unwrap_or_else(|e| e.into_inner()).insert(plan.competition);
    }
    let regular = if done { crate::tournament::regular_positions(ctx, plan.competition).unwrap_or_default() } else { vec![] };
    let logo = |team: Id| get::<String>(ctx, Kind::Team, team, "logo").ok();
    let won_by = |id: Id, winner: bool| -> Option<Id> {
        let (a, b, _, _, w) = match_result(records.get(&id)?)?;
        Some(if winner { w } else if a == w { b } else { a })
    };
    let lead_count = plan.lead.iter().map(Vec::len).sum::<usize>();
    let bracket = &plan.format.bracket().matches;
    let final_index = chronological.len() - 1;
    let mut games = vec![];
    for (index, &id) in chronological.iter().enumerate() {
        let record = &records[&id];
        let fixture = index.checked_sub(lead_count).and_then(|k| bracket.get(k));
        let source_caption = |slot: &Value, t: usize| -> (Option<Id>, String) {
            let caption_of = |n: usize, winner: bool| if winner {
                crate::tr!("{n}경기 승자", "Winner of match {n}")
            } else {
                crate::tr!("{n}경기 패자", "Loser of match {n}")
            };
            if let Some(team) = slot.get("Normal").and_then(Value::as_u64) {
                return (Some(team as Id), String::new());
            }
            for (key, winner) in [("WinnerOf", true), ("LoserOf", false)] {
                if let Some(from) = slot.get(key).and_then(Value::as_u64) {
                    let from = from as Id;
                    if let Some(&n) = number.get(&from) {
                        return (won_by(from, winner), caption_of(n, winner));
                    }
                }
            }
            if let Some(rank) = slot.get("CompetitionRank").and_then(Value::as_array).and_then(|a| a.get(1)).and_then(Value::as_u64) {
                let team = regular.get(rank as usize - 1).copied();
                return (team, crate::tr!("정규 {rank}위", "Regular #{rank}"));
            }
            // 아직 안 채워진 자리(조별·스위스 뒤 녹아웃): 대진 규칙의 자리로 설명한다
            match fixture.map(|f| f.slots[t]) {
                Some(Slot::Seed(seed)) => (None, crate::tr!("{seed}번 시드", "Seed {seed}")),
                Some(Slot::Winner(from)) => (None, caption_of(lead_count + from, true)),
                Some(Slot::Loser(from)) => (None, caption_of(lead_count + from, false)),
                None => (None, crate::lang::l("미정", "TBD").to_string()),
            }
        };
        let result = match_result(record);
        let mut sides: [Side; 2] = Default::default();
        for (t, slot) in [&record.team1, &record.team2].into_iter().enumerate() {
            let (mut team, caption) = source_caption(slot, t);
            let mut score = None;
            let mut won = false;
            if let Some((first, second, a, b, winner)) = result {
                let (side_team, side_score) = if t == 0 { (first, a) } else { (second, b) };
                team = Some(side_team);
                score = Some(side_score);
                won = side_team == winner;
            }
            sides[t] = Side { logo: team.and_then(logo), team, caption, score, won };
        }
        let feeds = match fixture {
            Some(f) => f.slots.map(|slot| match slot {
                Slot::Winner(from) | Slot::Loser(from) => Some(lead_count + from - 1),
                Slot::Seed(_) => None,
            }),
            None => [None, None],
        };
        let from_loser = match fixture {
            Some(f) => f.slots.map(|slot| matches!(slot, Slot::Loser(_))),
            None => [false, false],
        };
        let n = index + 1;
        let label = if index == final_index && fixture.is_some() {
            crate::lang::l("결승전", "Final").to_string()
        } else {
            crate::tr!("{n}경기", "Match {n}")
        };
        games.push(Cell { label, sides, feeds, from_loser });
    }
    let stage = match &plan.format {
        Format::Swiss { .. } => crate::lang::l("스위스", "Swiss"),
        Format::Groups { .. } => crate::lang::l("조별", "Groups"),
        Format::Knockout { .. } => "",
    };
    let mut columns = vec![];
    let mut start = 0;
    for (i, round) in plan.lead.iter().enumerate() {
        let r = i + 1;
        columns.push(Column { title: crate::tr!("{stage} {r}R", "{stage} R{r}"), games: (start..start + round.len()).collect() });
        start += round.len();
    }
    let rounds = plan.format.bracket().rounds();
    for r in 1..=rounds {
        let games: Vec<usize> = bracket.iter().enumerate()
            .filter(|(_, f)| usize::from(f.round) == r)
            .map(|(k, _)| lead_count + k)
            .collect();
        let title = if r == rounds {
            crate::lang::l("결승", "Final").to_string()
        } else if lead_count > 0 {
            crate::tr!("녹아웃 {r}R", "Knockout R{r}")
        } else {
            format!("Round {r}")
        };
        columns.push(Column { title, games });
    }
    Ok(View { competition: plan.competition, games, columns })
}

/// 바뀐 리그 플레이오프의 최종 순위(stable 레코드로 계산 · 단위 검증용). 경기가 하나라도 안 끝났으면 None.
#[cfg(test)]
fn placement(ctx: &StableServerCtx<'_>, plan: &Plan, regular: &[Id]) -> Result<Option<Vec<Id>>, Error> {
    let mut results = vec![];
    for (id, order) in match_orders(plan) {
        let state: Value = get(ctx, Kind::Match, id, "running_state")?;
        let Some(end) = state.get("End") else { return Ok(None) };
        let team = |name| end.get(name).and_then(Value::as_u64).map(|team| team as Id)
            .ok_or_else(|| crate::tr!("종료 경기 {id}의 {name} 값을 읽을 수 없습니다.", "Cannot read {name} of finished match {id}."));
        results.push((order, team("winner")?, team("loser")?));
    }
    Ok(Some(crate::native::place(&results, regular)))
}

/// 세이브에 규칙이 있는 리그 시즌마다 「모양」(playoffs 순서별 진행 순서·참가 팀 수·정규 순서)을 native 순위 훅에 넘긴다.
/// 결과는 넘기지 않는다 — 훅이 그 순간의 경기 결과로 계산한다(결승 틱에 게임이 보상을 계산해도 순위가 비지 않게).
/// 읽지 못한 시즌은 건너뛴다(그 시즌은 게임 원래 순위 함수가 답한다).
pub fn publish_rankings(ctx: &StableServerCtx<'_>) {
    let mut fresh = BTreeMap::new();
    for key in ctx.save_keys().iter().filter(|key| key.starts_with(PLAN_PREFIX)) {
        let Some(plan) = ctx.save_get_string(key).and_then(|s| serde_json::from_str::<Plan>(&s).ok()) else { continue };
        if plan.cup {
            continue;
        }
        let order_of = match_orders(&plan);
        let Ok(playoffs) = match_ids(ctx, plan.competition, "playoffs") else { continue };
        let Some(orders) = playoffs.iter().map(|id| order_of.get(id).copied()).collect::<Option<Vec<_>>>() else { continue };
        let Ok(regular) = crate::tournament::regular_positions(ctx, plan.competition) else { continue };
        fresh.insert(plan.competition, crate::native::Ranking {
            orders,
            entrants: usize::from(plan.format.entrants()),
            regular,
        });
    }
    crate::native::publish_rankings(fresh);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Preset;
    use mod_api_stable::{ServerCtxV1, ServerVtableV1};

    #[test]
    fn long_international_draws_put_the_final_in_the_native_result_slot() {
        let matches: Vec<_> = (1..=40).collect();
        let order = cup_order(&matches);
        assert_eq!(order[13], 40);
        assert_eq!(order.into_iter().collect::<BTreeSet<_>>(), matches.into_iter().collect());
        assert_eq!(cup_order(&[1, 2, 3]), [1, 2, 3]);
    }
    use serde_json::json;
    use std::{ffi::c_void, mem, ptr, slice, str};

    #[derive(Default)]
    struct Records {
        matches: BTreeMap<Id, Value>,
        saves: BTreeMap<String, String>,
        playoffs: Vec<Id>,
        reject: Option<Id>,
        tournament: Value,
    }

    impl Records {
        fn context(&mut self, action: impl FnOnce(&mut StableServerCtx<'_>)) {
            let mut table: ServerVtableV1 = unsafe { mem::zeroed() };
            table.size = mem::size_of_val(&table);
            table.record_get_json = Some(get_record);
            table.record_set_json = Some(set_record);
            table.save_get = Some(get_save);
            table.save_set = Some(set_save);
            table.save_key_count = Some(count_saves);
            table.save_key_at = Some(get_key);
            let mut raw = ServerCtxV1 {
                size: mem::size_of::<ServerCtxV1>(),
                vtable: &table,
                state: (self as *mut Self).cast(),
            };
            action(&mut unsafe { StableServerCtx::from_raw(&mut raw) }.unwrap());
        }
    }

    unsafe fn input<'a>(data: *const u8, len: usize) -> &'a str {
        str::from_utf8(slice::from_raw_parts(data, len)).unwrap()
    }

    unsafe fn output(text: &str, buf: *mut u8, cap: usize, length: *mut usize) -> bool {
        *length = text.len();
        if !buf.is_null() {
            assert!(cap >= text.len());
            ptr::copy_nonoverlapping(text.as_ptr(), buf, text.len());
        }
        true
    }

    unsafe extern "C" fn get_record(
        state: *const c_void, kind: u32, id: Id, path: *const u8, len: usize,
        buf: *mut u8, cap: usize, length: *mut usize,
    ) -> bool {
        let records = &*state.cast::<Records>();
        let field = input(path, len);
        let value = if kind == Kind::TournamentCompetition as u32 {
            records.tournament.get(field).cloned().unwrap_or(Value::Null)
        } else if kind == Kind::LeagueCompetition as u32 && field == "playoffs" {
            json!(records.playoffs)
        } else {
            let Some(record) = records.matches.get(&id) else { return false };
            if field.is_empty() { record.clone() } else { record[field].clone() }
        };
        output(&value.to_string(), buf, cap, length)
    }

    unsafe extern "C" fn set_record(
        state: *mut c_void, kind: u32, id: Id, field: *const u8, len: usize,
        value: *const u8, n: usize,
    ) -> bool {
        let records = &mut *state.cast::<Records>();
        if kind == Kind::TournamentCompetition as u32 && input(field, len) == "groups" {
            records.tournament["groups"] = serde_json::from_str(input(value, n)).unwrap();
            return true;
        }
        if kind != Kind::Match as u32 || len != 0 || records.reject == Some(id) {
            return false;
        }
        records.matches.insert(id, serde_json::from_str(input(value, n)).unwrap());
        true
    }

    unsafe extern "C" fn get_save(
        state: *const c_void, key: *const u8, len: usize, buf: *mut u8, cap: usize, length: *mut usize,
    ) -> bool {
        let records = &*state.cast::<Records>();
        records.saves.get(input(key, len)).is_some_and(|text| output(text, buf, cap, length))
    }

    unsafe extern "C" fn set_save(
        state: *mut c_void, key: *const u8, len: usize, value: *const u8, n: usize,
    ) -> bool {
        let records = &mut *state.cast::<Records>();
        records.saves.insert(input(key, len).to_string(), input(value, n).to_string());
        true
    }

    unsafe extern "C" fn count_saves(state: *const c_void) -> usize {
        (&*state.cast::<Records>()).saves.len()
    }

    unsafe extern "C" fn get_key(
        state: *const c_void, i: usize, buf: *mut u8, cap: usize, length: *mut usize,
    ) -> bool {
        let records = &*state.cast::<Records>();
        records.saves.keys().nth(i).is_some_and(|key| output(key, buf, cap, length))
    }

    fn simulated(format: Format) -> (Records, Plan) {
        let mut id = 1;
        let lead: Vec<Vec<_>> = format.lead_match_counts().iter().map(|count| {
            let range = (id..id + count).collect();
            id += count;
            range
        }).collect();
        let knockout = (id..id + format.bracket().matches.len()).collect::<Vec<_>>();
        let mut records = Records::default();
        let chronological: Vec<_> = lead.iter().flatten().chain(&knockout).copied().collect();
        records.playoffs = engine_order(&chronological);
        for id in chronological {
            records.matches.insert(id, json!({
                "id": id, "date": "2026-04-19T14:00:00",
                "team1": TeamSource::Pending.json(), "team2": TeamSource::Pending.json(),
                "running_state": "Wait", "need_win": 1, "replays": [],
                "is_practice": false, "is_room_practice": false, "unrelated": 25
            }));
        }
        for (&id, fixture) in knockout.iter().zip(&format.bracket().matches) {
            let slots = bracket_slots(fixture.slots, &knockout, |_| TeamSource::Pending);
            let row = records.matches.get_mut(&id).unwrap();
            row["team1"] = slots[0].json();
            row["team2"] = slots[1].json();
            row["need_win"] = json!(fixture.best_of / 2 + 1);
        }
        let plan = Plan {
            cup: false,
            competition: 0, ready_lead_rounds: lead_rounds(&format).len(),
            format, lead, knockout, bracket_ready: false, play_in: vec![], play_in_group: None, original_cup_seeds: None,
            original_first: Day::read("2026-04-13"),
            original_final: Day::read("2026-04-19").unwrap(),
        };
        records.context(|ctx| assert!(save_plan(ctx, &plan)));
        (records, plan)
    }

    fn finish_round(records: &mut Records, ids: &[Id], pairs: &[Pair]) -> Vec<ResultOfMatch> {
        ids.iter().zip(pairs).map(|(&id, &pair)| {
            let [a, b] = pair.teams;
            let wins = pair.best_of / 2 + 1;
            let m = records.matches.get_mut(&id).unwrap();
            m["need_win"] = json!(wins);
            // Alternate the winning side so score order differs from winner id order.
            let games = if id % 2 == 0 { [wins, 0] } else { [0, wins] };
            m["running_state"] = json!({"End": {
                "winner": 100 + if games[0] > 0 { a } else { b },
                "loser": 100 + if games[0] > 0 { b } else { a },
                "team1_score": games[0], "team2_score": games[1]
            }});
            ResultOfMatch { teams: pair.teams, games }
        }).collect()
    }

    #[test]
    fn swiss_advances_on_complete_rounds_and_resumes_from_saved_rules() {
        let (mut records, plan) = simulated(Preset::Swiss8.format());
        let mut results = vec![];
        for (i, ids) in plan.lead.iter().enumerate() {
            let pairs = format::swiss_round(&plan.format, &results);
            assert_eq!(ids.len(), pairs.len());
            if i > 0 {
                for (&id, pair) in ids.iter().zip(&pairs) {
                    assert_eq!(records.matches[&id]["team1"], json!({"Normal": 100 + pair.teams[0]}));
                    assert_eq!(records.matches[&id]["team2"], json!({"Normal": 100 + pair.teams[1]}));
                }
            }
            results.extend(finish_round(&mut records, ids, &pairs));
            records.context(|ctx| refresh(ctx).unwrap());
            records.context(|ctx| refresh(ctx).unwrap());
        }
        let saved: Plan = serde_json::from_str(&records.saves[&key(0, false)]).unwrap();
        assert!(saved.bracket_ready);
        let ranks = format::swiss_qualifiers(8, 2, &results);
        for (&id, m) in plan.knockout.iter().zip(&plan.format.bracket().matches) {
            let expected = bracket_slots(m.slots, &plan.knockout, |seed| {
                TeamSource::Normal(100 + usize::from(ranks[usize::from(seed) - 1]))
            });
            assert_eq!(records.matches[&id]["team1"], expected[0].json());
            assert_eq!(records.matches[&id]["team2"], expected[1].json());
            assert_eq!(records.matches[&id]["unrelated"], 25);
        }
    }

    #[test]
    fn groups_roll_back_failed_qualification_write_then_retry() {
        let (mut records, plan) = simulated(Preset::Group8.format());
        for (ids, pairs) in plan.lead.iter().zip(lead_rounds(&plan.format)) {
            finish_round(&mut records, ids, &pairs);
        }
        let before = records.matches.clone();
        records.reject = Some(plan.knockout[1]);
        records.context(|ctx| assert!(refresh(ctx).is_err()));
        assert_eq!(records.matches, before);
        assert!(!serde_json::from_str::<Plan>(&records.saves[&key(0, false)]).unwrap().bracket_ready);
        records.reject = None;
        records.context(|ctx| refresh(ctx).unwrap());
        assert!(serde_json::from_str::<Plan>(&records.saves[&key(0, false)]).unwrap().bracket_ready);
    }

    #[test]
    fn play_in_result_enters_the_assigned_group_once() {
        let (mut records, mut plan) = simulated(Preset::Group8.format());
        plan.cup = true;
        plan.play_in = vec![100];
        plan.play_in_group = Some(1);
        records.tournament = json!({
            "groups": [{"21": empty_standing()}, {"22": empty_standing()}],
            "group_matches": plan.lead.iter().flatten().copied().collect::<Vec<_>>(),
            "tournament_matches": cup_order(&plan.play_in.iter().chain(&plan.knockout).copied().collect::<Vec<_>>()),
        });
        records.matches.insert(100, json!({"running_state": "Wait"}));
        records.context(|ctx| advance(ctx, plan.clone()).unwrap());
        assert!(records.tournament["groups"][1].get("23").is_none());
        records.matches.get_mut(&100).unwrap()["running_state"] = json!({"End": {"winner": 23}});
        records.context(|ctx| advance(ctx, plan.clone()).unwrap());
        assert!(records.tournament["groups"][0].get("23").is_none());
        assert_eq!(records.tournament["groups"][1]["23"], empty_standing());
        let saved: Plan = serde_json::from_str(&records.saves[&key(0, true)]).unwrap();
        assert_eq!(saved.play_in_group, None);
        records.context(|ctx| advance(ctx, saved).unwrap());
        assert_eq!(records.tournament["groups"][1].as_object().unwrap().len(), 2);
    }

    #[test]
    fn bundled_custom_json_can_be_loaded_and_validated() {
        let format: Format = serde_json::from_str(include_str!("../playoffs.example.json")).unwrap();
        format.validate().unwrap();
        assert_eq!(format.bracket().matches[0].slots, [Slot::Seed(3), Slot::Seed(5)]);
    }

    /// 대진을 끝까지 진행한다 — 시드 번호가 작은(정규시즌 순위가 높은) 팀이 항상 이긴다.
    fn play_out(records: &mut Records, plan: &Plan) {
        let mut results: Vec<(Id, Id)> = vec![];
        for (&id, fixture) in plan.knockout.iter().zip(&plan.format.bracket().matches) {
            let [a, b] = fixture.slots.map(|slot| match slot {
                Slot::Seed(seed) => 100 + usize::from(seed),
                Slot::Winner(from) => results[from - 1].0,
                Slot::Loser(from) => results[from - 1].1,
            });
            let (winner, loser) = (a.min(b), a.max(b));
            results.push((winner, loser));
            records.matches.get_mut(&id).unwrap()["running_state"] = json!({"End": {"winner": winner, "loser": loser}});
        }
    }

    #[test]
    fn custom_bracket_placement_follows_elimination_round_then_regular_rank() {
        for (preset, teams) in [(Preset::Knockout6, 6), (Preset::LckCup, 6), (Preset::Lck2025, 6), (Preset::Msi, 8)] {
            let (mut records, plan) = simulated(preset.format());
            let regular: Vec<Id> = (101..=100 + teams).collect();
            records.context(|ctx| assert_eq!(placement(ctx, &plan, &regular).unwrap(), None));
            play_out(&mut records, &plan);
            let placed = {
                let mut out = None;
                records.context(|ctx| out = placement(ctx, &plan, &regular).unwrap());
                out.unwrap()
            };
            // 늘 상위 시드가 이기면 최종 순위 = 정규시즌 순위
            assert_eq!(placed, regular, "{}", preset.label());
        }
    }

    #[test]
    fn bracket_view_follows_rounds_feeds_and_results() {
        crate::lang::set_ko(true);
        let (mut records, plan) = simulated(Preset::Knockout6.format());
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
        let view = view.unwrap();
        assert_eq!(view.games.len(), 5);
        assert_eq!(view.columns.iter().map(|c| c.games.len()).collect::<Vec<_>>(), [2, 2, 1]);
        assert_eq!(view.columns.last().unwrap().title, "결승");
        assert_eq!(view.games[4].label, "결승전");
        // 경기 전: 결승 자리는 「N경기 승자」, 선 = 준결승 두 칸
        assert_eq!(view.games[4].feeds, [Some(2), Some(3)]);
        assert_eq!(view.games[4].sides[0].team, None);
        assert_eq!(view.games[4].sides[0].caption, "3경기 승자");
        play_out(&mut records, &plan);
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
        let final_game = &view.unwrap().games[4];
        let teams: Vec<_> = final_game.sides.iter().map(|s| (s.team, s.won)).collect();
        assert!(teams.contains(&(Some(101), true)) && teams.contains(&(Some(102), false)), "{teams:?}");
    }

    #[test]
    fn swiss_bracket_view_has_stage_columns_before_the_knockout() {
        crate::lang::set_ko(true);
        let (mut records, plan) = simulated(Preset::Swiss8.format());
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
        let view = view.unwrap();
        let titles: Vec<_> = view.columns.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles[0], "스위스 1R");
        assert_eq!(*titles.last().unwrap(), "결승");
        assert_eq!(view.games.len(), plan.lead.iter().map(Vec::len).sum::<usize>() + plan.knockout.len());
        // 녹아웃 첫 경기 자리는 아직 「N번 시드」
        let first_knockout = plan.lead.iter().map(Vec::len).sum::<usize>();
        assert!(view.games[first_knockout].sides[0].caption.ends_with("번 시드"), "{:?}", view.games[first_knockout].sides[0]);
        let l = crate::bracket::layout(&view);
        assert!(l.boxes.iter().all(|&(x, y)| x >= 0 && y >= 0 && y + l.box_h <= crate::bracket::DATA_H));
    }

    /// 연결선이 다른 경기 칸(라벨 포함)을 가로지르지 않고, 승자·패자가 같은 다음 열로 갈라지는 패자 선은 빠지는가
    #[test]
    fn bracket_lines_avoid_boxes_and_drop_overlapping_loser_lines() {
        crate::lang::set_ko(true);
        for preset in [Preset::Knockout6, Preset::LckCup, Preset::Lck2025, Preset::Msi, Preset::Swiss8, Preset::Group8] {
            let (mut records, plan) = simulated(preset.format());
            for played in [false, true] {
                if played {
                    play_out(&mut records, &plan);
                }
                let mut view = None;
                records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
                let view = view.unwrap();
                let l = crate::bracket::layout(&view);
                let segs = crate::bracket::segments(&view, &l);
                for s in &segs {
                    assert!(s.w == 1 || s.h == 1, "{s:?}");
                    for (g, &(bx, by)) in l.boxes.iter().enumerate() {
                        let (top, bottom) = (by - 22, by + l.box_h);
                        let cross_x = s.x < bx + l.box_w && s.x + s.w - 1 > bx;
                        let cross_y = s.y < bottom && s.y + s.h - 1 > top;
                        assert!(!(cross_x && cross_y), "{} 선 {s:?} 이 {}경기 칸을 가로지름", preset.label(), g + 1);
                    }
                }
                // 선끼리 「+」 로 엇갈리지 않는다(가로 토막이 세로 토막의 끝이 아닌 가운데를 지남 — 1호기 12-03 LCK컵 5경기 앞)
                for h in segs.iter().filter(|s| s.h == 1 && s.w > 1) {
                    for v in segs.iter().filter(|s| s.w == 1 && s.h > 1) {
                        let inside_x = v.x > h.x && v.x < h.x + h.w - 1;
                        let inside_y = h.y > v.y && h.y < v.y + v.h - 1;
                        assert!(!(inside_x && inside_y), "{} 선 교차: 가로 {h:?} × 세로 {v:?}", preset.label());
                    }
                }
                // 끝난 판이면 초록 선이 있다
                assert_eq!(played, segs.iter().any(|s| s.won), "{}", preset.label());
                let enters = |g: usize, side: usize| {
                    let (tx, ty) = l.boxes[g];
                    let y = ty + l.box_h / 4 + side as i32 * (l.box_h / 2);
                    segs.iter().any(|s| s.h == 1 && s.y == y && s.x + s.w - 1 == tx)
                };
                if matches!(preset, Preset::LckCup) && !played {
                    // 3·4경기 패자전은 선 없이 글자만, 5경기 패자 → 7경기는 선(승자는 결승으로 다른 열)
                    let losers = view.games.iter().position(|g| g.sides[0].caption == "3경기 패자").unwrap();
                    assert!(!enters(losers, 0) && !enters(losers, 1));
                    let drop = view.games.iter().position(|g| g.sides[0].caption == "5경기 패자").unwrap();
                    assert!(enters(drop, 0) && enters(drop, 1));
                }
            }
        }
    }

    /// 눈으로 볼 미리보기: `CPO_SVG_DIR=<폴더> cargo test bracket_svg -- --ignored` → 프리셋별 SVG
    #[test]
    #[ignore]
    fn bracket_svg() {
        crate::lang::set_ko(true);
        let dir = std::env::var("CPO_SVG_DIR").expect("CPO_SVG_DIR");
        for preset in [Preset::LckCup, Preset::Lck2025, Preset::Msi, Preset::Swiss8, Preset::Group8, Preset::Knockout6] {
            for played in [false, true] {
                let (mut records, plan) = simulated(preset.format());
                if played {
                    play_out(&mut records, &plan);
                }
                let mut view = None;
                records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
                let view = view.unwrap();
                let l = crate::bracket::layout(&view);
                let mut svg = format!("<svg xmlns='http://www.w3.org/2000/svg' width='1600' height='880' style='background:#161721'>\n");
                for s in crate::bracket::segments(&view, &l) {
                    let c = if s.won { "#3ed2b6" } else { "#8890a0" };
                    svg += &format!("<rect x='{}' y='{}' width='{}' height='{}' fill='{c}'/>\n", s.x, s.y + 10, s.w, s.h);
                }
                for (g, &(x, y)) in l.boxes.iter().enumerate() {
                    svg += &format!("<rect x='{x}' y='{}' width='{}' height='{}' rx='8' fill='#1d1f2c'/>\n", y + 10, l.box_w, l.box_h);
                    svg += &format!("<text x='{x}' y='{}' fill='#e8e8e8' font-size='14'>{}</text>\n", y + 4, view.games[g].label);
                    for t in 0..2 {
                        let side = &view.games[g].sides[t];
                        let text = if side.team.is_some() { format!("팀{} {}", side.team.unwrap() % 100, side.score.map_or("-".into(), |n| n.to_string())) } else { side.caption.clone() };
                        let fill = if side.won { "#3ed2b6" } else { "#c8c8c8" };
                        svg += &format!("<text x='{}' y='{}' fill='{fill}' font-size='14'>{text}</text>\n", x + 10, y + 10 + l.box_h / 4 + t as i32 * l.box_h / 2 + 5);
                    }
                }
                svg += "</svg>\n";
                let name = format!("{}_{}.svg", preset.label().replace(['/', ' '], "_"), if played { "played" } else { "fresh" });
                std::fs::write(std::path::Path::new(&dir).join(name), svg).unwrap();
            }
        }
    }

    #[test]
    fn upset_champion_and_runner_up_come_from_the_final() {
        let (mut records, plan) = simulated(Preset::Knockout6.format());
        play_out(&mut records, &plan);
        let final_id = *plan.knockout.last().unwrap();
        // 결승을 뒤집는다: 2번 시드 우승
        records.matches.get_mut(&final_id).unwrap()["running_state"] = json!({"End": {"winner": 102, "loser": 101}});
        let regular: Vec<Id> = (101..=106).collect();
        let mut placed = None;
        records.context(|ctx| placed = placement(ctx, &plan, &regular).unwrap());
        assert_eq!(placed.unwrap()[..2], [102, 101]);
    }

    #[test]
    fn large_tournaments_keep_the_final_at_the_games_result_slot() {
        let matches: Vec<_> = (20..47).collect();
        let ordered = engine_order(&matches);
        assert_eq!(ordered[final_index(ordered.len())], 46);
        assert_eq!(ordered.iter().copied().collect::<BTreeSet<_>>(), matches.iter().copied().collect());
        assert_eq!(engine_order(&matches[..7]), matches[..7]);
    }
}
