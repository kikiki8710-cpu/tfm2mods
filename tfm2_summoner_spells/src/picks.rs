//! 12-02 2차(사용자 설계): 우리 팀 주문 = (포지션, 챔피언) 표.
//!   · 표 = 모드 폴더 `spell_picks.json`(세이브와 무관하게 계속 쓴다 · BOM 없는 UTF-8) — 키 "top/demon" → ["flash","ignite"]
//!   · 표에 없는 조합 = 포지션 기본값(설정 파일 spells_config.jsonc 의 loadout)
//!   · 이번 세트 우리 팀 챔피언 = 밴픽 **스왑 단계**에서 기억(게임 밴픽 씬 raw — 공용 ui_kit/draft_scene_stable.rs · pos_lock·view_plus 와 같은 함수, 체인 공존)
//!     12-10: 훅은 밴픽 화면에 처음 들어갈 때 설치(늦게 걸어 다른 모드에 진입부를 양보) · 설정 draft.read_champions=false 면 안 건다
//!     ⚠전술 화면 시점엔 이번 세트 기록(MatchReplay)이 아직 없다(12-02 1호기 실측: 진행 중 경기 replays=[]) → 그래서 스왑 때 기억한다.
//!   · 경기 계산(실경기·화면 재생·다시보기)에서 우리 팀이 어느 쪽인지:
//!       실경기(출처 1·2·3) = 스왑 때 본 진행 중 경기 match_id 와 우리 쪽 · 다시보기(출처 4) = 세트 기록 blue/red_team_id(관리 화면에서 미리 모아 둠)
use mod_api_stable::{RecordKindV1 as R, StableClient};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
#[path = "../../ui_kit/draft_scene_stable.rs"] pub mod draft_scene;

pub const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
pub const LANE_KO: [&str; 5] = ["탑", "정글", "미드", "원딜", "서폿"];

static TABLE: Mutex<Option<BTreeMap<String, [u8; 2]>>> = Mutex::new(None);
fn key(lane: usize, champ: &str) -> String { format!("{}/{}", LANES[lane.min(4)], champ) }
fn file() -> Option<std::path::PathBuf> { crate::hooks::mod_file("spell_picks.json").map(std::path::PathBuf::from) }
fn idx(id: &str) -> Option<u8> { crate::spells::ALL.iter().position(|x| x.0 == id).map(|i| i as u8) }

fn with_table<T>(f: impl FnOnce(&mut BTreeMap<String, [u8; 2]>) -> T) -> T {
    let mut g = TABLE.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let mut m = BTreeMap::new();
        if let Some(t) = file().and_then(|p| std::fs::read_to_string(p).ok()) {
            if let Ok(serde_json::Value::Object(o)) = serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')) {
                if let Some(serde_json::Value::Object(p)) = o.get("picks") {
                    for (k, v) in p { if let Some(a) = v.as_array() { if let (Some(x), Some(y)) = (a.first().and_then(|s| s.as_str()).and_then(idx), a.get(1).and_then(|s| s.as_str()).and_then(idx)) { if x != y { m.insert(k.clone(), [x, y]); } } } }
                }
            }
        }
        crate::log(&format!("주문 표 읽음: {}개", m.len()));
        *g = Some(m);
    }
    f(g.as_mut().unwrap())
}
fn write_file(m: &BTreeMap<String, [u8; 2]>) {
    let Some(p) = file() else { return };
    let body: serde_json::Map<String, serde_json::Value> = m.iter().map(|(k, s)| (k.clone(), serde_json::json!([crate::spells::id(s[0]), crate::spells::id(s[1])]))).collect();
    let doc = serde_json::json!({ "_about": "Summoner spell table: \"position/champion\" -> two spells. Saved from the Summoner Spells button on the tactics screen. Missing combos use loadout (position defaults) in spells_config.jsonc.", "_설명": "소환사 주문 표: \"포지션/챔피언\" → 주문 두 개. 전술 화면 「소환사 주문」에서 고르면 여기에 저장된다. 없는 조합은 spells_config.jsonc 의 loadout(포지션 기본값).", "version": 1, "picks": body });
    let s = serde_json::to_string_pretty(&doc).unwrap_or_default();
    let tmp = p.with_extension("json.tmp");
    if std::fs::write(&tmp, s.as_bytes()).is_ok() { let _ = std::fs::rename(&tmp, &p); }
}

