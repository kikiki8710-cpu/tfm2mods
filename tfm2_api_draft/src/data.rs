use mod_api_stable::{RecordKindV1 as Kind, StableServerCtx};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Fixture {
    pub id: usize,
    pub human: usize,
    pub cpu: usize,
    pub date: String,
    pub wins_needed: usize,
    pub running: bool,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Champion {
    pub key: String,
    pub category: Option<String>,
    pub tags: Vec<String>,
}

pub fn id(value: &Value) -> Option<usize> {
    value.as_u64().and_then(|number| number.try_into().ok())
}

fn ids(value: &Value) -> impl Iterator<Item = usize> + '_ {
    value.as_array().into_iter().flatten().filter_map(id)
}

fn json_value(raw: Option<String>) -> Value {
    raw.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

fn record(ctx: &StableServerCtx<'_>, kind: Kind, record_id: usize, field: &str) -> Value {
    json_value(ctx.record_get_json(kind, record_id, field))
}

fn team(ctx: &StableServerCtx<'_>, team_id: usize, field: &str) -> Value {
    json_value(ctx.team_get_json(team_id, field))
}

fn side_team(value: &Value) -> Option<usize> {
    id(&value["Normal"])
}

fn variant(value: &Value) -> Option<&str> {
    value
        .as_str()
        .or_else(|| value.as_object()?.keys().next().map(String::as_str))
}

fn day(value: &Value) -> Option<&str> {
    let date = value.as_str()?;
    date.get(..10)
}

fn competitive(value: &Value) -> bool {
    value["is_practice"] != true
        && value["is_room_practice"] != true
        && variant(&value["game_rule"]).is_none_or(|rule| rule == "Game5V5")
}

pub fn parse_fixture(match_id: usize, human: usize, today: &str, value: &Value) -> Option<Fixture> {
    if !competitive(value) || day(&value["date"])? != today {
        return None;
    }
    let [first, second] = [side_team(&value["team1"])?, side_team(&value["team2"])?];
    let cpu = if human == first {
        second
    } else if human == second {
        first
    } else {
        return None;
    };
    let state = variant(&value["running_state"])?;
    if cpu == human || !matches!(state, "Wait" | "Running") {
        return None;
    }
    Some(Fixture {
        id: match_id,
        human,
        cpu,
        date: value["date"].as_str()?.to_owned(),
        wins_needed: id(&value["need_win"]).unwrap_or(1),
        running: state == "Running",
    })
}

pub fn read_fixture(
    ctx: &StableServerCtx<'_>,
    match_id: usize,
    human: usize,
    today: &str,
) -> Option<Fixture> {
    parse_fixture(
        match_id,
        human,
        today,
        &record(ctx, Kind::Match, match_id, ""),
    )
}

fn league(ctx: &StableServerCtx<'_>, human: usize) -> Value {
    id(&team(ctx, human, "league_id"))
        .map(|league_id| record(ctx, Kind::League, league_id, ""))
        .unwrap_or(Value::Null)
}

fn competition_ids(ctx: &StableServerCtx<'_>, human: usize) -> BTreeSet<usize> {
    let league = league(ctx, human);
    let mut result = BTreeSet::new();
    let competitions: Vec<_> = ids(&league["competitions"]).collect();
    for &competition in competitions.iter().rev().take(2) {
        let data = record(ctx, Kind::LeagueCompetition, competition, "");
        for key in ["matches", "playoffs", "promotion_series"] {
            result.extend(ids(&data[key]));
        }
    }
    result
}

fn news_variants<'a>(
    news: &'a Value,
    type_name: &'a str,
) -> impl Iterator<Item = (&'a Value, &'a Value)> {
    news.as_array()
        .into_iter()
        .flatten()
        .filter_map(move |entry| entry.get("ty")?.get(type_name).map(|data| (entry, data)))
}

pub fn find_fixture(ctx: &StableServerCtx<'_>, human: usize, today: &str) -> Option<Fixture> {
    let news = team(ctx, human, "news");
    let official =
        news_variants(&news, "PreMatchAnalysis").filter_map(|(_, report)| id(&report["match_id"]));
    let candidates: BTreeSet<_> = official
        .chain(competition_ids(ctx, human))
        .chain(recent_match_ids(ctx, 384))
        .collect();
    let fixtures = candidates
        .into_iter()
        .filter_map(|match_id| read_fixture(ctx, match_id, human, today));
    fixtures.min_by(|a, b| {
        (!a.running, a.date.as_str(), a.id).cmp(&(!b.running, b.date.as_str(), b.id))
    })
}

fn lineup(ctx: &StableServerCtx<'_>, team_id: usize) -> Value {
    let starters = team(ctx, team_id, "last_starting");
    let positions = ["top", "jungle", "mid", "bottom", "support"];
    let data: Vec<_> = starters.as_array().into_iter().flatten().zip(positions)
        .filter_map(|(entry, lane)| {
            let athlete = id(entry)?;
            Some(json!({
                "lane":lane,
                "stat":json_value(ctx.athlete_get_json(athlete, "stat")),
                "champion_proficiency":json_value(ctx.athlete_get_json(athlete, "champion_proficiency"))
            }))
        }).collect();
    json!(data)
}

