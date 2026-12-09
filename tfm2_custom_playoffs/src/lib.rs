#[macro_use]
mod lang;
mod bracket;
mod format;
mod native;
mod presets;
mod season;
mod tournament;
mod ui;

use mod_api_stable::{
    declare_stable_mod, CommandResultV1, LogLevel, RecordKindV1 as Kind, StableCommand, StableHost,
    StableMod, StableServerCtx, StableServerExtension,
};
use season::FixtureTiming;
use serde_json::Value;
use std::sync::{Arc, Mutex};

const MOD_ID: &str = "tfm2_custom_playoffs";
const COMMAND: &str = "apply_custom_playoffs";
const LIST_COMMAND: &str = "list_custom_playoff_leagues";
/// ★v0.2.6 순위 화면 대진표 새로 고침(진행 콜백은 시간이 흘러야 도니, 화면을 열 때·보는 동안 클라이언트가 요청)
pub(crate) const BRACKET_COMMAND: &str = "refresh_custom_playoff_brackets";

#[derive(Clone, Copy, Eq, PartialEq)]
enum Target {
    League(usize),
    Cup(usize),
}

#[derive(Clone)]
struct SavedFormat {
    format: format::Format,
    qualifiers: Vec<tournament::CupSeed>,
    play_in: Option<tournament::PlayIn>,
    queued: bool,
    free: bool,
}