/// 포지션 기본값(설정 파일 loadout "flash+ignite")
pub fn default_for(lane: usize) -> [u8; 2] {
    let s = crate::spcfg::c().loadout.get(lane.min(4)).cloned().unwrap_or_default();
    let v: Vec<u8> = s.split('+').filter_map(|x| idx(x.trim())).collect();
    if v.len() == 2 && v[0] != v[1] { [v[0], v[1]] } else { [0, 4] }
}
/// (포지션, 챔피언) → 주문 두 개 · 두 번째 값 = 표에서 찾았나
pub fn lookup(lane: usize, champ: Option<&str>) -> ([u8; 2], bool) {
    if let Some(c) = champ.filter(|c| !c.is_empty()) { if let Some(s) = with_table(|m| m.get(&key(lane, c)).copied()) { return (s, true); } }
    (default_for(lane), false)
}
pub fn set(lane: usize, champ: &str, s: [u8; 2]) {
    with_table(|m| { m.insert(key(lane, champ), s); write_file(m); });
}
pub fn count() -> usize { with_table(|m| m.len()) }

// ── 이번 세트(스왑 단계에서 기억) ──
#[derive(Clone, Default, Debug)]
pub struct Live { pub match_id: Option<u64>, pub side: Option<u64>, pub champs: [Option<String>; 5] }
static LIVE: Mutex<Live> = Mutex::new(Live { match_id: None, side: None, champs: [None, None, None, None, None] });
pub fn live() -> Live { LIVE.lock().unwrap_or_else(|e| e.into_inner()).clone() }
/// 지금 세트에서 이 포지션의 주문(우리 팀 · 챔피언을 모르면 포지션 기본값)
pub fn current(lane: usize) -> [u8; 2] { let l = live(); lookup(lane, l.champs.get(lane).and_then(|c| c.as_deref())).0 }

static INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LAST_SIG: Mutex<String> = Mutex::new(String::new());
/// 매 프레임: 밴픽 씬이 스왑 단계면 우리 팀 포지션별 챔피언을 기억(스왑 확정까지 계속 갱신 → 마지막 값이 실제 배정)
/// 12-10: 훅 설치는 **밴픽 화면에 처음 들어갈 때**(챔피언 목록·스왑 표가 보일 때)까지 미룬다.
///   ~~세이브에 들어간 첫 프레임에 설치~~ → 그러면 늘 우리가 먼저 진입부를 차지해, 기존 훅을 보면 설치를 거부하는 다른 밴픽 모드
///   (외부 「포지션 고정 리워크」 v1.5.2 제보)가 빠졌다. 우리 쪽은 체인을 지원하니 나중에 걸어도 된다(스왑 단계는 밴픽 끝이라 놓치지 않음).
///   설정 `draft.read_champions = false` 면 아예 안 건다(주문은 포지션 기본값).
pub fn tick_swap(ctx: &StableClient<'_>) {
    if !INSTALLED.load(std::sync::atomic::Ordering::Relaxed) {
        if !crate::spcfg::c().draft_read {
            INSTALLED.store(true, std::sync::atomic::Ordering::Relaxed);
            crate::log("draft.read_champions=false — 밴픽 훅 안 검(주문 = 포지션 기본값)");
            return;
        }
        if !(ctx.ui_exists("main.champions.contents") || ctx.ui_exists("main.swap.blue_table")) { return; }
        INSTALLED.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(l) = draft_scene::install_once() { crate::log(&format!("밴픽 화면 진입 → {l}")); }
    }
    if draft_scene::INSTALL_STATE.load(std::sync::atomic::Ordering::Relaxed) != 1 { return; }
    draft_scene::tick();
    let Some(st) = draft_scene::read() else { return };
    if !st.is_swap() { return; }
    let Some(our) = ctx.player_team_id() else { return };
    let side = if st.t1_id == our as u64 { 0 } else if st.t2_id == our as u64 { 1 } else { return };
    let line = st.lineup(side as usize);
    let mut champs: [Option<String>; 5] = Default::default();
    for (p, c) in line.into_iter().enumerate().take(5) { champs[p] = c; }
    let sig = format!("{side} {:?}", champs);
    let mut g = LAST_SIG.lock().unwrap_or_else(|e| e.into_inner());
    if *g == sig { return; }
    *g = sig;
    // 진행 중인 우리 경기(running_state = "Running" · team1/team2 = 우리)
    let mid = ctx.record_ids(R::MatchNormal).into_iter().rev().find(|&id| {
        ctx.record_get_json(R::MatchNormal, id, "running_state").map_or(false, |s| s.contains("Running"))
            && [ "team1", "team2" ].iter().any(|t| ctx.record_get_json(R::MatchNormal, id, t).map_or(false, |s| s.replace(' ', "") == format!("{{\"Normal\":{our}}}")))
    }).map(|x| x as u64);
    crate::log(&format!("스왑 단계: 경기 {mid:?} 우리 쪽 {} · 챔피언 {:?}", ["파랑", "빨강"][side as usize], champs));
    *LIVE.lock().unwrap_or_else(|e| e.into_inner()) = Live { match_id: mid, side: Some(side), champs };
}