fn league_report(news: &Value, league: &Value) -> Value {
    let reports = news_variants(news, "LeagueMetaReport");
    let matches_league = |data: &Value| {
        let Some(name) = data["league_name"].as_str() else {
            return false;
        };
        ["name", "full_name"]
            .into_iter()
            .any(|key| league[key].as_str() == Some(name))
    };
    reports
        .filter(|(_, data)| matches_league(data))
        .max_by_key(|(entry, _)| entry["date"].as_str())
        .map(|(entry, data)| json!({"date":entry["date"], "positions":data["positions"]}))
        .unwrap_or(Value::Null)
}

fn competition_champions(ctx: &StableServerCtx<'_>, league: &Value) -> Value {
    let Some(competition) = ids(&league["competitions"]).last() else {
        return Value::Null;
    };
    let stats = record(ctx, Kind::LeagueCompetition, competition, "statistics");
    let mut totals: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for player in stats
        .as_object()
        .into_iter()
        .flat_map(|stats| stats.values())
    {
        for (champion, score) in player["champion_detail"].as_object().into_iter().flatten() {
            let count = totals.entry(champion).or_default();
            count.0 += score["matches"].as_u64().unwrap_or_default();
            count.1 += score["wins"].as_u64().unwrap_or_default();
        }
    }
    let mut totals: Vec<_> = totals
        .into_iter()
        .filter(|(_, (games, _))| *games > 0)
        .collect();
    totals.sort_by_key(|(name, (games, _))| (std::cmp::Reverse(*games), *name));
    json!(totals
        .into_iter()
        .take(32)
        .map(|(champion, (matches, wins))| {
            json!({"champion":champion,"matches":matches,"wins":wins})
        })
        .collect::<Vec<_>>())
}

fn report_about(news: &Value, match_id: usize, enemy: usize) -> Value {
    news_variants(news, "PreMatchAnalysis")
        .filter(|(_, data)| id(&data["match_id"]) == Some(match_id) && id(&data["enemy_team_id"]) == Some(enemy))
        .max_by_key(|(entry, _)| entry["date"].as_str())
        .map(|(_, data)| json!({
            "tactics":data["tactics"], "champion_picks":data["champion_picks"], "insights":data["insights"],
            "has_match_history":data["has_match_history"], "analysis_level":data["analysis_level"]
        }))
        .unwrap_or(Value::Null)
}

#[derive(Default)]
struct RecentSummary {
    sets: Vec<Value>,
    picks: BTreeMap<String, (usize, usize)>,
}

impl RecentSummary {
    fn push(&mut self, replay: &Value, human: usize, catalog: &BTreeSet<String>) {
        let (own, enemy, blue) = if id(&replay["blue_team_id"]) == Some(human) {
            ("blue", "red", true)
        } else if id(&replay["red_team_id"]) == Some(human) {
            ("red", "blue", false)
        } else {
            return;
        };
        let key = |side: &str, field: &str| format!("{side}_{field}");
        let roster = &replay[key(own, "team")];
        let enemy_roster = &replay[key(enemy, "team")];
        if roster.as_array().map(Vec::len) != Some(5)
            || enemy_roster.as_array().map(Vec::len) != Some(5)
        {
            return;
        }
        let own_bans = &replay[key(own, "ban")];
        let enemy_bans = &replay[key(enemy, "ban")];
        let both_bans: BTreeSet<_> = [own_bans, enemy_bans]
            .into_iter()
            .flat_map(|bans| {
                bans.as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
            })
            .collect();
        for champion in catalog {
            let counts = self.picks.entry(champion.clone()).or_default();
            if !both_bans.contains(champion.as_str())
                && own_bans.is_array()
                && enemy_bans.is_array()
            {
                counts.1 += 1;
            }
        }
        let lineup: Vec<_> = roster
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|player| {
                let champion = player["champion"].as_str()?;
                self.picks.entry(champion.to_owned()).or_default().0 += 1;
                Some(json!({"champion":champion,"lane":player["position"]}))
            })
            .collect();
        self.sets.push(json!({
            "side": if blue { "blue" } else { "red" },
            "won": replay["blue_team_win"].as_bool().map(|won| won == blue),
            "patch":replay["version"], "two_phase_ban":replay["two_phase_ban"], "banpick_style":replay["banpick_style"],
            "ordered_own_picks":replay[key(own, "picks")], "ordered_enemy_picks":replay[key(enemy, "picks")],
            "own_bans":own_bans, "enemy_bans":enemy_bans, "own_lineup":lineup
        }));
    }

    fn finish(self) -> Value {
        let mut counts: Vec<_> = self
            .picks
            .into_iter()
            .filter(|(_, (picks, _))| *picks > 0)
            .collect();
        counts.sort_by_key(|(key, (picks, _))| (std::cmp::Reverse(*picks), key.clone()));
        let picks: Vec<_> = counts.into_iter().take(20).map(|(champion, (picked, not_banned))| {
            json!({"champion":champion,"picked_sets":picked,"not_banned_sets":not_banned})
        }).collect();
        json!({"sample_sets":self.sets.len(),"champion_counts":picks,"sets_newest_first":self.sets})
    }
}

