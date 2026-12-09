use crate::format::{self, Format, Pair, ResultOfMatch, Seed, Slot};
use crate::native::{Game, NewMatch, TeamSource};
use mod_api_stable::{RecordKindV1 as Kind, StableServerCtx};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Id = usize;
type Error = String;
/// ★v0.2.16(12-09 · 일정 한 단계 지연 진단) 마지막 적용이 서버에 쓴 경기 (id, date, team1, team2 JSON).
/// 클라이언트가 `cpo_debug.txt` 있을 때 클라 쪽 경기 사본과 대조해 로그로 남긴다(bracket::schedule_probe).
/// 같은 프로세스 브리지 — 서버 쓰기·클라 읽기 모두 짧게 잡는다.
pub(crate) static LAST_APPLIED: std::sync::Mutex<Vec<(Id, String, Value, Value)>> = std::sync::Mutex::new(Vec::new());
/// ★v0.2.16(12-09 · 네이티브 갱신) 같은 적용이 서버에 남긴 경기 레코드 원본(0xa0). 클라이언트가 결과를 받는 프레임에
/// native::refresh_client_matches 로 클라 경기 사본의 기존 항목을 덮는다(그 뒤 비운다). 명령 하나(리그 일괄 포함)마다 lib.rs 가 비우고 여기서 쌓는다.
/// ★v0.2.17 세 번째 값 = 「치워 둔(parked) 남는 경기」 — 클라 사본에 없어도 된다(그 달을 다시 받아도 서버가 안 보낸다).
pub(crate) static SERVER_RAW: std::sync::Mutex<Vec<(Id, [u8; 0xa0], bool)>> = std::sync::Mutex::new(Vec::new());

/// ★v0.2.17(12-09) 새 규칙이 경기 수를 줄이면 남는 옛 경기(어느 대회 목록에도 없음 · 팀 TBD)를 이 날짜로 옮겨 둔다.
/// 일정 응답(서버 0x360aef0)은 요청한 연·월과 날짜가 같은 경기만 보내므로, 이 달을 열지 않는 한 달력에 「TBD vs TBD」 빈 줄로 안 보인다.
/// 안전 근거: 대회 목록에서 빠진 경기는 날짜가 지나도 게임이 진행하지 않는다 — 2호기 0.8.0 3차(5/4→6/15 약 70일)에서
/// 날짜가 지난 남는 경기 47개가 그대로 TBD·미진행이었고 크래시 0(`_0.8.0_인게임_2호기.md` 재확인 절). 과거로 옮기면 「오늘」에 다시 걸릴 일도 없다.
/// 게임이 이 날짜를 거부하거나 바꿔 저장하면 원래 날짜를 그대로 둔다(옛 동작 · `park_or_keep`).
pub(crate) const PARK_DATE: &str = "2000-01-01T00:00:00";

/// 명령 하나를 시작할 때(lib.rs) — 이전 적용의 기록을 지운다
pub(crate) fn clear_applied() {
    LAST_APPLIED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SERVER_RAW.lock().unwrap_or_else(|e| e.into_inner()).clear();
}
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
    /// ★v0.2.15 2팀 진출 플레이인의 진출팀 중 아직 조 순위표에 안 넣은 것(넣으면 뺀다)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    play_in_entries: Vec<PlayInEntry>,
    /// ★v0.2.11 국제대회 플레이인 대진 규칙(순위 화면 대진표의 열·연결선) — 그 전에 적용한 세이브엔 없다(국제대회 규칙에서 찾음)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    play_in_stage: Option<crate::tournament::PlayIn>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original_cup_seeds: Option<Value>,
    ready_lead_rounds: usize,
    bracket_ready: bool,
    #[serde(default)]
    original_first: Option<Day>,
    original_final: Day,
}

