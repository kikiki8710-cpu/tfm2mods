# -*- coding: utf-8 -*-
import sys
sys.stdout.reconfigure(encoding='utf-8')
D = 'F:/claude/tfm2mods/community_reaction_mod/'


def sub(p, pairs):
    b = open(D + p, 'rb').read(); crlf = b'\r\n' in b
    t = b.decode('utf-8').replace('\r\n', '\n')
    for x, y in pairs:
        assert t.count(x) == 1, (p, x[:80], t.count(x)); t = t.replace(x, y)
    open(D + p, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode('utf-8')); print('ok', p, crlf)


sub('src/export.rs', [
    ('static EXPORT_N: AtomicU64 = AtomicU64::new(0);\n', '''static EXPORT_N: AtomicU64 = AtomicU64::new(0);
/// 지난 export 때 본 MatchReplay 최대 id(+1 · 0 = 아직 없음) — 줄어들면 다른 세이브/이전 시점이다.
static LAST_REP_MAX: AtomicU64 = AtomicU64::new(0);

/// ★2026-11-25: 세이브가 바뀌면 저장해 둔 기록을 전부 비운다. 끝난 매치(End)·리플레이는 영구 캐시라, 안 비우면 같은 실행에서
///   다른 세이브·이전 시점을 불러왔을 때 옛 경기에 멈춘다(1호기 재현). 호출 = 서버 시작(`on_server_start`) + export 안의 안전망.
pub fn reset(reason: &str) {
    *MATCHES.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *REPLAYS.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *COMPS_FINAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
    LAST_SEQ.store(0, Ordering::Relaxed);
    LAST_REP_MAX.store(0, Ordering::Relaxed);
    DIRTY.store(true, Ordering::Relaxed);
    hl::reset();
    crate::log(&format!("[export] 기록 초기화: {}", reason));
}
/// 리플레이 id 는 늘기만 한다 → 최대 id 가 줄었으면 다른 세이브.
fn save_changed(prev_max1: u64, now_max1: u64) -> bool { prev_max1 > now_max1 }

/// ★2026-11-25: 시리즈 종료 = 매치 기록의 End. 승수로 세면 안 된다 — 게임은 세트 결과를 **관전을 시작할 때** replays 에 넣으므로
///   마지막 세트를 보기도 전에(하이라이트가 들어오기 8~14초 전에) 완료가 돼 갤러리가 앞 세트 하이라이트만으로 반응을 만든다(1호기 재현).
///   매치 기록을 못 찾은 폴백(None)에서만 승수를 쓴다.
fn series_finished(our_match: Option<&MatchRec>, wins: i64, need_win: i64) -> bool {
    match our_match { Some(m) => m.ended, None => wins >= need_win }
}
/// 최신 리플레이를 품은 매치 — 우리 팀 슬롯인 매치를 먼저, 없으면 아무 매치(id 순으로 고정 · HashMap 순서에 안 맡긴다).
fn pick_match(matches: &HashMap<usize, MatchRec>, replay_id: usize, our: usize) -> Option<MatchRec> {
    let mut v: Vec<&MatchRec> = matches.values().filter(|m| m.replays.contains(&replay_id)).collect();
    v.sort_by_key(|m| (!(slot_team(&m.team1) == Some(our) || slot_team(&m.team2) == Some(our)), m.id));
    v.first().map(|m| (*m).clone())
}
'''),
    ('''    hl::flush_idle();
    let db = Db {''', '''    let rep_max1 = ctx.record_ids(RecordKindV1::MatchReplay).into_iter().max().map(|m| m as u64 + 1).unwrap_or(0);
    if save_changed(LAST_REP_MAX.load(Ordering::Relaxed), rep_max1) { reset("리플레이 최대 id 감소"); }
    LAST_REP_MAX.store(rep_max1, Ordering::Relaxed);
    hl::flush_idle();
    let db = Db {'''),
    ('let mut our_match: Option<MatchRec> = matches.values().find(|m| m.replays.contains(&latest.id)).cloned();', 'let mut our_match: Option<MatchRec> = pick_match(&matches, latest.id, our);'),
    ('''    // 시리즈 종료 = 팀 id 기준 승수(EXPORT_FORMAT §5 함정)
''', '''    // 시리즈 종료 = 매치 End(series_finished 주석). 승수는 팀 id 기준(EXPORT_FORMAT §5 함정) — 매치 기록이 없을 때만 쓴다
'''),
    ('    let finished = wa.max(wb) >= need_win;\n', '    let finished = series_finished(our_match.as_ref(), wa.max(wb), need_win);\n'),
    ('''    impl MatchRec { fn day(''', '''    /// 세트 승수가 다 찼어도 매치가 Running 이면 미완료(마지막 세트 관전 중) · End 면 완료 · 기록이 없으면 승수.
    #[test]
    fn series_finished_follows_match_end() {
        let m = |st: Value, reps: Value| parse_match(59, RecordKindV1::Match, &json!({"need_win": 2, "team1": {"Normal": 4}, "team2": {"Normal": 0}, "running_state": st, "replays": reps, "date": "2026-03-15"}), &HashSet::new());
        let running = m(json!("Running"), json!([1564, 1565]));
        let end = m(json!({"End": {"loser": 0, "team1_score": 2, "team2_score": 0, "winner": 4}}), json!([1564, 1565]));
        assert!(!series_finished(Some(&running), 2, 2));
        assert!(series_finished(Some(&end), 2, 2));
        assert!(series_finished(None, 2, 2) && !series_finished(None, 1, 2));
    }
    #[test]
    fn pick_match_prefers_our_team_and_save_change() {
        let m = |id: usize, t1: usize, t2: usize| parse_match(id, RecordKindV1::Match, &json!({"need_win": 2, "team1": {"Normal": t1}, "team2": {"Normal": t2}, "running_state": "Running", "replays": [1450, 1451]}), &HashSet::new());
        let mut h = HashMap::new();
        for x in [m(3, 8, 9), m(1125, 20, 21), m(53, 4, 0)] { h.insert(x.id, x); }
        assert_eq!(pick_match(&h, 1451, 0).map(|m| m.id), Some(53));
        assert_eq!(pick_match(&h, 1451, 77).map(|m| m.id), Some(3));
        assert!(pick_match(&h, 9, 0).is_none());
        assert!(save_changed(1452, 1239) && !save_changed(1239, 1452) && !save_changed(0, 5) && !save_changed(7, 7));
    }
    impl MatchRec { fn day('''),
])
sub('src/hl.rs', [('''/// export 직전 호출: 5초 이상''', '''/// 세이브가 바뀔 때: 모은 하이라이트를 버린다(매치 id·세트 번호가 같은 옛 경기 블록이 남으면 새 경기 것이 「기존 유지」로 버려진다).
pub fn reset() {
    *RAW.lock().unwrap_or_else(|e| e.into_inner()) = None;
    BLOCKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// export 직전 호출: 5초 이상''')])
sub('src/lib.rs', [
    ('''impl StableServerExtension for Srv {
''', '''impl StableServerExtension for Srv {
    /// 세이브 로드·새 게임마다 서버가 새로 선다 → 앞 세이브에서 모은 기록을 비운다(export::reset 주석).
    fn on_server_start(&self, _ctx: &mut StableServerCtx<'_>) {
        let _ = std::panic::catch_unwind(|| export::reset("서버 시작"));
        LAST_OPP.store(-1, Ordering::Relaxed);
    }
'''),
    ('community_reaction_mod (stable 0.6.0)', 'community_reaction_mod (stable 0.6.1)'),
])
sub('Cargo.toml', [('version = "0.6.0"', 'version = "0.6.1"')])
sub('mod.mod_info', [('"version": "0.6.0"', '"version": "0.6.1"'), ('"last_updated": "2026-09-17"', '"last_updated": "2026-11-26"')])