fn recent_match_ids(ctx: &StableServerCtx<'_>, limit: usize) -> impl Iterator<Item = usize> {
    let mut matches = ctx.record_ids(Kind::Match);
    matches.sort_unstable();
    matches.into_iter().rev().take(limit)
}

fn recent_draft(ctx: &StableServerCtx<'_>, fixture: &Fixture, catalog: &BTreeSet<String>) -> Value {
    let mut match_ids = competition_ids(ctx, fixture.human);
    match_ids.extend(recent_match_ids(ctx, 256));
    let mut completed = Vec::new();
    for match_id in match_ids {
        if match_id == fixture.id {
            continue;
        }
        let data = record(ctx, Kind::Match, match_id, "");
        if !competitive(&data)
            || ![&data["team1"], &data["team2"]]
                .into_iter()
                .any(|side| side_team(side) == Some(fixture.human))
        {
            continue;
        }
        let Some(date) = data["date"]
            .as_str()
            .filter(|date| *date <= fixture.date.as_str())
        else {
            continue;
        };
        let replays: Vec<_> = ids(&data["replays"]).collect();
        if !replays.is_empty() {
            completed.push((date.to_owned(), replays));
        }
    }
    completed.sort_by(|a, b| b.0.cmp(&a.0));
    let mut summary = RecentSummary::default();
    let mut seen = BTreeSet::new();
    for replay in completed
        .iter()
        .flat_map(|(_, replays)| replays.iter().rev())
        .copied()
    {
        if seen.insert(replay) {
            summary.push(
                &record(ctx, Kind::MatchReplay, replay, ""),
                fixture.human,
                catalog,
            );
        }
        if summary.sets.len() == 12 {
            break;
        }
    }
    summary.finish()
}

pub fn snapshot(
    ctx: &StableServerCtx<'_>,
    fixture: &Fixture,
    champions: &[Champion],
    catalog: &BTreeSet<String>,
) -> Value {
    let human_news = team(ctx, fixture.human, "news");
    let cpu_news = team(ctx, fixture.cpu, "news");
    let league = league(ctx, fixture.human);
    json!({
        "series":{"wins_needed":fixture.wins_needed, "date":fixture.date},
        "league_meta":league_report(&human_news, &league),
        "league_native_season_champion_totals":competition_champions(ctx, &league),
        "champion_catalog":champions,
        "human":{
            "team_color_strategy":team(ctx, fixture.human, "team_color_strategy"),
            "last_starting_lineup":lineup(ctx, fixture.human),
            "recent_draft":recent_draft(ctx, fixture, catalog)
        },
        "cpu":{
            "team_color_strategy":team(ctx, fixture.cpu, "team_color_strategy"),
            "last_starting_lineup":lineup(ctx, fixture.cpu),
            "scouting_about_human":report_about(&cpu_news, fixture.id, fixture.human)
        },
        "human_scouting_about_cpu":report_about(&human_news, fixture.id, fixture.cpu)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_must_be_todays_resolved_competitive_match() {
        let mut value = json!({"date":"2027-02-06T17:00:00","team1":{"Normal":3},"team2":{"Normal":9},
            "running_state":"Wait","need_win":2,"is_practice":false});
        assert_eq!(parse_fixture(14, 9, "2027-02-06", &value).unwrap().cpu, 3);
        assert!(parse_fixture(14, 9, "2027-02-05", &value).is_none());
        value["is_practice"] = json!(true);
        assert!(parse_fixture(14, 9, "2027-02-06", &value).is_none());
    }

    #[test]
    fn recent_counts_exclude_explicit_bans_and_follow_the_human_side() {
        let five = vec![json!({"champion":"ninja","position":"Mid"}); 5];
        let unique = vec![
            json!({"champion":"ninja","position":"Mid"}),
            json!({"champion":"warrior","position":"Top"}),
            json!({"champion":"pirate","position":"Bottom"}),
            json!({"champion":"barbarian","position":"Jungle"}),
            json!({"champion":"bard","position":"Support"}),
        ];
        let mut summary = RecentSummary::default();
        summary.push(
            &json!({"blue_team_id":3,"red_team_id":9,"blue_team":five,"red_team":unique,
            "blue_ban":["knight"],"red_ban":[],"blue_team_win":false,"red_picks":["ninja"]}),
            9,
            &BTreeSet::from(["ninja".to_owned(), "knight".to_owned()]),
        );
        let out = summary.finish();
        assert_eq!(out["sample_sets"], 1);
        assert_eq!(
            out["sets_newest_first"][0]["ordered_own_picks"],
            json!(["ninja"])
        );
        assert_eq!(out["sets_newest_first"][0]["won"], true);
        let ninja = out["champion_counts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["champion"] == "ninja")
            .unwrap();
        assert_eq!(ninja["not_banned_sets"], 1);
    }
}