// ── 다시보기: 세트 기록(replay_id) → 우리 쪽 ──
static RSIDE: Mutex<Option<HashMap<u64, u64>>> = Mutex::new(None);
static SCAN: Mutex<(usize, Vec<usize>)> = Mutex::new((0, Vec::new()));
/// 관리 화면에서 조금씩(프레임당 40경기) 우리 경기의 세트 기록을 훑어 replay_id → 우리 쪽(0 파랑·1 빨강)을 모은다. 끝나면 600프레임마다 새 경기만 다시.
pub fn tick_replays(ctx: &StableClient<'_>, frame: u64) {
    let Some(our) = ctx.player_team_id() else { return };
    let mut sc = SCAN.lock().unwrap_or_else(|e| e.into_inner());
    if sc.1.is_empty() {
        if frame % 600 != 0 && RSIDE.lock().unwrap_or_else(|e| e.into_inner()).is_some() { return; }
        sc.1 = ctx.record_ids(R::MatchNormal); sc.0 = 0;
    }
    let end = (sc.0 + 40).min(sc.1.len());
    let mut found = Vec::new();
    for &id in &sc.1[sc.0..end] {
        let Some(reps) = ctx.record_get_json(R::MatchNormal, id, "replays") else { continue };
        if reps.len() < 3 { continue; }
        let ours = ["team1", "team2"].iter().any(|t| ctx.record_get_json(R::MatchNormal, id, t).map_or(false, |s| s.replace(' ', "") == format!("{{\"Normal\":{our}}}")));
        if !ours { continue; }
        let Ok(serde_json::Value::Array(a)) = serde_json::from_str::<serde_json::Value>(&reps) else { continue };
        for rid in a.iter().filter_map(|x| x.as_u64()) {
            if RSIDE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(false, |m| m.contains_key(&rid)) { continue; }
            let b = ctx.record_get_json(R::MatchReplay, rid as usize, "blue_team_id").and_then(|s| s.trim().parse::<u64>().ok());
            let r = ctx.record_get_json(R::MatchReplay, rid as usize, "red_team_id").and_then(|s| s.trim().parse::<u64>().ok());
            let side = if b == Some(our as u64) { 0 } else if r == Some(our as u64) { 1 } else { continue };
            found.push((rid, side));
        }
    }
    sc.0 = end;
    let done = sc.0 >= sc.1.len();
    if done { sc.1.clear(); }
    drop(sc);
    let mut g = RSIDE.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    let before = m.len();
    for (rid, side) in found { m.insert(rid, side); }
    if done && m.len() != before { crate::log(&format!("다시보기 우리 쪽 표: 세트 {}개", m.len())); }
}

/// 경기 계산에서: 이 경기(출처)의 우리 팀 쪽 — 모르면 None(그 경기는 모두 포지션 기본값)
pub fn our_side(kind: u32, match_id: u64, replay_id: u64) -> Option<u64> {
    match kind {
        4 => RSIDE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&replay_id).copied()),
        1 | 2 | 3 => { let l = live(); if l.match_id == Some(match_id) { l.side } else { None } }
        _ => None,
    }
}

// 챔피언 한국어 이름(표시용) — 모드 폴더 champ_names_ko.json(tfm2mods 루트 사본)(키 → 이름). 없으면 키 그대로
static KO: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
pub fn champ_ko(k: &str) -> String {
    KO.get_or_init(|| serde_json::from_str::<HashMap<String, String>>(include_str!("../champ_names_ko.json")).unwrap_or_default()).get(k).cloned().unwrap_or_else(|| k.to_string())
}