#[derive(Clone)]
struct Competition {
    target: Target,
    name: String,
    capacity: u8,
    saved: Option<SavedFormat>,
    timing: Timing,
    berths: Option<tournament::Berths>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Timing {
    Current,
    Future,
    Started,
    Unscheduled,
    Unknown,
}

fn catalog(ctx: &StableServerCtx<'_>, player_team: Option<usize>) -> Vec<Competition> {
    let preferred = player_team
        .and_then(|team| ctx.team_get_i64(team, "league_id"))
        .and_then(|id| usize::try_from(id).ok());
    let mut entries = vec![];
    let today = native::Game::open(ctx)
        .ok()
        .and_then(|game| game.date())
        .map(season::Day::native);
    for kind in [Kind::League, Kind::Tournament] {
        for id in ctx.record_ids(kind) {
            let Ok(record) = season::get::<Value>(ctx, kind, id, "") else {
                continue;
            };
            let latest = record
                .get("competitions")
                .and_then(Value::as_array)
                .and_then(|competitions| competitions.last())
                .and_then(Value::as_u64)
                .map(|id| id as usize);
            let name = record
                .get("full_name")
                .or_else(|| record.get("name"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| crate::tr!("대회 {id}", "Competition {id}"));
            let (target, capacity, saved, timing) = match kind {
                Kind::League => {
                    let Some(latest) = latest else {
                        continue;
                    };
                    let count =
                        season::get::<Value>(ctx, Kind::LeagueCompetition, latest, "standings")
                            .ok()
                            .and_then(|table| table.as_object().map(|teams| teams.len()))
                            .unwrap_or(0);
                    let count = if count >= 2 {
                        count
                    } else {
                        season::regular_season(ctx, latest).map_or(0, |(_, count)| count)
                    };
                    let saved =
                        season::saved_format(ctx, latest, false).map(|format| SavedFormat {
                            format,
                            qualifiers: vec![],
                            play_in: None,
                            queued: false,
                            free: true,
                        });
                    let fixtures = today.and_then(|today| {
                        season::fixture_timing(
                            ctx,
                            Kind::LeagueCompetition,
                            latest,
                            &["playoffs"],
                            today,
                        )
                    });
                    let timing = match fixtures {
                        Some(FixtureTiming::Editable) => Timing::Current,
                        Some(FixtureTiming::Started) => Timing::Started,
                        Some(FixtureTiming::Unscheduled) => Timing::Unscheduled,
                        None => Timing::Unknown,
                    };
                    (Target::League(id), count.min(16) as u8, saved, timing)
                }
                Kind::Tournament => {
                    let saved = tournament::current_rule(ctx, id).map(|rule| SavedFormat {
                        format: rule.format,
                        qualifiers: rule.entrants,
                        play_in: rule.play_in,
                        queued: rule.applied.is_none(),
                        free: rule.free,
                    });
                    let timing = match (today, latest) {
                        (Some(today), Some(competition)) => {
                            let finalized = season::get::<bool>(
                                ctx,
                                Kind::TournamentCompetition,
                                competition,
                                "finalized",
                            );
                            match finalized {
                                Ok(true) => Timing::Future,
                                Ok(false) => match season::fixture_timing(
                                    ctx,
                                    Kind::TournamentCompetition,
                                    competition,
                                    &["group_matches", "tournament_matches"],
                                    today,
                                ) {
                                    Some(FixtureTiming::Editable) => Timing::Current,
                                    Some(FixtureTiming::Started | FixtureTiming::Unscheduled) => {
                                        Timing::Future
                                    }
                                    None => Timing::Unknown,
                                },
                                Err(_) => Timing::Unknown,
                            }
                        }
                        (_, None) => Timing::Future,
                        _ => Timing::Unknown,
                    };
                    (Target::Cup(id), format::MAX_TEAMS, saved, timing)
                }
                _ => unreachable!(),
            };
            let berths = match target {
                Target::Cup(id) => tournament::berths(ctx, id),
                Target::League(_) => None,
            };
            entries.push(Competition {
                target,
                name,
                capacity,
                saved,
                timing,
                berths,
            });
        }
    }
    entries.sort_by_key(|entry| match entry.target {
        Target::League(id) => (0, Some(id) != preferred, id),
        Target::Cup(id) => (
            1,
            false,
            if id == 2 {
                0
            } else if id == 3 {
                1
            } else {
                id + 2
            },
        ),
    });
    entries
}

struct Request {
    nonce: u64,
    target: Target,
    format: format::Format,
    qualifiers: Vec<tournament::CupSeed>,
    play_in: Option<tournament::PlayIn>,
    free: bool,
    /// ★v0.2.12(12-08) 「모든 리그에 적용」: 목록의 국내 리그 전부에 같은 형식을 적용(유저 요청 · 디스코드 seaway 제보 계기)
    all_leagues: bool,
}

#[derive(Default)]
struct Bridge {
    serial: u64,
    pending: Option<Request>,
    reply: Option<(Target, Result<String, String>)>,
    /// ★v0.2.12 일괄 적용 결과(리그 id별) — 이름은 클라이언트가 번역된 목록으로 붙인다
    batch: Option<Vec<(usize, Result<String, String>)>>,
    catalog: Option<Vec<Competition>>,
    progression_error: Option<String>,
    /// ★v0.2.6 순위 화면 대진표(서버 진행 콜백이 채움 · 같은 프로세스 브리지)
    brackets: Vec<bracket::View>,
}

struct Server(Arc<Mutex<Bridge>>);

impl Server {
    fn progress(&self, ctx: &mut StableServerCtx<'_>) {
        // ★v0.2.5(12-03) 연도별 기록·국제대회 순위 기준 시즌·최종 순위 보정(한 번만 설치)
        let result = native::install_final_patches()
            .and(tournament::refresh(ctx))
            .and(season::refresh(ctx))
            .err();
        season::publish_rankings(ctx);
        // ★v0.2.10(12-07) 대진표(bracket_views)는 여기서 계산하지 않는다 — 리그 레코드 전체·플레이오프 전 경기·로고를
        // 매 관리 틱 두 번씩 읽어 날짜 진행이 크게 느려졌다(디시 제보 12-07). 순위 화면이 열릴 때·보는 동안 ~5초마다
        // 클라이언트가 BRACKET_COMMAND 로 요청하고(bracket::frame), 적용 직후에도 handle_command 가 채운다.
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .progression_error = result;
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        native::unload_cups();
        native::unload_final_patches();
    }
}

impl StableServerExtension for Server {
    fn on_server_start(&self, ctx: &mut StableServerCtx<'_>) {
        native::reset_cups();
        native::reset_rankings();
        *self.0.lock().unwrap_or_else(|error| error.into_inner()) = Bridge::default();
        self.progress(ctx);
    }

    fn before_management_tick(&self, ctx: &mut StableServerCtx<'_>) {
        self.progress(ctx);
    }
    fn after_management_tick(&self, ctx: &mut StableServerCtx<'_>) {
        self.progress(ctx);
    }

    fn handle_command(
        &self,
        ctx: &mut StableServerCtx<'_>,
        cmd: &StableCommand<'_>,
    ) -> CommandResultV1 {
        let player_team = || {
            cmd.sender_team_id
                .or_else(|| cmd.sender_player_id.and_then(|id| ctx.player_team_id(id)))
        };
        if cmd.command == BRACKET_COMMAND {
            let brackets = season::bracket_views(ctx);
            self.0.lock().unwrap_or_else(|error| error.into_inner()).brackets = brackets;
            return CommandResultV1::Handled;
        }
        if cmd.command == LIST_COMMAND {
            let roster = catalog(ctx, player_team());
            self.0
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .catalog = Some(roster);
            return CommandResultV1::Handled;
        }
        if cmd.command != COMMAND {
            return CommandResultV1::Pass;
        }
        let team = player_team();
        let nonce: Option<u64> = std::str::from_utf8(cmd.payload)
            .ok()
            .and_then(|text| text.parse().ok());
        let request = {
            let mut bridge = self.0.lock().unwrap_or_else(|error| error.into_inner());
            bridge
                .pending
                .take_if(|request| Some(request.nonce) == nonce)
        };
        if let Some(request) = request {
            season::clear_applied();
            let mut batch = None;
            let result = match request.target {
                Target::League(_) if request.all_leagues => {
                    let leagues: Vec<usize> = catalog(ctx, team)
                        .iter()
                        .filter_map(|entry| match entry.target {
                            Target::League(id) => Some(id),
                            Target::Cup(_) => None,
                        })
                        .collect();
                    let results: Vec<_> = leagues
                        .into_iter()
                        .map(|id| (id, season::apply(ctx, id, request.format.clone())))
                        .collect();
                    let applied = results.iter().filter(|(_, result)| result.is_ok()).count();
                    batch = Some(results);
                    if applied > 0 {
                        Ok(String::new())
                    } else {
                        Err(String::new())
                    }
                }
                Target::League(id) => season::apply(ctx, id, request.format),
                Target::Cup(id) => {
                    tournament::apply(ctx, id, request.format, request.qualifiers, request.play_in, request.free)
                }
            };
            let refreshed = result.is_ok().then(|| catalog(ctx, team));
            // ★v0.2.6 적용 직후에도 순위 화면 대진표가 바로 보이게(진행 콜백은 시간이 흘러야 돈다)
            let brackets = result.is_ok().then(|| season::bracket_views(ctx));
            let mut bridge = self.0.lock().unwrap_or_else(|error| error.into_inner());
            if refreshed.is_some() {
                bridge.catalog = refreshed;
            }
            if let Some(brackets) = brackets {
                bridge.brackets = brackets;
            }
            bridge.batch = batch;
            bridge.reply = Some((request.target, result));
        }
        CommandResultV1::Handled
    }
}

fn init(host: &StableHost) -> StableMod {
    let mut module = StableMod::new(MOD_ID);
    let version = host.game_version();
    // ★0.8.0b(2026-12-03): 게임 버전 게이트 (0,7,4) → (0,8,0) — 0.8.0b 마이그 때 native.rs 만 재핀하고 이 줄을 놓쳐 기능 전체가 꺼졌다(deploy-verify FAIL)
    // ★v0.2.5(12-03): 한 소스로 0.7.4·0.8.0 둘 다 빌드(주소는 native::LAYOUTS 가 실행 파일로 고른다 · SDK 는 빌드 때 고름)
    if matches!((version.major, version.minor, version.patch), (0, 7, 4) | (0, 8, 0)) {
        let bridge = Arc::new(Mutex::new(Bridge::default()));
        module.set_extension(ui::Editor::new(bridge.clone()));
        module.set_server_extension(Server(bridge));
        host.log(
            LogLevel::Info,
            concat!("tfm2_custom_playoffs ", env!("CARGO_PKG_VERSION")),
        );
    }
    module
}

declare_stable_mod!(init);