/// 플레이인 진출팀 하나를 조별 본선 조에 넣을 일: `from` 경기의 승자(winner) 또는 패자
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PlayInEntry {
    group: usize,
    from: Id,
    winner: bool,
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

/// ★0.8.0 LeagueCompetition 의 새 serde 필드(시드 더블 엘리미네이션 대진 여부 · exe 문자열 `...all_proseeded_double_elimination`)
const SEEDED_FIELD: &str = "seeded_double_elimination";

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

/// ★v0.2.17 남는 경기를 PARK_DATE 로 옮길 수 있는지 첫 경기 하나로 확인한다. 게임이 거부하거나 다른 날짜로 저장하면
/// 그 경기를 원래대로 돌리고 남는 경기 전부 원래 날짜를 유지한다(v0.2.16 동작). 돌려준 집합 = 실제로 치운 경기.
/// (확인용으로 먼저 쓴 한 경기는 뒤의 set_matches 가 같은 값을 다시 쓰고, 실패 원복도 edits 의 prior 로 된다.)
fn park_or_keep(ctx: &mut StableServerCtx<'_>, edits: &mut [(Id, Value, Value)], parked: std::collections::BTreeSet<Id>) -> std::collections::BTreeSet<Id> {
    let Some(probe) = edits.iter().position(|(id, ..)| parked.contains(id)) else { return parked };
    let (id, prior, after) = &edits[probe];
    let stored = set_json(ctx, Kind::Match, *id, "", after)
        && get::<String>(ctx, Kind::Match, *id, "date").ok().is_some_and(|date| date.get(..10) == PARK_DATE.get(..10));
    if stored {
        return parked;
    }
    let _ = set_json(ctx, Kind::Match, *id, "", prior);
    for (id, prior, after) in edits.iter_mut() {
        if parked.contains(id) {
            after["date"] = prior["date"].clone();
        }
    }
    std::collections::BTreeSet::new()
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

/// 본선의 플레이인 진출 자리 출처 — 1팀 진출 = 결승 승자 · ★v0.2.15 2팀 진출 = 치르지 않는 결승의 각 자리 출처
/// (싱글 = 준결승 승자 · 더블 = 승자조 결승 승자와 패자조 결승 승자). `play_in_ids` = 치르는 플레이인 경기 id.
fn exit_source(
    stage: &crate::tournament::PlayIn, seed: Seed, play_in_ids: &[Id], team: impl Fn(Seed) -> TeamSource,
) -> TeamSource {
    let exit = stage.exits().into_iter().find(|&(main, _)| main == seed)
        .map_or(Slot::Winner(play_in_ids.len()), |(_, slot)| slot);
    bracket_slots([exit, exit], play_in_ids, team)[0]
}

/// 조별 본선에서 플레이인 진출팀이 들어갈 조. 진출팀은 그 출처 경기가 끝난 뒤 advance 가 조 순위표에 넣는다.
/// 1팀 진출은 v0.2.14 까지의 `play_in_group` 그대로(옛 판으로 되돌려도 같은 계획이 돈다) · ★v0.2.15 2팀 진출은 `play_in_entries`.
fn play_in_groups(
    format: &Format, stage: &crate::tournament::PlayIn, play_in_ids: &[Id],
) -> (Option<usize>, Vec<PlayInEntry>) {
    let Format::Groups { groups, .. } = format else { return (None, vec![]) };
    let group_of = |seed: Seed| groups.iter().position(|g| g.contains(&seed));
    if stage.second_seed.is_none() {
        return (group_of(stage.main_seed), vec![]);
    }
    let entries = stage.exits().into_iter().filter_map(|(seed, slot)| {
        let (from, winner) = match slot {
            Slot::Winner(k) => (*play_in_ids.get(k - 1)?, true),
            Slot::Loser(k) => (*play_in_ids.get(k - 1)?, false),
            Slot::Seed(_) => return None, // PlayIn::validate 가 막는다
        };
        Some(PlayInEntry { group: group_of(seed)?, from, winner })
    }).collect();
    (None, entries)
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
    let play_in_rounds = play_in.map_or(0, |stage| stage.rounds());
    let (play_in_starts, lead_starts, bracket_starts) =
        calendar(game, earliest.max(original_first), original_final, &format, play_in_rounds)?;
    let lead_counts = format.lead_match_counts();
    let lead_count: usize = lead_counts.iter().sum();
    let play_in_count = play_in.map_or(0, |stage| stage.played().len());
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
    // 플레이인 참가팀은 참가팀 목록에서 본선 직행팀 뒤 칸부터(본선 자리 중 플레이인 진출 자리 수만큼 빠진다)
    let play_in_first = play_in.map_or(0, |stage| usize::from(format.entrants()) - stage.advance());
    let play_in_team = |seed: Seed| TeamSource::Normal(cup.as_ref().unwrap().entrants[play_in_first + usize::from(seed) - 1].0);
    if let (Some(_), Some(stage)) = (&cup, play_in) {
        for fixture in stage.played() {
            scheduled.push(Scheduled {
                teams: bracket_slots(fixture.slots, play_in_ids, &play_in_team),
                need_win: fixture.best_of / 2 + 1,
                start: play_in_starts[usize::from(fixture.round) - 1],
            });
        }
    }
    let source = |seed: Seed| match (&cup, play_in) {
        (Some(cup), Some(stage)) => match stage.direct_index(seed) {
            Some(index) => TeamSource::Normal(cup.entrants[index].0),
            None => exit_source(stage, seed, play_in_ids, &play_in_team),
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
                // ★v0.2.17 남는 경기는 달력에서 치운다(PARK_DATE) — 그 전엔 날짜를 그대로 둬 「TBD vs TBD」 빈 줄로 남았다(2호기 3차)
                dormant["date"] = PARK_DATE.into();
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
    let (play_in_group, play_in_entries) = play_in.map_or((None, vec![]), |stage| play_in_groups(&format, stage, play_in_ids));
    let plan = Plan {
        competition, cup: international, format, lead: lead_ids, knockout: bracket_ids.to_vec(),
        play_in: play_in_ids.to_vec(), play_in_group, play_in_entries, play_in_stage: play_in.cloned(),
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
    // ★0.8.0 시드 더블 엘리미네이션 시즌(LeagueCompetition.seeded_double_elimination = true · 0.8.0 새 시즌)은 게임이 순위 화면
    // (seeded_playoffs 틀)·최종 순위(5·6위 = [0]/[1] 패자)·뉴스에서 다른 칸 규칙을 쓴다(RE 2026-12-09) — 모드 대진은 구 규칙 기준이라
    // 그 시즌에 모드 대진을 넣을 땐 플래그를 false(진행 중이던 구 시즌과 같은 취급)로 내린다. 0.7.4·0.8.0b 엔 필드가 없다(읽기 실패 = 손대지 않음).
    let seeded = !international && get::<bool>(ctx, Kind::LeagueCompetition, competition, SEEDED_FIELD).unwrap_or(false);
    let parked: std::collections::BTreeSet<Id> = old.iter().skip(scheduled.len()).map(|(m, _)| m.id).collect();
    let parked = park_or_keep(ctx, &mut edits, parked);
    set_matches(ctx, &edits)?;
    if !set_json(ctx, kind, competition, field, &after) {
        rollback_matches(ctx, &edits)?;
        return Err(crate::lang::l("게임이 새 플레이오프 경기 목록을 거부했습니다.", "The game rejected the new playoff match list.").into());
    }
    if seeded && !set_json(ctx, Kind::LeagueCompetition, competition, SEEDED_FIELD, &false) {
        if !set_json(ctx, kind, competition, field, &before) {
            return Err(crate::lang::l("경기 목록을 원복하지 못했습니다. 기존 세이브를 다시 불러오세요.", "Could not restore the match list. Reload your save.").into());
        }
        rollback_matches(ctx, &edits)?;
        return Err(crate::lang::l("게임이 시드 플레이오프 표시의 해제를 거부했습니다.", "The game rejected turning off the seeded playoff format.").into());
    }
    if !save_plan(ctx, &plan) {
        if seeded && !set_json(ctx, Kind::LeagueCompetition, competition, SEEDED_FIELD, &true) {
            return Err(crate::lang::l("시드 플레이오프 표시를 원복하지 못했습니다. 기존 세이브를 다시 불러오세요.", "Could not restore the seeded playoff format. Reload your save.").into());
        }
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
    {
        let mut written: Vec<(Id, String, Value, Value)> = edits.iter()
            .map(|(id, _, after)| (*id, after["date"].as_str().unwrap_or("").to_owned(), after["team1"].clone(), after["team2"].clone()))
            .collect();
        for (i, new) in scheduled.iter().skip(old.len()).enumerate() {
            written.push((first_new + i, new.start.stamp(), new.teams[0].json(), new.teams[1].json()));
        }
        let raw: Vec<(Id, [u8; 0xa0], bool)> = written.iter()
            .filter_map(|(id, ..)| game.raw_match(*id).map(|bytes| (*id, bytes, parked.contains(id))))
            .collect();
        SERVER_RAW.lock().unwrap_or_else(|e| e.into_inner()).extend(raw);
        LAST_APPLIED.lock().unwrap_or_else(|e| e.into_inner()).extend(written);
    }
    let name = if international { crate::lang::l("국제대회", "International") } else { crate::lang::l("플레이오프", "Playoffs") };
    // ★v0.2.16(12-09) 일정(달력) 안내는 클라이언트가 붙인다(ui::schedule_note) — 결과를 받는 프레임에 클라 경기 사본을 네이티브로 덮고,
    // 다 덮었으면 「바로 갱신」, 못 덮었으면 「저장 → 껐다 켜기」(RE 2026-12-09_0.8.0-일정-한단계지연 §네이티브).
    Ok(crate::tr!("{name} {num_matches}경기 적용 완료.", "{name}: {num_matches} matches applied."))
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
    if !plan.play_in_entries.is_empty() {
        // ★v0.2.15 2팀 진출: 진출팀마다 출처 경기가 끝난 것부터 넣는다(더블은 승자조 결승이 패자조 결승보다 먼저 끝난다)
        let mut ready = vec![];
        for (i, entry) in plan.play_in_entries.iter().enumerate() {
            let state: Value = get(ctx, Kind::Match, entry.from, "running_state")?;
            let Some(end) = state.get("End") else { continue };
            let field = if entry.winner { "winner" } else { "loser" };
            let team = end.get(field).and_then(Value::as_u64).ok_or(crate::lang::l("플레이인 진출 팀을 읽을 수 없습니다.", "Cannot read a play-in qualifier."))?;
            ready.push((i, entry.group, team));
        }
        if !ready.is_empty() {
            let old: Vec<serde_json::Map<String, Value>> = get(ctx, Kind::TournamentCompetition, plan.competition, "groups")?;
            let mut next = old.clone();
            for &(_, group, team) in &ready {
                next.get_mut(group).ok_or(crate::lang::l("플레이인 진출 팀의 조가 없습니다.", "The play-in qualifier's group is missing."))?
                    .entry(team.to_string()).or_insert_with(empty_standing);
            }
            if !set_json(ctx, Kind::TournamentCompetition, plan.competition, "groups", &next) {
                return Err(crate::lang::l("조별 리그에 플레이인 진출 팀을 등록하지 못했습니다.", "Could not add a play-in qualifier to the group stage.").into());
            }
            let previous = plan.play_in_entries.clone();
            let done: BTreeSet<usize> = ready.iter().map(|&(i, _, _)| i).collect();
            plan.play_in_entries = previous.iter().enumerate().filter(|(i, _)| !done.contains(i)).map(|(_, &e)| e).collect();
            if !save_plan(ctx, &plan) {
                if !set_json(ctx, Kind::TournamentCompetition, plan.competition, "groups", &old) {
                    return Err(crate::lang::l("플레이인 진출 팀을 원복하지 못했습니다. 기존 세이브를 다시 불러오세요.", "Could not undo the play-in qualifier. Reload your save.").into());
                }
                return Err(crate::lang::l("플레이인 결과를 저장하지 못했습니다.", "Could not save the play-in result.").into());
            }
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
        if !plan.bracket_ready || plan.play_in_group.is_some() || !plan.play_in_entries.is_empty() {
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
/// ★v0.2.11(12-07) + 모드가 바꾼 국제대회의 **현재 회차**(Tournament competitions 의 마지막)마다 하나(순위 화면 tag 3 녹아웃 화면).
/// 게임 녹아웃 화면은 tournament_matches 를 칸 순서대로 고정 칸(7 또는 14)에 넣어, 플레이인이 앞 칸을 차지하면 본선이 밀린다(디시 제보 12-07).
pub(crate) fn bracket_views(ctx: &StableServerCtx<'_>) -> Vec<crate::bracket::View> {
    // 리그·국제대회마다 현재 시즌(competitions 의 마지막)만 — 순위 화면은 현재 시즌을 보여 준다
    let mut current = BTreeSet::new();
    let mut current_cups = BTreeSet::new();
    for (kind, set) in [(Kind::League, &mut current), (Kind::Tournament, &mut current_cups)] {
        for id in ctx.record_ids(kind) {
            if let Ok(competitions) = get::<Vec<Id>>(ctx, kind, id, "competitions") {
                if let Some(&last) = competitions.last() {
                    set.insert(last);
                }
            }
        }
    }
    let today = Game::open(ctx).ok().and_then(|game| game.date()).map(Day::native);
    let mut views = vec![];
    for key in ctx.save_keys().iter().filter(|key| key.starts_with(PLAN_PREFIX) || key.starts_with(CUP_PLAN_PREFIX)) {
        let Some(plan) = ctx.save_get_string(key).and_then(|s| serde_json::from_str::<Plan>(&s).ok()) else { continue };
        if !(if plan.cup { &current_cups } else { &current }).contains(&plan.competition) {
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

/// 대진표 한 단계 — 경기 id(시간순)와 그 단계의 대진 규칙(있으면 열·연결선·빈 자리 설명을 규칙에서 낸다).
struct Stage {
    kind: StageKind,
    ids: Vec<Id>,
    /// 앞 단계(조별·스위스) 라운드마다 경기 수 — Lead 만
    rounds: Vec<usize>,
    bracket: Option<format::Bracket>,
    /// ★v0.2.15 끝이 두 갈래(2팀 진출 플레이인 — 결승 없음)
    open_end: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StageKind {
    PlayIn,
    Lead,
    Main,
}

/// 국제대회 플레이인 대진 규칙: 적용 때 계획에 적어 둔 것(v0.2.11~) → 없으면(그 전에 적용한 세이브) 이 대회에 적용된 국제대회 규칙.
/// 경기 수가 안 맞으면 None(규칙을 적용 뒤에 바꿈 — 한 열로만 보인다).
/// ★v0.2.15 2팀 진출이면 치르지 않은 결승을 뺀 대진(두 번째 값 = 2팀 진출 — 마지막 열을 「결승」이라 부르지 않는다).
fn play_in_bracket(ctx: &StableServerCtx<'_>, plan: &Plan) -> Option<(format::Bracket, bool)> {
    plan.play_in_stage.clone()
        .or_else(|| crate::tournament::applied_play_in(ctx, plan.competition))
        .map(|stage| (stage.played_bracket(), stage.second_seed.is_some()))
        .filter(|(bracket, _)| bracket.matches.len() == plan.play_in.len())
}

/// ★v0.2.11 대진 경기마다 열 — 게임 더블 엘리미네이션 화면(tournament_double_elim 5열)처럼 승자조 라운드와 그 패자들이 치르는
/// 패자조 경기를 같은 열에 둔다: 열 = max(승자를 받는 앞 경기 열 + 1, 패자를 받는 앞 경기 열). 싱글 엘리미네이션은 라운드와 같다.
/// (MSI 8팀 더블: 라운드 8열 → 5열 = 게임과 같은 자리 — 칸을 게임 크기 260×86 으로 그릴 수 있다)
fn packed_columns(bracket: &format::Bracket) -> Vec<usize> {
    let mut column = vec![0usize; bracket.matches.len()];
    for (k, fixture) in bracket.matches.iter().enumerate() {
        column[k] = fixture.slots.iter().map(|slot| match *slot {
            Slot::Winner(from) => column.get(from - 1).map_or(0, |c| c + 1),
            Slot::Loser(from) => column.get(from - 1).copied().unwrap_or(0),
            Slot::Seed(_) => 0,
        }).max().unwrap_or(0);
    }
    column
}

fn bracket_view(
    ctx: &StableServerCtx<'_>, plan: &Plan, today: Option<Day>,
) -> Result<crate::bracket::View, Error> {
    use crate::bracket::{Column, Game as Cell, Side, View};
    // 리그: 앞 단계(조별·스위스) → 녹아웃. ★v0.2.11 국제대회(순위 화면 tag 3 = 게임 녹아웃 화면): 플레이인 → 본선 녹아웃.
    // 국제대회 조별·스위스는 게임의 다른 화면(tag 2 조별/스위스 표)이 보여 주므로 넣지 않는다.
    let mut stages = vec![];
    if plan.cup {
        if !plan.play_in.is_empty() {
            let found = play_in_bracket(ctx, plan);
            let open_end = found.as_ref().is_some_and(|&(_, two)| two);
            stages.push(Stage { kind: StageKind::PlayIn, ids: plan.play_in.clone(), rounds: vec![], bracket: found.map(|(b, _)| b), open_end });
        }
    } else if !plan.lead.is_empty() {
        stages.push(Stage {
            kind: StageKind::Lead,
            ids: plan.lead.iter().flatten().copied().collect(),
            rounds: plan.lead.iter().map(Vec::len).collect(),
            bracket: None,
            open_end: false,
        });
    }
    stages.push(Stage { kind: StageKind::Main, ids: plan.knockout.clone(), rounds: vec![], bracket: Some(plan.format.bracket().clone()), open_end: false });
    let chronological: Vec<Id> = stages.iter().flat_map(|s| s.ids.iter().copied()).collect();
    let number: BTreeMap<Id, usize> = chronological.iter().enumerate().map(|(i, &id)| (id, i + 1)).collect();
    let mut records = BTreeMap::new();
    for &id in &chronological {
        records.insert(id, load_match(ctx, id)?.0);
    }
    // 정규시즌이 끝났으면(마지막 정규 경기일이 지남 · 또는 플레이오프 시작) 「정규 N위」 자리에 팀 이름을 보인다(모드 근사 순위).
    // 게임 기본 대진표도 경기 전부터 팀 이름을 보인다(메인 PC 12-03). 정규 경기 전부를 읽으니 끝난 시즌은 한 번만 확인해 기억한다.
    // 국제대회는 참가 팀이 적용 때 정해져(Normal) 정규 순위가 필요 없다.
    static REGULAR_DONE: std::sync::Mutex<BTreeSet<Id>> = std::sync::Mutex::new(BTreeSet::new());
    let regular = if plan.cup { vec![] } else {
        let started = today.is_some_and(|today| records.values().any(|m| Day::read(&m.date).is_some_and(|day| day <= today)));
        let done = started || REGULAR_DONE.lock().unwrap_or_else(|e| e.into_inner()).contains(&plan.competition) || today.is_some_and(|today| {
            regular_season(ctx, plan.competition).is_ok_and(|(last, _)| last < today)
        });
        if done {
            REGULAR_DONE.lock().unwrap_or_else(|e| e.into_inner()).insert(plan.competition);
        }
        if done { crate::tournament::regular_positions(ctx, plan.competition).unwrap_or_default() } else { vec![] }
    };
    let logo = |team: Id| get::<String>(ctx, Kind::Team, team, "logo").ok();
    let won_by = |id: Id, winner: bool| -> Option<Id> {
        let (a, b, _, _, w) = match_result(records.get(&id)?)?;
        Some(if winner { w } else if a == w { b } else { a })
    };
    let caption_of = |n: usize, winner: bool| if winner {
        crate::tr!("{n}경기 승자", "Winner of match {n}")
    } else {
        crate::tr!("{n}경기 패자", "Loser of match {n}")
    };
    let mut games = vec![];
    let mut columns = vec![];
    let main_section = u8::from(stages.iter().any(|s| s.kind == StageKind::PlayIn));
    let lead_before = stages.iter().any(|s| s.kind == StageKind::Lead) || !plan.lead.is_empty();
    let mut offset = 0;
    for stage in &stages {
        let fixtures = stage.bracket.as_ref().map(|b| &b.matches[..]);
        for (k, &id) in stage.ids.iter().enumerate() {
            let index = offset + k;
            let record = &records[&id];
            let fixture = fixtures.and_then(|f| f.get(k));
            let source_caption = |slot: &Value, t: usize| -> (Option<Id>, String) {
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
                    Some(Slot::Winner(from)) => (None, caption_of(offset + from, true)),
                    Some(Slot::Loser(from)) => (None, caption_of(offset + from, false)),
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
            // 연결선은 같은 단계 안에서만(플레이인 우승 → 본선 자리는 단이 달라 선 대신 「N경기 승자」 글자로)
            let feeds = match fixture {
                Some(f) => f.slots.map(|slot| match slot {
                    Slot::Winner(from) | Slot::Loser(from) => Some(offset + from - 1),
                    Slot::Seed(_) => None,
                }),
                None => [None, None],
            };
            let from_loser = match fixture {
                Some(f) => f.slots.map(|slot| matches!(slot, Slot::Loser(_))),
                None => [false, false],
            };
            let n = index + 1;
            let label = if stage.kind == StageKind::Main && k + 1 == stage.ids.len() && fixture.is_some() {
                crate::lang::l("결승전", "Final").to_string()
            } else {
                crate::tr!("{n}경기", "Match {n}")
            };
            games.push(Cell { label, sides, feeds, from_loser });
        }
        // 열
        match (stage.kind, &stage.bracket) {
            (StageKind::Lead, _) => {
                let name = match &plan.format {
                    Format::Swiss { .. } => crate::lang::l("스위스", "Swiss"),
                    Format::Groups { .. } => crate::lang::l("조별", "Groups"),
                    Format::Knockout { .. } => "",
                };
                let mut start = offset;
                for (i, &count) in stage.rounds.iter().enumerate() {
                    let r = i + 1;
                    columns.push(Column { title: crate::tr!("{name} {r}R", "{name} R{r}"), games: (start..start + count).collect(), section: 0 });
                    start += count;
                }
            }
            (kind, Some(bracket)) => {
                let packed = packed_columns(bracket);
                let rounds = packed.iter().max().map_or(0, |&c| c + 1);
                for r in 1..=rounds {
                    let games: Vec<usize> = packed.iter().enumerate()
                        .filter(|(_, &c)| c + 1 == r)
                        .map(|(k, _)| offset + k)
                        .collect();
                    let title = match kind {
                        StageKind::PlayIn if r == rounds && !stage.open_end => crate::lang::l("플레이인 결승", "Play-in Final").to_string(),
                        StageKind::PlayIn => crate::tr!("플레이인 {r}R", "Play-in R{r}"),
                        _ if r == rounds => crate::lang::l("결승", "Final").to_string(),
                        _ if main_section == 1 => crate::tr!("본선 {r}R", "Main R{r}"),
                        _ if lead_before => crate::tr!("녹아웃 {r}R", "Knockout R{r}"),
                        _ => format!("Round {r}"),
                    };
                    let section = if kind == StageKind::PlayIn { 0 } else { main_section };
                    columns.push(Column { title, games, section });
                }
            }
            (kind, None) => {
                // 규칙을 못 찾은 플레이인: 한 열(선 없음)
                let title = if kind == StageKind::PlayIn { crate::lang::l("플레이인", "Play-in") } else { crate::lang::l("녹아웃", "Knockout") };
                columns.push(Column { title: title.to_string(), games: (offset..offset + stage.ids.len()).collect(), section: 0 });
            }
        }
        offset += stage.ids.len();
    }
    let no_groups = plan.cup && !matches!(plan.format, Format::Groups { .. });
    // ★v0.2.14 조 수 = 대회 레코드 `groups` 에 쓰는 조 수(apply 가 조마다 한 칸씩 씀 — 위 `after["groups"]`)
    let groups = match &plan.format { Format::Groups { groups, .. } => groups.len(), _ => 0 };
    Ok(View { competition: plan.competition, cup: plan.cup, no_groups, groups, games, columns })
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
            table.save_remove = Some(remove_save);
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

    unsafe extern "C" fn remove_save(state: *mut c_void, key: *const u8, len: usize) -> bool {
        let records = &mut *state.cast::<Records>();
        records.saves.remove(input(key, len)).is_some()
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
            format, lead, knockout, bracket_ready: false, play_in: vec![], play_in_group: None, play_in_entries: vec![],
            play_in_stage: None, original_cup_seeds: None,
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

    /// ★v0.2.17 남는 경기 치우기: 게임이 받으면 PARK_DATE, 거부하면 원래 날짜(v0.2.16 동작)로 — 남는 게 아닌 경기는 안 건드린다
    #[test]
    fn park_or_keep_moves_dormant_matches_only_when_the_game_takes_the_date() {
        let raw = |date: &str| json!({"id": 0, "date": date, "team1": {"Normal": 1}, "team2": {"Normal": 2}});
        let make = || -> Vec<(Id, Value, Value)> {
            let mut parked = raw("2026-05-14T10:00:00");
            parked["team1"] = TeamSource::Pending.json();
            parked["team2"] = TeamSource::Pending.json();
            parked["date"] = PARK_DATE.into();
            vec![
                (1, raw("2026-05-10T10:00:00"), raw("2026-05-11T10:00:00")),
                (2, raw("2026-05-14T10:00:00"), parked.clone()),
                (3, raw("2026-05-15T10:00:00"), { let mut p = parked; p["date"] = PARK_DATE.into(); p }),
            ]
        };
        let dormant: BTreeSet<Id> = [2, 3].into();
        let mut records = Records { matches: BTreeMap::new(), saves: BTreeMap::new(), playoffs: vec![], reject: None, tournament: json!({}) };
        for (id, prior, _) in make() { records.matches.insert(id, prior); }
        // 받음 → 치운 집합 그대로 · 날짜 PARK_DATE
        let mut edits = make();
        records.context(|ctx| assert_eq!(park_or_keep(ctx, &mut edits, dormant.clone()), dormant));
        assert_eq!(edits[1].2["date"], PARK_DATE);
        assert_eq!(edits[0].2["date"], "2026-05-11T10:00:00");
        // 거부 → 빈 집합 · 남는 경기 날짜는 원래대로(팀 TBD 는 유지) · 확인용 경기는 원래 값
        records.matches.insert(2, raw("2026-05-14T10:00:00"));
        records.reject = Some(2);
        let mut edits = make();
        records.context(|ctx| assert!(park_or_keep(ctx, &mut edits, dormant.clone()).is_empty()));
        assert_eq!(edits[1].2["date"], "2026-05-14T10:00:00");
        assert_eq!(edits[2].2["date"], "2026-05-15T10:00:00");
        assert_eq!(edits[1].2["team1"], TeamSource::Pending.json());
        assert_eq!(records.matches[&2]["date"], "2026-05-14T10:00:00");
        // 남는 경기 없음 → 그대로
        records.reject = None;
        let mut edits = make();
        records.context(|ctx| assert!(park_or_keep(ctx, &mut edits, BTreeSet::new()).is_empty()));
        assert_eq!(edits[1].2["date"], PARK_DATE);
        assert!(Day::read(PARK_DATE).is_some());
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
                    // 3·4경기 패자전은 선 없이 글자만. ★v0.2.11 5경기 패자 → 7경기는 게임 더블 화면처럼 같은 열(패자조 띠)이라 선 없이 글자만
                    let losers = view.games.iter().position(|g| g.sides[0].caption == "3경기 패자").unwrap();
                    assert!(!enters(losers, 0) && !enters(losers, 1));
                    let drop = view.games.iter().position(|g| g.sides[0].caption == "5경기 패자").unwrap();
                    assert!(!enters(drop, 0));
                    assert_eq!(view.columns.len(), 4);
                }
            }
        }
    }

    /// 눈으로 볼 미리보기: `CPO_SVG_DIR=<폴더> cargo test bracket_svg -- --ignored` → 프리셋별 SVG
    /// (★v0.2.11 + 국제대회 MSI 8팀 더블 + 플레이인 4팀 단판·더블 · 머리글도 그린다)
    #[test]
    #[ignore]
    fn bracket_svg() {
        crate::lang::set_ko(true);
        let dir = std::env::var("CPO_SVG_DIR").expect("CPO_SVG_DIR");
        let write = |name: String, view: &crate::bracket::View| {
            use crate::bracket::{HEADER_H, DATA_H};
            let l = crate::bracket::layout(view);
            let mut svg = format!("<svg xmlns='http://www.w3.org/2000/svg' width='1600' height='{}' style='background:#161721'>\n", HEADER_H + DATA_H + 10);
            for (c, column) in view.columns.iter().enumerate() {
                svg += &format!("<rect x='{}' y='{}' width='{}' height='{HEADER_H}' rx='10' fill='#0f1016' stroke='#4a4c56'/>\n", l.column_x[c], l.column_y[c], l.box_w);
                svg += &format!("<text x='{}' y='{}' fill='#e8e8e8' font-size='16' text-anchor='middle'>{}</text>\n", l.column_x[c] + l.box_w / 2, l.column_y[c] + 34, column.title);
            }
            for s in crate::bracket::segments(view, &l) {
                let c = if s.won { "#3ed2b6" } else { "#8890a0" };
                svg += &format!("<rect x='{}' y='{}' width='{}' height='{}' fill='{c}'/>\n", s.x, s.y + HEADER_H, s.w, s.h);
            }
            for (c, y) in l.divider_y.iter().enumerate() {
                if let Some(y) = y {
                    svg += &format!("<rect x='{}' y='{}' width='{}' height='2' fill='#4a4c56'/>\n", l.column_x[c], y - 1 + HEADER_H, l.box_w);
                }
            }
            let st = crate::bracket::style(&l);
            for (g, &(x, y)) in l.boxes.iter().enumerate() {
                let y = y + HEADER_H;
                svg += &format!("<rect x='{x}' y='{y}' width='{}' height='{}' rx='12' fill='#1d1f2c'/>\n", l.box_w, l.box_h);
                svg += &format!("<text x='{x}' y='{}' fill='#e8e8e8' font-size='{}'>{}</text>\n", y - 6, st.label - 2, view.games[g].label);
                for t in 0..2 {
                    let side = &view.games[g].sides[t];
                    let row_top = if t == 0 { y } else { y + l.box_h - st.row };
                    let mid = row_top + st.row / 2;
                    if st.slot > 0 {
                        svg += &format!("<rect x='{}' y='{}' width='{2}' height='{2}' rx='{3}' fill='#161721'/>\n", x + st.pad, mid - st.slot / 2, st.slot, st.round);
                        if side.team.is_some() {
                            // 로고 자리(실제 게임은 팀 로고 그림)
                            svg += &format!("<rect x='{}' y='{}' width='{2}' height='{2}' rx='3' fill='#5b6b8c'/>\n", x + st.pad + (st.slot - st.logo) / 2, mid - st.logo / 2, st.logo);
                        }
                    }
                    let name_x = if st.slot > 0 { st.pad + st.slot + 6 } else { st.pad };
                    let text = side.team.map_or(side.caption.clone(), |team| format!("팀{}", team % 1000));
                    let fill = if side.team.is_none() { "#a1a1a1" } else { "#e8e8e8" };
                    svg += &format!("<text x='{}' y='{}' fill='{fill}' font-size='{}'>{text}</text>\n", x + name_x, mid + st.text / 3, st.text - 2);
                    let score = side.score.map_or("-".into(), |n| n.to_string());
                    let sfill = if side.won { "#3ed2b6" } else { "#e8e8e8" };
                    svg += &format!("<text x='{}' y='{}' fill='{sfill}' font-size='{}' text-anchor='middle'>{score}</text>\n", x + l.box_w - st.pad - st.score_w / 2, mid + st.text / 3, st.text - 2);
                }
                svg += &format!("<rect x='{}' y='{}' width='{}' height='1' fill='#161721'/>\n", x + 10, y + l.box_h / 2, l.box_w - 20);
            }
            svg += "</svg>\n";
            std::fs::write(std::path::Path::new(&dir).join(name), svg).unwrap();
        };
        let tag = |played: bool| if played { "played" } else { "fresh" };
        for preset in [Preset::LckCup, Preset::Lck2025, Preset::Msi, Preset::Swiss8, Preset::Group8, Preset::Knockout6] {
            for played in [false, true] {
                let (mut records, plan) = simulated(preset.format());
                if played {
                    play_out(&mut records, &plan);
                }
                let mut view = None;
                records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
                write(format!("{}_{}.svg", preset.label().replace(['/', ' '], "_"), tag(played)), &view.unwrap());
            }
        }
        for double in [false, true] {
            for played in [false, true] {
                let stage = msi_play_in(double);
                let (mut records, plan) = simulated_cup(Preset::Msi.format(), stage.clone(), false);
                if played {
                    play_out_cup(&mut records, &plan, &stage);
                }
                let mut view = None;
                records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
                let kind = if double { "더블" } else { "단판" };
                write(format!("국제대회_MSI_플레이인4팀{kind}_{}.svg", tag(played)), &view.unwrap());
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

    /// ★v0.2.11 국제대회(플레이인 + 본선) 모의 세이브 — apply_schedule 과 같은 자리 규칙:
    /// 플레이인 시드 = 참가 팀(200+), 본선 main_seed 자리 = 플레이인 결승 승자, 나머지 본선 시드 = 참가 팀(100+).
    /// rule_only = 계획에 플레이인 대진을 안 적은 v0.2.10 이하 세이브(국제대회 규칙에서 찾음).
    fn simulated_cup(format: Format, stage: crate::tournament::PlayIn, rule_only: bool) -> (Records, Plan) {
        let play_in: Vec<Id> = (1..=stage.played().len()).collect();
        let first = play_in.len() + 1;
        let knockout: Vec<Id> = (first..first + format.bracket().matches.len()).collect();
        let mut records = Records::default();
        let wait = |id: Id, teams: [TeamSource; 2], best_of: u8| json!({
            "id": id, "date": "2026-05-10T14:00:00",
            "team1": teams[0].json(), "team2": teams[1].json(),
            "running_state": "Wait", "need_win": best_of / 2 + 1, "replays": [],
            "is_practice": false, "is_room_practice": false
        });
        for (&id, fixture) in play_in.iter().zip(stage.played()) {
            let teams = bracket_slots(fixture.slots, &play_in, |seed| TeamSource::Normal(200 + usize::from(seed)));
            records.matches.insert(id, wait(id, teams, fixture.best_of));
        }
        for (&id, fixture) in knockout.iter().zip(&format.bracket().matches) {
            let teams = bracket_slots(fixture.slots, &knockout, |seed| match stage.direct_index(seed) {
                Some(_) => TeamSource::Normal(100 + usize::from(seed)),
                None => exit_source(&stage, seed, &play_in, |s| TeamSource::Normal(200 + usize::from(s))),
            });
            records.matches.insert(id, wait(id, teams, fixture.best_of));
        }
        records.tournament = json!({
            "group_matches": [], "groups": [],
            "tournament_matches": cup_order(&play_in.iter().chain(&knockout).copied().collect::<Vec<_>>()),
        });
        let plan = Plan {
            cup: true, competition: 77, ready_lead_rounds: 0,
            format: format.clone(), lead: vec![], knockout, bracket_ready: true, play_in, play_in_group: None, play_in_entries: vec![],
            play_in_stage: (!rule_only).then(|| stage.clone()), original_cup_seeds: None,
            original_first: Day::read("2026-05-01"), original_final: Day::read("2026-05-20").unwrap(),
        };
        records.context(|ctx| assert!(save_plan(ctx, &plan)));
        if rule_only {
            let rule = crate::tournament::Rule {
                format, entrants: vec![], play_in: Some(stage), applied: Some(77), skip: None, free: true,
            };
            records.saves.insert("cup_rules.v1.5".into(), serde_json::to_string(&rule).unwrap());
        }
        (records, plan)
    }

    /// 플레이인 → 본선을 끝까지(작은 팀 번호가 늘 이김)
    fn play_out_cup(records: &mut Records, plan: &Plan, stage: &crate::tournament::PlayIn) {
        let mut play = |ids: &[Id], fixtures: &[format::Fixture], seed_team: &dyn Fn(Seed) -> Id, results: &mut Vec<(Id, Id)>| {
            for (&id, fixture) in ids.iter().zip(fixtures) {
                let [a, b] = fixture.slots.map(|slot| match slot {
                    Slot::Seed(seed) => seed_team(seed),
                    Slot::Winner(from) => results[from - 1].0,
                    Slot::Loser(from) => results[from - 1].1,
                });
                let (winner, loser) = (a.min(b), a.max(b));
                results.push((winner, loser));
                records.matches.get_mut(&id).unwrap()["running_state"] =
                    json!({"End": {"winner": winner, "loser": loser, "team1_score": 3, "team2_score": 1}});
            }
        };
        let mut early = vec![];
        play(&plan.play_in, stage.played(), &|seed| 200 + usize::from(seed), &mut early);
        // 플레이인 진출 자리의 팀(1팀 = 결승 승자 · 2팀 = 결승 두 자리의 출처)
        let qualifier = |seed: Seed| match stage.exits().into_iter().find(|&(main, _)| main == seed).map(|(_, slot)| slot) {
            Some(Slot::Winner(k)) => early[k - 1].0,
            Some(Slot::Loser(k)) => early[k - 1].1,
            _ => unreachable!(),
        };
        play(&plan.knockout, &plan.format.bracket().matches,
            &|seed| if stage.direct_index(seed).is_some() { 100 + usize::from(seed) } else { qualifier(seed) }, &mut vec![]);
    }

    fn msi_play_in(double: bool) -> crate::tournament::PlayIn {
        crate::tournament::PlayIn { bracket: format::seeded_bracket(4, 5, double), main_seed: 8, second_seed: None }
    }

    /// 디시 제보(12-07): MSI 8팀 더블 + 플레이인 — 순위 화면 녹아웃 대진표가 플레이인 → 본선 순서로, 본선은 아래 단에 따로 그려지는가
    #[test]
    fn cup_view_puts_the_play_in_above_the_main_bracket() {
        crate::lang::set_ko(true);
        for rule_only in [false, true] {
            let stage = msi_play_in(true);
            let (mut records, plan) = simulated_cup(Preset::Msi.format(), stage.clone(), rule_only);
            let p = plan.play_in.len();
            let mut view = None;
            records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
            let view = view.unwrap();
            assert!(view.cup);
            assert_eq!(view.competition, 77);
            assert_eq!(view.games.len(), p + 14);
            // 열: 플레이인 라운드(위 단) → 본선 라운드(아래 단). 경기는 플레이인 먼저.
            let play_in_cols: Vec<_> = view.columns.iter().filter(|c| c.section == 0).collect();
            let main_cols: Vec<_> = view.columns.iter().filter(|c| c.section == 1).collect();
            let packed = |b: &format::Bracket| packed_columns(b).into_iter().max().unwrap() + 1;
            assert_eq!(play_in_cols.len(), packed(&stage.bracket), "rule_only={rule_only}");
            assert_eq!(main_cols.len(), 5); // 게임 double_elim 과 같은 5열
            assert!(play_in_cols.iter().all(|c| c.games.iter().all(|&g| g < p)));
            assert!(main_cols.iter().all(|c| c.games.iter().all(|&g| g >= p)));
            assert_eq!(play_in_cols.last().unwrap().title, "플레이인 결승");
            assert_eq!(main_cols[0].title, "본선 1R");
            assert_eq!(main_cols.last().unwrap().title, "결승");
            assert_eq!(view.games.last().unwrap().label, "결승전");
            // 본선 8번 시드 자리 = 플레이인 결승 승자(선 없이 글자) · 본선 연결선은 본선 안에서만
            let slot = view.games[p..].iter().flat_map(|g| &g.sides).find(|s| s.team.is_none() && s.caption == format!("{p}경기 승자"));
            assert!(slot.is_some(), "{:?}", view.games[p..].iter().map(|g| g.sides.clone()).collect::<Vec<_>>());
            for game in &view.games[p..] {
                assert!(game.feeds.iter().flatten().all(|&f| f >= p));
            }
            // 배치: 두 단이 겹치지 않고 칸끼리도 안 겹친다
            let l = crate::bracket::layout(&view);
            let play_in_bottom = (0..p).map(|g| l.boxes[g].1 + l.box_h).max().unwrap();
            let main_top = (p..view.games.len()).map(|g| l.boxes[g].1 - 22).min().unwrap();
            let main_header = view.columns.iter().zip(&l.column_y).filter(|(c, _)| c.section == 1).map(|(_, &y)| y).min().unwrap();
            // column_y = 아래 단 머리글의 대진표 기준 y = 그 단 data 범위 위쪽(data 기준). 머리글은 data 기준 [y-HEADER_H, y).
            assert!(play_in_bottom <= main_header - crate::bracket::HEADER_H && main_top >= main_header,
                "플레이인 아래 {play_in_bottom} · 본선 머리글 {main_header} · 본선 위 {main_top}");
            for a in 0..view.games.len() {
                let (ax, ay) = l.boxes[a];
                assert!(ax >= 0 && ax + l.box_w <= crate::bracket::AREA_W && ay >= 22 && ay + l.box_h <= crate::bracket::DATA_H, "{a} {:?}", l.boxes[a]);
                for b in a + 1..view.games.len() {
                    let (bx, by) = l.boxes[b];
                    let overlap = ax < bx + l.box_w && bx < ax + l.box_w && ay - 22 < by + l.box_h && by - 22 < ay + l.box_h;
                    assert!(!overlap, "{}경기·{}경기 칸 겹침", a + 1, b + 1);
                }
            }
            // 플레이인 1R 과 본선 1R 은 같은 x(열 간격은 넓은 단 기준)
            assert_eq!(l.column_x[0], l.column_x[play_in_cols.len()]);
            // 다 치르면 플레이인 우승 팀이 본선 자리에 이름으로
            play_out_cup(&mut records, &plan, &stage);
            let mut view = None;
            records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
            let view = view.unwrap();
            assert!(view.games.iter().all(|g| g.sides.iter().all(|s| s.team.is_some() && s.score.is_some())));
            assert!(view.games[p..].iter().flat_map(|g| &g.sides).any(|s| s.team == Some(201)));
        }
    }

    /// ★v0.2.11 MSI 8팀 더블 = 게임 tournament_double_elim 과 같은 자리(260×86 · 5열 · 승자조 28/172/315/458 · 패자조 602/745 · 가운데 줄 573)
    #[test]
    fn msi_double_matches_the_games_double_elim_layout() {
        crate::lang::set_ko(true);
        let (mut records, plan) = simulated(Preset::Msi.format());
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
        let view = view.unwrap();
        let l = crate::bracket::layout(&view);
        assert_eq!((l.box_w, l.box_h), (260, 86));
        assert_eq!(l.column_x, vec![30, 350, 670, 990, 1310]);
        let column0: Vec<i32> = view.columns[0].games.iter().map(|&g| l.boxes[g].1).collect::<BTreeSet<_>>().into_iter().collect();
        for (got, want) in column0.iter().zip([28, 172, 315, 458, 602, 745]) {
            assert!((got - want).abs() <= 1, "{column0:?}"); // 정수 나눗셈 1px
        }
        assert_eq!(column0.len(), 6);
        // 가운데 가로줄: 승자조 칸 아래(458+86) ~ 패자조 글자 위(602-22) 사이(게임은 글자가 없어 573)
        assert!(l.divider_y[0].is_some_and(|y| y > 544 && y < 580), "{:?}", l.divider_y);
        let st = crate::bracket::style(&l);
        assert_eq!((st.row, st.slot, st.logo, st.text), (43, 32, 26, 16));
    }

    /// 플레이인 없는 국제대회는 한 단(리그와 같은 모양) · 플레이인 규칙을 못 찾으면 플레이인은 한 열
    #[test]
    fn cup_view_without_play_in_rules_still_draws_the_main_bracket() {
        crate::lang::set_ko(true);
        let stage = msi_play_in(false);
        let (mut records, mut plan) = simulated_cup(Preset::Msi.format(), stage, false);
        plan.play_in_stage = None; // 계획에도 규칙에도 없음
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
        let view = view.unwrap();
        assert_eq!(view.columns[0].title, "플레이인");
        assert_eq!(view.columns[0].games, (0..plan.play_in.len()).collect::<Vec<_>>());
        assert!(view.columns[1..].iter().all(|c| c.section == 1));
        let mut no_play_in = plan.clone();
        no_play_in.play_in.clear();
        let mut view = None;
        records.context(|ctx| view = Some(bracket_view(ctx, &no_play_in, None).unwrap()));
        let view = view.unwrap();
        assert_eq!(view.games.len(), 14);
        assert!(view.columns.iter().all(|c| c.section == 0));
        assert_eq!(view.columns[0].title, "Round 1");
        assert_eq!(view.columns.len(), 5);
        let l = crate::bracket::layout(&view);
        assert!(l.column_y.iter().all(|&y| y == 0));
    }

    // ───── ★v0.2.15 플레이인 2팀 진출 ─────

    fn two_qualifier_stage(teams: Seed, double: bool, main_seed: Seed, second: Seed) -> crate::tournament::PlayIn {
        crate::tournament::PlayIn { bracket: format::seeded_bracket(teams, 5, double), main_seed, second_seed: Some(second) }
    }

    #[test]
    fn two_qualifier_play_in_skips_the_final_and_frees_two_main_slots() {
        crate::lang::set_ko(true);
        // 싱글 4팀: 준결승 2경기만 치르고 두 승자가 본선 8번·7번 자리로
        let stage = two_qualifier_stage(4, false, 8, 7);
        assert!(stage.validate(8).is_ok());
        assert_eq!(stage.advance(), 2);
        assert_eq!(stage.played().len(), 2);
        assert_eq!(stage.rounds(), 1);
        assert_eq!(stage.exits(), vec![(8, Slot::Winner(1)), (7, Slot::Winner(2))]);
        assert_eq!(crate::tournament::entrant_count(&Preset::Msi.format(), Some(&stage)), 8 + 4 - 2);
        assert_eq!((1..=8).map(|seed| stage.direct_index(seed)).collect::<Vec<_>>(),
            vec![Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), None, None]);
        assert_eq!(stage.direct_seeds(8), vec![1, 2, 3, 4, 5, 6]);
        // 진출 자리가 사이에 있어도 직행 칸 번호가 이어진다
        let middle = two_qualifier_stage(4, false, 2, 5);
        assert_eq!((1..=8).map(|seed| middle.direct_index(seed)).collect::<Vec<_>>(),
            vec![Some(0), None, Some(1), Some(2), None, Some(3), Some(4), Some(5)]);
        // 더블: 그랜드 파이널을 빼고 승자조 결승 승자 + 패자조 결승 승자
        for teams in [3, 4, 8] {
            let stage = two_qualifier_stage(teams, true, 8, 1);
            assert!(stage.validate(8).is_ok(), "{teams}");
            let full = &stage.bracket.matches;
            assert_eq!(stage.played().len(), full.len() - 1);
            assert_eq!(stage.exits().iter().map(|&(_, slot)| slot).collect::<Vec<_>>(), full.last().unwrap().slots.to_vec());
            assert!(stage.exits().iter().all(|&(_, slot)| matches!(slot, Slot::Winner(_))), "{teams}");
        }
        // 막는 것: 싱글 3팀(1번 시드가 바로 결승 자리) · 같은 자리 둘 · 본선 밖 자리
        assert!(two_qualifier_stage(3, false, 8, 7).validate(8).is_err());
        assert!(two_qualifier_stage(4, false, 8, 8).validate(8).is_err());
        assert!(two_qualifier_stage(4, false, 8, 9).validate(8).is_err());
        // 1팀 진출은 그대로: 결승 포함 전부 · 결승 승자 하나
        let one = msi_play_in(true);
        assert_eq!(one.played().len(), one.bracket.matches.len());
        assert_eq!(one.exits(), vec![(8, Slot::Winner(one.bracket.matches.len()))]);
        assert_eq!(crate::tournament::entrant_count(&Preset::Msi.format(), Some(&one)), 8 + 4 - 1);
        // v0.2.14 이하가 저장한 플레이인(필드 없음) = 1팀 진출 · 1팀 진출은 저장 모양도 v0.2.14 와 같다
        let old: crate::tournament::PlayIn = serde_json::from_value(json!({
            "bracket": serde_json::to_value(&one.bracket).unwrap(), "main_seed": 8,
        })).unwrap();
        assert_eq!(old, one);
        assert!(serde_json::to_value(&one).unwrap().get("second_seed").is_none());
    }

    #[test]
    fn cup_with_two_play_in_qualifiers_feeds_both_main_slots() {
        crate::lang::set_ko(true);
        for double in [false, true] {
            let stage = two_qualifier_stage(4, double, 8, 7);
            let (mut records, plan) = simulated_cup(Preset::Msi.format(), stage.clone(), false);
            let p = plan.play_in.len();
            assert_eq!(p, stage.bracket.matches.len() - 1);
            // 본선 8번 자리 = 결승 왼쪽 자리 출처, 7번 = 오른쪽 자리 출처(같은 플레이인 경기 id 로)
            let [left, right] = stage.bracket.matches.last().unwrap().slots.map(|slot| match slot {
                Slot::Winner(k) => json!({"WinnerOf": plan.play_in[k - 1]}),
                _ => unreachable!(),
            });
            let sides: Vec<Value> = plan.knockout.iter()
                .flat_map(|id| [records.matches[id]["team1"].clone(), records.matches[id]["team2"].clone()]).collect();
            assert!(sides.contains(&left) && sides.contains(&right), "{sides:?}");
            assert_eq!(TeamSource::Winner(1).json(), json!({"WinnerOf": 1}));
            // 순위 화면: 플레이인 단에 「플레이인 결승」 열이 없다 · 본선 두 자리 글자 = 각 출처 경기
            let mut view = None;
            records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
            let view = view.unwrap();
            assert_eq!(view.games.len(), p + 14);
            let play_in_cols: Vec<_> = view.columns.iter().filter(|c| c.section == 0).collect();
            assert!(!play_in_cols.is_empty());
            assert!(play_in_cols.iter().all(|c| c.title != "플레이인 결승"), "{:?}", play_in_cols.iter().map(|c| &c.title).collect::<Vec<_>>());
            assert!(play_in_cols.iter().all(|c| c.games.iter().all(|&g| g < p)));
            for slot in stage.bracket.matches.last().unwrap().slots {
                let Slot::Winner(k) = slot else { unreachable!() };
                let caption = format!("{k}경기 승자");
                assert!(view.games[p..].iter().flat_map(|g| &g.sides).any(|s| s.caption == caption), "{caption}");
            }
            // 다 치르면(작은 번호 승) 두 진출팀이 모두 본선에 이름으로
            play_out_cup(&mut records, &plan, &stage);
            let mut view = None;
            records.context(|ctx| view = Some(bracket_view(ctx, &plan, None).unwrap()));
            let view = view.unwrap();
            assert!(view.games.iter().all(|g| g.sides.iter().all(|s| s.team.is_some())));
            let main: BTreeSet<Id> = view.games[p..].iter().flat_map(|g| &g.sides).filter_map(|s| s.team).collect();
            let qualified: BTreeSet<Id> = main.iter().copied().filter(|&t| t >= 200).collect();
            // 싱글 = 1·2번 시드(201·202) / 더블 = 승자조 결승 승자 201 + 패자조 결승 승자 202
            assert_eq!(qualified, BTreeSet::from([201, 202]), "double={double}");
        }
    }

    #[test]
    fn two_play_in_qualifiers_enter_their_own_groups_as_their_matches_end() {
        let (mut records, mut plan) = simulated(Preset::Group8.format());
        // Group8 = A조 [1,4,5,8] · B조 [2,3,6,7] → 본선 8번 = A조, 7번 = B조
        let stage = two_qualifier_stage(4, false, 8, 7);
        plan.cup = true;
        plan.play_in = vec![100, 101];
        let (group, entries) = play_in_groups(&plan.format, &stage, &plan.play_in);
        assert_eq!(group, None);
        assert_eq!(entries, vec![
            PlayInEntry { group: 0, from: 100, winner: true },
            PlayInEntry { group: 1, from: 101, winner: true },
        ]);
        // 1팀 진출은 옛 필드 그대로
        assert_eq!(play_in_groups(&plan.format, &msi_play_in(false), &[100, 101, 102]), (Some(0), vec![]));
        plan.play_in_entries = entries;
        records.tournament = json!({
            "groups": [{"21": empty_standing()}, {"22": empty_standing()}],
            "group_matches": plan.lead.iter().flatten().copied().collect::<Vec<_>>(),
            "tournament_matches": cup_order(&plan.play_in.iter().chain(&plan.knockout).copied().collect::<Vec<_>>()),
        });
        records.matches.insert(100, json!({"running_state": "Wait"}));
        records.matches.insert(101, json!({"running_state": "Wait"}));
        records.context(|ctx| advance(ctx, plan.clone()).unwrap());
        assert_eq!(records.tournament["groups"][0].as_object().unwrap().len(), 1);
        // 101 이 먼저 끝남 → B조에만
        records.matches.get_mut(&101).unwrap()["running_state"] = json!({"End": {"winner": 33, "loser": 34}});
        records.context(|ctx| advance(ctx, plan.clone()).unwrap());
        assert_eq!(records.tournament["groups"][1]["33"], empty_standing());
        assert!(records.tournament["groups"][0].get("33").is_none());
        let saved: Plan = serde_json::from_str(&records.saves[&key(0, true)]).unwrap();
        assert_eq!(saved.play_in_entries, vec![PlayInEntry { group: 0, from: 100, winner: true }]);
        // 100 이 끝남 → A조 · 다시 돌려도 중복 없음
        records.matches.get_mut(&100).unwrap()["running_state"] = json!({"End": {"winner": 31, "loser": 32}});
        records.context(|ctx| advance(ctx, saved).unwrap());
        let saved: Plan = serde_json::from_str(&records.saves[&key(0, true)]).unwrap();
        assert!(saved.play_in_entries.is_empty());
        records.context(|ctx| advance(ctx, saved).unwrap());
        assert_eq!(records.tournament["groups"][0].as_object().unwrap().keys().collect::<Vec<_>>(), ["21", "31"]);
        assert_eq!(records.tournament["groups"][1].as_object().unwrap().keys().collect::<Vec<_>>(), ["22", "33"]);
    }

    #[test]
    fn two_qualifier_rules_are_stored_where_older_versions_do_not_look() {
        let rule = |stage: crate::tournament::PlayIn| crate::tournament::Rule {
            format: Preset::Msi.format(), entrants: (1..=10).map(crate::tournament::CupSeed::Default).collect(),
            play_in: Some(stage), applied: None, skip: None, free: true,
        };
        let mut records = Records::default();
        // 2팀 진출 → cup_rules.v2.* 만. v0.2.14 이하는 cup_rules.v1.* 만 읽으므로 이 규칙을 못 본다(다른 규칙은 그대로 갱신).
        records.context(|ctx| crate::tournament::store_rule(ctx, 5, &rule(two_qualifier_stage(4, false, 8, 7))).unwrap());
        assert_eq!(records.saves.keys().collect::<Vec<_>>(), ["cup_rules.v2.5"]);
        records.context(|ctx| {
            let saved = crate::tournament::current_rule(ctx, 5).unwrap();
            assert_eq!(saved.play_in.unwrap().second_seed, Some(7));
        });
        // 1팀 진출로 바꾸면 v1 키로 돌아가고 v2 는 지운다(옛 판도 다시 읽는다)
        let one = crate::tournament::PlayIn { bracket: format::seeded_bracket(4, 5, false), main_seed: 8, second_seed: None };
        let mut single = rule(one);
        single.entrants = (1..=11).map(crate::tournament::CupSeed::Default).collect();
        records.context(|ctx| crate::tournament::store_rule(ctx, 5, &single).unwrap());
        assert_eq!(records.saves.keys().collect::<Vec<_>>(), ["cup_rules.v1.5"]);
        // v1 값 = v0.2.14 가 읽는 모양(second_seed 필드 없음)
        assert!(!records.saves["cup_rules.v1.5"].contains("second_seed"));
        records.context(|ctx| assert!(crate::tournament::current_rule(ctx, 5).unwrap().play_in.unwrap().second_seed.is_none()));
    }

    #[test]
    fn one_broken_cup_rule_does_not_stop_the_other_rules() {
        // 참가팀 수가 대진과 안 맞는 규칙 둘(예: 옛 판이 2팀 진출 규칙을 읽은 경우) — 전에는 첫 오류에서 멈췄다
        let broken = crate::tournament::Rule {
            format: Preset::Msi.format(), entrants: vec![], play_in: None, applied: None, skip: None, free: true,
        };
        let mut records = Records::default();
        for id in [5, 6] {
            records.saves.insert(format!("cup_rules.v1.{id}"), serde_json::to_string(&broken).unwrap());
        }
        records.context(|ctx| {
            let error = crate::tournament::refresh(ctx).unwrap_err();
            assert_eq!(error.lines().count(), 2, "{error}");
        });
    }
}
