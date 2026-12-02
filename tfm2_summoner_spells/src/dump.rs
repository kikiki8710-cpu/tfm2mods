//! 화면 구조 진단: 팀전술 화면(main.contents.strategy)·경기 화면(ingame) 노드 트리를 처음 한 번 로그로(경로 · 종류 · 위치 · 글자).
//! 0.7.4 오른쪽 선수 목록 노드 경로를 확인하려는 것(기록은 0.5.2 기준뿐). 확인 뒤 끌 것.
use mod_api_stable::StableClient;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static DONE_STRAT: AtomicBool = AtomicBool::new(false);
static DONE_GAME: AtomicBool = AtomicBool::new(false);

fn walk(ctx: &StableClient<'_>, path: &str, depth: usize, max_depth: usize, out: &mut Vec<String>) {
    if out.len() > 1500 { return; }
    let kind = ctx.ui_runner_name(path).unwrap_or_default();
    let r = ctx.ui_node_rect(path).map(|(x, y, w, h)| format!("{x:.0},{y:.0} {w:.0}x{h:.0}")).unwrap_or_default();
    let vis = ctx.ui_visible(path).map(|v| if v { "" } else { " (숨김)" }).unwrap_or("");
    let t = if kind == "label" { ctx.ui_text(path).map(|t| format!(" \"{}\"", t.chars().take(30).collect::<String>())).unwrap_or_default() } else { String::new() };
    out.push(format!("{}{path} [{kind}] {r}{vis}{t}", "  ".repeat(depth)));
    if depth >= max_depth { return; }
    for c in ctx.ui_child_names(path) { if c.starts_with("ss_") { continue; } walk(ctx, &format!("{path}.{c}"), depth + 1, max_depth, out); }
}
static DONE_REC: AtomicBool = AtomicBool::new(false);
fn cut(s: &str, n: usize) -> String { if s.chars().count() <= n { s.to_string() } else { format!("{}…({}자)", s.chars().take(n).collect::<String>(), s.chars().count()) } }
/// 12-02 조사(사용자: "포지션·챔피언 정보가 시합 데이터 어딘가 분명히 있다"): 팀전술 화면에서 경기 기록을 한 번 로그로.
///   ① 진행 중(running_state ≠ Finished)인 우리 팀 경기(Match·MatchNormal) 원문 ② 가장 최근 세트 기록(MatchReplay) 의 팀·포지션·챔피언
///   → 전술 화면 매치업의 챔피언이 어느 기록에 있는지(밴픽 뒤 세트 기록이 이미 생기는지) 확인. 확인 뒤 끌 것.
fn dump_records(ctx: &StableClient<'_>) {
    use mod_api_stable::RecordKindV1 as R;
    let our = ctx.player_team_id();
    let mut out = vec![format!("우리 팀 {our:?} · 경기 수 Match {} MatchNormal {} MatchReplay {}", ctx.record_ids(R::Match).len(), ctx.record_ids(R::MatchNormal).len(), ctx.record_ids(R::MatchReplay).len())];
    for k in [R::Match, R::MatchNormal] {
        for id in ctx.record_ids(k) {
            let Some(st) = ctx.record_get_json(k, id, "running_state") else { continue };
            if st.contains("Finished") { continue; }
            let all = ctx.record_get_json(k, id, "").unwrap_or_default();
            let ours = our.map_or(false, |t| all.contains(&format!("\"Normal\":{t}")) || all.contains(&format!("\"Normal\": {t}")));
            out.push(format!("[{k:?} {id}] 상태 {st} 우리경기 {ours} :: {}", cut(&all, if ours { 4000 } else { 300 })));
        }
    }
    let mut reps = ctx.record_ids(R::MatchReplay); reps.sort();
    for id in reps.iter().rev().take(3) {
        let f = |key: &str| ctx.record_get_json(R::MatchReplay, *id, key).unwrap_or_default();
        out.push(format!("[MatchReplay {id}] blue_team_id {} red_team_id {} game_tick {}\n  blue {}\n  red {}", f("blue_team_id"), f("red_team_id"), f("game_tick"), cut(&f("blue_team"), 1500), cut(&f("red_team"), 1500)));
        if out.len() == 1 + 0 { break; }
    }
    if let Some(&id) = reps.last() { let keys = ctx.record_get_json(R::MatchReplay, id, "").map(|j| serde_json::from_str::<serde_json::Value>(&j).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(","))).unwrap_or_default()).unwrap_or_default(); out.push(format!("MatchReplay 필드: {keys}")); }
    crate::log(&format!("== 경기 기록 조사\n{}", out.join("\n")));
}
pub fn tick(ctx: &mut StableClient<'_>, frame: u64) {
    if frame % 30 != 0 { return; }
    // 12-02 조사 끝(결과 = REPORT RE6-12-02_경기기록-챔피언위치.md) → 끔
    if false && !DONE_REC.load(Relaxed) && ctx.ui_exists("main.contents.strategy") {
        DONE_REC.store(true, Relaxed);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dump_records(ctx)));
    }
    // 12-03 0.8.0 릴리스 전 끔(deploy-verify 경고 · 노드 경로 확인 끝) — 화면 노드 덤프 2종
    if false && !DONE_STRAT.load(Relaxed) && ctx.ui_exists("main.contents.strategy") {
        DONE_STRAT.store(true, Relaxed);
        let mut out = vec![]; walk(ctx, "main.contents.strategy", 0, 7, &mut out);
        crate::log(&format!("== 팀전술 화면 노드 {}개\n{}", out.len(), out.join("\n")));
    }
    if false && !DONE_GAME.load(Relaxed) && ctx.ui_exists("ingame.header.game_time") {
        DONE_GAME.store(true, Relaxed);
        let mut out = vec![]; walk(ctx, "ingame", 0, 3, &mut out);
        crate::log(&format!("== 경기 화면 노드 {}개\n{}", out.len(), out.join("\n")));
    }
}
