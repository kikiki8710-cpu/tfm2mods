//! ui_popup — 환경설정 게임플레이 탭 '포지션 제한' 행 + 설정 팝업 (stable: 스폰 API + 경로 기반 조작).
//! · 행 = `<contents>.pos_lock_row`(옵션 화면 `contents` 끝에 스폰) — 게임플레이 탭 행(`always_delegate_to_staff`) 가시성을 따라감.
//! · 팝업 = 옵션 화면 루트(contents 의 조부모)에 `pos_lock_popup` 스폰(z 2000). 셀 120개 = 클래식 .ui 그대로.
//! · 아이콘 = `ui_set_champion_icon`(공식 렌더 — 클래식 icon_data.rs 번들 UV 로더 불요).
//! · 클래스 필터 = 드롭다운 대신 선택탭 6개(stable 엔 드롭다운 옵션 주입 API 없음).
//! · 클릭 = 경로에 1회 등록(영구) — 팝업이 재스폰돼도 같은 경로면 유지.
use crate::{config, dd, i18n, uk};
use mod_api_stable::StableClient;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

const ROW_UI: &str = include_str!("../assets/pos_lock_row.ui");
const POPUP_UI: &str = include_str!("../assets/pos_lock_popup.ui");
pub const NCELLS: usize = 300; // ★2026-10-01: ~~120~~ — 챔피언(모드 포함) 120명 초과 시 뒤쪽이 안 보이던 상한 상향. .ui 의 cell0~cell299 와 개수 일치 필수
const TAB_IDS: [&str; 5] = ["tab_top", "tab_jungle", "tab_mid", "tab_bottom", "tab_support"];
/// 인덱스 k(≥1) ↔ ChampionCategoryV1 코드 k-1. ★0.7.3(ABI 11): `class_tank` = 코드 5(Tank) 추가.
const CLASS_IDS: [&str; 7] = ["class_all", "class_melee", "class_range", "class_magician", "class_util", "class_assassin", "class_tank"];
/// 클래스 전체 선택 버튼 cb0~cb5 ↔ 로스터 cats 코드(0 전사 1 원거리 2 마법사 3 전투보조 4 암살자 5 탱커). 유저 지정 순서 + 탱커는 빈 6번째 칸(0.7.3).
const CLASS_BTNS: [u8; 6] = [0, 1, 2, 4, 3, 5];
const CLASS_BTN_KEYS: [&str; 6] = ["class_melee", "class_range", "class_magician", "class_assassin", "class_util", "class_tank"];
const GAMEPLAY_ROW: &str = "difficulty"; // ★0.6.0: 게임플레이 탭에서 always_delegate_to_staff 행이 사라짐(09-17 실측) → 같은 탭의 난이도 행을 가시성 앵커로

static POPUP_OPEN: AtomicBool = AtomicBool::new(false);
static DD_OPEN: AtomicBool = AtomicBool::new(false);
static TAB_PAINT: Mutex<Option<std::collections::HashMap<String, bool>>> = Mutex::new(None);
/// 탭 버튼 선택색 직접 칠하기(값이 바뀔 때만 set_properties).
fn paint_tab(ctx: &mut StableClient<'_>, path: &str, on: bool) {
    { let mut g = TAB_PAINT.lock().unwrap_or_else(|e| e.into_inner()); let m = g.get_or_insert_with(std::collections::HashMap::new); if m.get(path) == Some(&on) { return; } m.insert(path.to_string(), on); }
    let css = if on { "btn: { color: #ecfbf8ff; back_color: #ecfbf8ff; } text: { color: #161721ff; } hover: { btn: { color: #ffffffff; back_color: #ffffffff; } text: { color: #161721ff; } }" } else { "btn: { color: #6f7788ff; back_color: #20232dff; } text: { color: #d7dbe4ff; } hover: { btn: { color: #dfe5efff; back_color: #2a2f3cff; } text: { color: #ffffffff; } }" };
    ctx.ui_set_properties(path, css);
}
static ROW_DIAG: AtomicBool = AtomicBool::new(false);
static RESPAWN_TRIES: AtomicUsize = AtomicUsize::new(0);
static SEL_POS: AtomicUsize = AtomicUsize::new(0);
static CLASS_SEL: AtomicUsize = AtomicUsize::new(0);
static SEARCH_CLEAR: AtomicBool = AtomicBool::new(false);
/// ⚠(09-28) 다시 여는 '규칙 보기' 버튼은 창 루트·`:empty`·`:color` 패널 어디에 둬도 클릭 콜백이 한 번도 안 불렸다(등록 실패 로그 없음 · 원인 미규명) →
///   요청 범위(기본 켜짐 + '설명 닫기')만 구현: 규칙 칸 안의 '설명 닫기'(동작 확인). 다시 보려면 창을 다시 열면 기본으로 켜짐.
/// ★09-28 유저 요청: 규칙 칸은 창을 열 때마다 기본으로 켜짐 · '설명 닫기'로 닫으면 그리드가 7열로 넓어짐 · 닫힌 동안 우상단 '규칙 보기'로 다시 열기.
static RULES_SHOWN: AtomicBool = AtomicBool::new(true);
static WAS_OPEN: AtomicBool = AtomicBool::new(false);
static LAYOUT_SHOWN: Mutex<Option<bool>> = Mutex::new(None);
/// 그리드 열 수(규칙 칸 켜짐 4열 / 닫힘 7열)
fn grid_cols() -> usize { if RULES_SHOWN.load(Ordering::Relaxed) { 4 } else { 7 } }

static GRID_SIG: AtomicU64 = AtomicU64::new(u64::MAX);
static SEARCH_TXT: Mutex<String> = Mutex::new(String::new());
static VISIBLE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static REGISTERED: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static POPUP_PATH: Mutex<Option<String>> = Mutex::new(None);
pub static CNT_ROW_CLICK: AtomicU64 = AtomicU64::new(0);

/// 클릭 등록 — ★09-18: 스폰마다 재등록(재로드로 등록이 사라지는 경우 대응) + 같은 프레임 중복 발화 무시.
fn reg(ctx: &mut StableClient<'_>, path: &str, f: impl Fn() + Send + Sync + 'static) {
    let key = path.to_string();
    let ok = ctx.ui_register_click(path, "", move |_| {
        let fr = crate::FRAME.load(Ordering::Relaxed);
        { let mut g = FIRED.lock().unwrap_or_else(|e| e.into_inner()); let m = g.get_or_insert_with(std::collections::HashMap::new); if m.get(&key) == Some(&fr) { return; } m.insert(key.clone(), fr); }
        f()
    });
    if !ok { config::dlog(&format!("클릭 등록 실패 {}", path)); }
}
static FIRED: Mutex<Option<std::collections::HashMap<String, u64>>> = Mutex::new(None);

/// ★v0.7.13: 옵션 화면을 벗어나면 창이 닫힌 것 — 편집 사본도 버린다(확인 없이 나간 편집은 반영 안 함).
pub fn hidden() { POPUP_OPEN.store(false, Ordering::Relaxed); DD_OPEN.store(false, Ordering::Relaxed); if config::edit_active() { config::edit_discard(); } }
/// 세이브 밖으로 나가면 클릭 등록이 사라진다(09-18 실측) → 등록 기억·경로 캐시 초기화.
pub fn reset_registrations() { if config::edit_active() { config::edit_discard(); } *REGISTERED.lock().unwrap_or_else(|e| e.into_inner()) = None; *POPUP_PATH.lock().unwrap_or_else(|e| e.into_inner()) = None; }
pub fn is_open() -> bool { POPUP_OPEN.load(Ordering::Relaxed) }

/// 매 프레임(옵션 화면 contents 경로가 있을 때).
pub fn tick(ctx: &mut StableClient<'_>, contents: &str) {
    // ── 행 스폰/가시성
    let row = format!("{}.pos_lock_row", contents);
    // ★09-17(유저 제보): 설정창이 열린 채 설정을 바꾸면 contents 재구성으로 행이 빠짐 → 60프레임마다 자식 목록 대조, 없으면 재스폰.
    let f = crate::FRAME.load(Ordering::Relaxed);
    if f % 60 == 0 && ctx.ui_exists(&row) && !ctx.ui_child_names(contents).iter().any(|c| c == "pos_lock_row") {
        config::dlog("행이 contents 에서 떨어짐(옵션 재구성) — 재스폰");
        ctx.ui_remove_node(&row);
    }
    if !ctx.ui_exists(&row) {
        let ok = ctx.ui_spawn_source(contents, ROW_UI);
        config::dlog(&format!("행 스폰 {} ok={}", row, ok));
        if !ok { return; }
        // ★09-17 근본원인(유저 제보 "다시 열면 없음"): uk 속성 캐시(경로|키)에 이전 인스턴스의 visible=true 가 남아
        //   새 행(visible:false)에 set 을 건너뜀 → 스폰마다 캐시 초기화.
        uk::index_clear();
        let btn = format!("{}.pos_lock_configure", row);
        reg(ctx, &btn, || {
            CNT_ROW_CLICK.fetch_add(1, Ordering::Relaxed);
            config::edit_begin(); // ★v0.7.13: 창 안의 편집은 이 사본에만 — 「확인」때 한 번에 반영
            POPUP_OPEN.store(true, Ordering::Relaxed);
            GRID_SIG.store(u64::MAX, Ordering::Relaxed);
            i18n::poll_now();
            crate::ROSTER_DIRTY.store(true, Ordering::Relaxed);
            config::dlog("포지션 제한 버튼 클릭됨");
        });
    }
    let gp_vis = ctx.ui_visible(&format!("{}.{}", contents, GAMEPLAY_ROW)).unwrap_or(false);
    // 가시성은 실제 노드 상태를 읽어 다르면 직접 set(캐시 무관 — 새 인스턴스에도 확실히 적용).
    if ctx.ui_visible(&row) != Some(gp_vis) { ctx.ui_set_visible(&row, gp_vis); }
    // ★09-17 진단+자가복구(유저 제보 "설정창 다시 열면 행 없음"): 120프레임마다 rect 로그, 앵커 배치됐는데 행 rect 0 이면 재스폰(최대 3회).
    if f % 120 == 0 {
        let rr = ctx.ui_node_rect(&row); let ar = ctx.ui_node_rect(&format!("{}.{}", contents, GAMEPLAY_ROW));
        config::dlog(&format!("행 진단: gp_vis={} row_vis={:?} row_rect={:?} anchor_rect={:?} kids_tail={:?}", gp_vis, ctx.ui_visible(&row), rr, ar, ctx.ui_child_names(contents).iter().rev().take(4).collect::<Vec<_>>()));
        let anchor_laid = ar.map(|r| r.2 > 0.0).unwrap_or(false);
        let row_zero = rr.map(|r| r.2 == 0.0 && r.3 == 0.0).unwrap_or(true);
        if gp_vis && anchor_laid && row_zero && RESPAWN_TRIES.fetch_add(1, Ordering::Relaxed) < 3 {
            config::dlog("행 미배치 — 제거 후 재스폰");
            ctx.ui_remove_node(&row);
            return;
        }
    }
    // ★0.6.0 진단(1회): 앵커 행 rect / 스폰된 행 rect — 겹침·배치 확인용
    if gp_vis && !ROW_DIAG.swap(true, Ordering::Relaxed) {
        let a = ctx.ui_node_rect(&format!("{}.{}", contents, GAMEPLAY_ROW)); let r = ctx.ui_node_rect(&row); let d = ctx.ui_node_rect(&format!("{}.current_database_edit", contents));
        config::dlog(&format!("행 배치 진단: anchor({})={:?} row={:?} dbedit={:?} contents_kids={:?}", GAMEPLAY_ROW, a, r, d, ctx.ui_child_names(contents)));
    }
    // ── 팝업 스폰(옵션 루트 = contents 의 조부모)
    let root = match contents.rfind('.') { Some(i) => { let p = &contents[..i]; match p.rfind('.') { Some(j) => p[..j].to_string(), None => p.to_string() } } None => String::new() };
    let pop = if root.is_empty() { "pos_lock_popup".to_string() } else { format!("{}.pos_lock_popup", root) };
    if !ctx.ui_exists(&pop) {
        if !POPUP_OPEN.load(Ordering::Relaxed) { return; } // 열 때만 스폰(시작 로딩 경합 회피)
        let ok = ctx.ui_spawn_source(&root, &popup_source());
        config::dlog(&format!("팝업 스폰 {} ok={}", pop, ok));
        if !ok || !ctx.ui_exists(&pop) { POPUP_OPEN.store(false, Ordering::Relaxed); config::edit_discard(); return; }
        uk::index_clear();
        GRID_SIG.store(u64::MAX, Ordering::Relaxed);
        *TAB_PAINT.lock().unwrap_or_else(|e| e.into_inner()) = None; DD_OPEN.store(false, Ordering::Relaxed);
        dd::reset_cache();
        register_popup_clicks(ctx, &pop);
    }
    *POPUP_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(pop.clone());
    // ★v0.7.13(1호기 12-10 실측): ESC 로 옵션 창을 닫아도 노드는 남아(option_contents·ui_exists 그대로) 팝업이 「열린 채」 숨고,
    //   옵션을 다시 열면 같은 편집 사본으로 다시 보였다(v0.7.12 도 팝업이 남던 기존 동작 — 그땐 편집이 이미 반영돼 티가 안 났다).
    //   ⟹ contents 의 조상 중 하나라도 visible=false 면 옵션이 닫힌 것 → 팝업을 닫고 사본을 버린다(= 취소).
    if options_closed(ctx, contents) && POPUP_OPEN.swap(false, Ordering::Relaxed) {
        config::edit_discard();
        config::slog("옵션 창 닫힘: 편집 사본 버림");
    }
    let open = POPUP_OPEN.load(Ordering::Relaxed);
    uk::set_props_if_changed(ctx, &pop, "visible", if open { "true" } else { "false" });
    if !open { WAS_OPEN.store(false, Ordering::Relaxed); if config::edit_active() { config::edit_discard(); } return; }
    // 창을 새로 열 때마다 규칙 칸 켜진 상태로 시작
    if !WAS_OPEN.swap(true, Ordering::Relaxed) { RULES_SHOWN.store(true, Ordering::Relaxed); *LAYOUT_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = None; GRID_SIG.store(u64::MAX, Ordering::Relaxed); }
    // 규칙 칸 켜짐/닫힘 → 그리드 폭(4열 653px / 7열 1154px) · 버튼 가시성
    {
        let shown = RULES_SHOWN.load(Ordering::Relaxed);
        let mut g = LAYOUT_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if *g != Some(shown) {
            *g = Some(shown);
            let (lw, sw, cw) = if shown { (706, 674, 653) } else { (1207, 1175, 1154) };
            ctx.ui_set_properties(&format!("{}.left", pop), &format!("width: {}px;", lw));
            ctx.ui_set_properties(&format!("{}.left.scroll", pop), &format!("width: {}px;", sw));
            ctx.ui_set_properties(&format!("{}.left.scroll.contents", pop), &format!("width: {}px;", cw));
            ctx.ui_set_properties(&format!("{}.rules_col", pop), &format!("visible: {};", shown));
            GRID_SIG.store(u64::MAX, Ordering::Relaxed);
        }
    }
    // ── 필터 위젯
    if SEARCH_CLEAR.swap(false, Ordering::Relaxed) { ctx.ui_set_text_edit_text(&format!("{}.filter_bar.champ_search", pop), ""); }
    let cur = ctx.ui_text_edit_text(&format!("{}.filter_bar.champ_search", pop)).unwrap_or_default().trim().to_lowercase();
    { let mut g = SEARCH_TXT.lock().unwrap_or_else(|e| e.into_inner()); if *g != cur { *g = cur; GRID_SIG.store(u64::MAX, Ordering::Relaxed); } }
    fill_grid(ctx, &pop);
}

static VIS_SIG: Mutex<String> = Mutex::new(String::new());
/// 옵션 창이 닫혔나 — `contents` 와 그 조상(점 경로 접두) 중 visible=false 가 있으면 true. 조상 가시성이 바뀔 때만 진단 1줄.
fn options_closed(ctx: &StableClient<'_>, contents: &str) -> bool {
    let mut closed = false;
    let mut sig = String::new();
    let mut end = 0usize;
    loop {
        let next = contents[end..].find('.').map(|i| end + i);
        let p = match next { Some(i) => &contents[..i], None => contents };
        let v = ctx.ui_visible(p);
        if v == Some(false) { closed = true; }
        sig.push_str(match v { Some(true) => "1", Some(false) => "0", None => "?" });
        match next { Some(i) => end = i + 1, None => break }
    }
    let mut g = VIS_SIG.lock().unwrap_or_else(|e| e.into_inner());
    if *g != sig { config::dlog(&format!("옵션 조상 가시성 {} → {} ({}) closed={}", g, sig, contents, closed)); *g = sig; }
    closed
}

fn register_popup_clicks(ctx: &mut StableClient<'_>, pop: &str) {
    // ★v0.7.13: 취소·X = 편집 사본을 버린다(확정 설정은 창을 열기 전 그대로).
    let close = || { POPUP_OPEN.store(false, Ordering::Relaxed); config::edit_discard(); config::slog("취소: 편집 사본 버림"); };
    reg(ctx, &format!("{}.close", pop), close);
    reg(ctx, &format!("{}.cancel", pop), close);
    // ★09-28 '규칙 설명 켜기/끄기' — 코드가 이 버튼에 ui_set_properties 를 절대 걸지 않는다(걸었던 7가지 시도는 전부 클릭 무반응). 글자 고정·토글.
    reg(ctx, &format!("{}.filter_bar.rules_switch", pop), || { let was = RULES_SHOWN.fetch_xor(true, Ordering::Relaxed); GRID_SIG.store(u64::MAX, Ordering::Relaxed); config::dlog(&format!("rules_switch 클릭: {} → {}", was, !was)); });
    reg(ctx, &format!("{}.rules_col.rules_close", pop), || { RULES_SHOWN.store(false, Ordering::Relaxed); GRID_SIG.store(u64::MAX, Ordering::Relaxed); });
    reg(ctx, &format!("{}.ok", pop), || {
        let body = config::edit_commit(); // ★v0.7.13: 사본 → 확정 설정 한 번에 반영 + 세이브 본문
        *crate::PENDING_SAVE.lock().unwrap_or_else(|e| e.into_inner()) = Some(body.clone());
        POPUP_OPEN.store(false, Ordering::Relaxed);
        config::slog(&format!("확인: {}B 기록 대기 (이 세이브)", body.len()));
    });
    for (i, t) in TAB_IDS.iter().enumerate() { reg(ctx, &format!("{}.pos_tabs.{}", pop, t), move || { SEL_POS.store(i, Ordering::Relaxed); GRID_SIG.store(u64::MAX, Ordering::Relaxed); }); }
    // ★09-18: 클래스 필터 = 풀다운(버튼 class_dd + 목록 패널 class_list, 루트 마지막 자식) — stable 엔 드롭다운 항목 주입이 없다.
    reg(ctx, &format!("{}.filter_bar.class_dd", pop), || { DD_OPEN.fetch_xor(true, Ordering::Relaxed); GRID_SIG.store(u64::MAX, Ordering::Relaxed); });
    for (i, t) in CLASS_IDS.iter().enumerate() { reg(ctx, &format!("{}.class_list.{}", pop, t), move || { CLASS_SEL.store(i, Ordering::Relaxed); DD_OPEN.store(false, Ordering::Relaxed); GRID_SIG.store(u64::MAX, Ordering::Relaxed); }); }
    reg(ctx, &format!("{}.filter_bar.search_clear", pop), || SEARCH_CLEAR.store(true, Ordering::Relaxed));
    reg(ctx, &format!("{}.right.clear_pos", pop), || config::clear_pos(SEL_POS.load(Ordering::Relaxed)));
    // ★09-28: 클래스별 전체 선택(현재 포지션 · 다시 누르면 해제). 버튼 순서 = 전사·원거리·마법사·암살자·전투보조.
    for (k, cat) in CLASS_BTNS.iter().enumerate() {
        let cat = *cat;
        reg(ctx, &format!("{}.right.class_btns.cb{}", pop, k), move || {
            if let Some(r) = crate::roster() {
                let ids: Vec<String> = r.ids.iter().filter(|id| r.cats.get(*id).copied() == Some(cat)).cloned().collect();
                config::toggle_many(SEL_POS.load(Ordering::Relaxed), &ids);
            }
        });
    }
    reg(ctx, &format!("{}.right.select_all_pos", pop), || { if let Some(r) = crate::roster() { config::set_pos(SEL_POS.load(Ordering::Relaxed), r.ids.clone()); } });
    for k in 0..NCELLS {
        reg(ctx, &format!("{}.left.scroll.contents.cell{}", pop, k), move || {
            let v = VISIBLE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(c) = v.get(k) { config::toggle(SEL_POS.load(Ordering::Relaxed), c); }
        });
    }
}

fn set_label(ctx: &mut StableClient<'_>, path: &str, s: &str) { if ctx.ui_text(path).as_deref() != Some(s) { ctx.ui_set_text(path, s); } }

/// 팝업 .ui 의 `<<CLASS_DD>>`/`<<CLASS_LIST>>` 를 게임 dropdown 규격 소스로 치환(단일 정본 = ui_kit\dropdown_stable).
fn popup_source() -> String {
    let items: Vec<(&str, String)> = CLASS_IDS.iter().map(|k| (*k, format!("#asset/base/text/ui?pos_lock.{}", k))).collect();
    let items_ref: Vec<(&str, &str)> = items.iter().map(|(a, b)| (*a, b.as_str())).collect();
    POPUP_UI.replace("<<CLASS_DD>>", &dd::button_source("class_dd", 0, 0, 150, 40, "#asset/base/text/ui?pos_lock.class_all", 16))
        .replace("<<CLASS_LIST>>", &dd::list_source("class_list", 802, 81 + 40 + dd::LIST_GAP as i32, 150, 40, 16, &items_ref))
}

fn fill_grid(ctx: &mut StableClient<'_>, pop: &str) {
    let pos = SEL_POS.load(Ordering::Relaxed);
    let ver = config::view_version(); // ★v0.7.13: 편집 사본 변경도 다시 그린다
    let Some(r) = crate::roster() else { return };
    let class_sel = CLASS_SEL.load(Ordering::Relaxed);
    // ★09-18 v2(매프레임 — sig 조기반환 전): 게임 dropdown 규격 재현(공용 ui_kit\dropdown_stable) — 바깥 클릭 닫힘·hover·체크.
    let edge = dd::click_edge();
    dd::tick(ctx, &format!("{}.filter_bar.class_dd", pop), &format!("{}.class_list", pop), &CLASS_IDS, &DD_OPEN, class_sel, &format!("#asset/base/text/ui?pos_lock.{}", CLASS_IDS[class_sel]), edge);
    let search = SEARCH_TXT.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let champs: Vec<String> = r.sorted.iter().filter(|id| {
        if class_sel > 0 { if r.cats.get(*id).copied() != Some((class_sel - 1) as u8) { return false; } }
        if !search.is_empty() { let n = r.names.get(*id).cloned().unwrap_or_default().to_lowercase(); if !n.contains(&search) && !id.contains(&search) { return false; } }
        true
    }).cloned().collect();
    let (style, ban_opt) = config::cur_rule();
    let ban_count = ban_opt.unwrap_or(0);
    let sig = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (pos, ver, &champs, class_sel, &search, style, ban_opt, r.sig, i18n::current_lang(), DD_OPEN.load(Ordering::Relaxed)).hash(&mut h);
        h.finish()
    };
    if GRID_SIG.swap(sig, Ordering::Relaxed) == sig { return; }
    *VISIBLE.lock().unwrap_or_else(|e| e.into_inner()) = champs.clone();
    // ★09-18: color_selectable 의 selected 는 0.6.0 stable 로 못 쓴다(state json = {}) → 버튼 탭에 색을 직접 칠한다.
    for (i, t) in TAB_IDS.iter().enumerate() { paint_tab(ctx, &format!("{}.pos_tabs.{}", pop, t), i == pos); }
    // ── 우측 요약 라벨(클래식 fill_grid 그대로)
    let cnt = config::pos_count(pos);
    let (_pool1, base_need, worst_bits, worst_have, worst_need) = config::pos_safety(pos);

    let worst_label: String = (0..5).filter(|q| worst_bits & (1 << q) != 0).map(i18n::pos_name).collect::<Vec<_>>().join("/");
    let right = format!("{}.right", pop);
    set_label(ctx, &format!("{}.summary", right), &if cnt == 0 { i18n::trf("summary_fmt", &[("pos", &i18n::pos_name(pos))]) } else { i18n::trf("summary_cnt", &[("pos", &i18n::pos_name(pos)), ("n", &cnt.to_string())]) });
    let rule_name = i18n::tr(match style { 2 => "rule_fearless_hard", 1 => "rule_fearless", _ => "rule_classic" });
    set_label(ctx, &format!("{}.rule_label", right), &if ban_opt.is_none() { i18n::trf("rule_ban_reading", &[("name", &rule_name)]) } else { i18n::trf("rule_ban", &[("name", &rule_name), ("n", &ban_count.to_string()), ("base", &config::min_required(style, ban_count).to_string())]) });
    // ★09-28 유저 요청 "인원제한 부분 알기 편하게": ~~최소 선택 수/현재 선택 수/다른 포지션 경고 문장 3줄~~ →
    //   포지션 5줄 현황판(이름 · 막대 · 현재/필요). 초록 = 제한 적용 / 빨강 = 부족(제한 없음 취급) / 회색 = 지정 0 또는 밴 수 미확인.
    //   값 = 판정 풀(지정 + 미지정 · pos_safety 단일 포지션값). 겹침 부분집합이 원인이면 그 부분집합의 have/need 를 쓰고 " · 겹침 탑/정글" 을 붙인다.
    {
        const GREEN: &str = "#37d5b3ff"; const RED: &str = "#ff4a4aff"; const GRAY: &str = "#6b6f82ff"; const BAR_W: f32 = 170.0;
        let board = format!("{}.board", right);
        // ★09-28 유저 요청: "처음에 56개 부족이라 떠서 56개 골라야 하는 줄 안다 — 하드·밴5 기준 20개인 걸 알게" →
        //   룰 줄에 기본 최소를 쓰고, 필요치가 기본보다 큰 줄이 있으면 그 이유(비운 포지션·겹침 → 다른 라인 유출)를 한 줄로.
        let base = if ban_opt.is_some() { config::min_required(style, ban_count) } else { usize::MAX };
        let mut over_base = false;
        for p in 0..5 {
            let row = format!("{}.row{}", board, p);
            set_label(ctx, &format!("{}.name", row), &i18n::pos_name(p));
            uk::set_props_if_changed(ctx, &format!("{}.name", row), "color", if p == pos { GREEN } else { "#ffffffff" });
            let cnt_p = config::pos_count(p);
            let (pool1, need1, wbits, whave, wneed) = config::pos_safety(p);
            let active = config::pos_active_of(p);
            let own = active || wbits == (1u8 << p);
            let _ = pool1;
            // 현재값 = 아래 경고 문장과 같은 `pos_pool`(09-28 실측: pos_safety 단일값 20 vs pos_pool 19 로 1 어긋나 보였다)
            let (have, need) = if own { (config::pos_pool(p), need1) } else { (whave, wneed) };
            let tail = if own { String::new() } else {
                let lines: String = (0..5).filter(|q| wbits & (1 << q) != 0).map(i18n::pos_name).collect::<Vec<_>>().join("/");
                i18n::trf("row_tail_shared", &[("lines", &lines)])
            };
            let (txt, color, ratio) = if cnt_p == 0 { (i18n::tr("row_free"), GRAY, 0.0f32) }
                else if ban_opt.is_none() { (i18n::trf("row_unknown", &[("have", &have.to_string())]), GRAY, 0.0) }
                else if active { (i18n::trf("row_ok", &[("have", &have.to_string()), ("need", &need.to_string()), ("tail", "")]), GREEN, 1.0) }
                else { (i18n::trf("row_short", &[("have", &have.to_string()), ("need", &need.to_string()), ("more", &config::adds_needed(p).unwrap_or(need.saturating_sub(have)).to_string()), ("tail", &tail)]), RED, if need == 0 { 0.0 } else { (have as f32 / need as f32).min(1.0) }) };
            if cnt_p > 0 && ban_opt.is_some() && need > base { over_base = true; }
            set_label(ctx, &format!("{}.val", row), &txt);
            uk::set_props_if_changed(ctx, &format!("{}.val", row), "color", color);
            uk::set_props_if_changed(ctx, &format!("{}.bar", row), "color", color);
            uk::set_props_if_changed(ctx, &format!("{}.bar", row), "width", &format!("{}px", (BAR_W * ratio).round() as i32));
        }
        let _ = over_base;
        // ★09-28 유저 요청: 현재 탭 포지션의 필요치 계산식(기본 + 다른 라인으로 빠질 수 있는 몫)을 3줄로.
        let note = if config::pos_count(pos) == 0 { String::new() } else if let Some(nb) = config::need_breakdown(pos) {
            let extra = nb.need - nb.base;
            let lanes = if nb.lanes.is_empty() { i18n::tr("need_lanes_none") } else {
                i18n::trf("need_lanes", &[("list", &nb.lanes.iter().map(|&(q, n, fr)| i18n::trf(if fr { "lane_free" } else { "lane_ov" }, &[("pos", &i18n::pos_name(q)), ("n", &n.to_string())])).collect::<Vec<_>>().join(" · "))])
            };
            format!("{}\n{}\n{}",
                i18n::trf("need_calc", &[("need", &nb.need.to_string()), ("base", &nb.base.to_string()), ("extra", &extra.to_string())]),
                i18n::trf("need_pool", &[("only", &nb.only.to_string()), ("ov", &nb.overlap.to_string()), ("un", &nb.anywhere.to_string())]),
                lanes)
        } else { String::new() };
        set_label(ctx, &format!("{}.base_note", right), &note);
    }
    {
        let live = config::pos_pool(pos);
        let active = config::pos_active_of(pos);
        let s = if ban_opt.is_none() { i18n::tr("warn_ban_unknown") }
            else if cnt == 0 { String::new() }
            else if !active {
                let stale = config::pos_stale(pos);
                let tail = if stale > 0 { i18n::trf("warn_min_tail_stale", &[("n", &stale.to_string())]) } else { String::new() };
                if worst_bits != (1u8 << pos) || live >= base_need {
                    i18n::trf("warn_subset", &[("lines", &worst_label), ("have", &worst_have.to_string()), ("need", &worst_need.to_string()), ("more", &config::adds_needed(pos).unwrap_or(worst_need.saturating_sub(worst_have)).to_string())])
                } else {
                    i18n::trf("warn_min", &[("need", &base_need.to_string()), ("pool", &live.to_string()), ("more", &config::adds_needed(pos).unwrap_or(base_need.saturating_sub(live)).to_string()), ("tail", &tail)])
                }
            } else { String::new() }; // ★09-28: 적용 중(초록)은 현황판 줄이 이미 말하므로 문장 생략 — 문제가 있을 때만 설명
        let p = format!("{}.warning_min", right);
        set_label(ctx, &p, &s);
        uk::set_props_if_changed(ctx, &p, "color", "#ff4a4aff");
    }
    // ── ★09-28 클래스 전체 선택 버튼 라벨 = "전사 8/15"(현재 포지션에서 켠 수 / 그 클래스 전체) · 전부 켜졌으면 초록
    for (k, cat) in CLASS_BTNS.iter().enumerate() {
        let ids: Vec<&String> = r.ids.iter().filter(|id| r.cats.get(*id).copied() == Some(*cat)).collect();
        let on = ids.iter().filter(|id| config::is_listed(pos, id)).count();
        let b = format!("{}.class_btns.cb{}", right, k);
        let col = if !ids.is_empty() && on == ids.len() { "#37d5b3ff" } else { "#ffffffff" };
        // color_icon_button 의 글자는 자식 노드가 아니라 `text` 속성 블록 → set_properties 로 내용·색을 함께(탭 칠하기와 같은 방식)
        ctx.ui_set_properties(&b, &format!("text: {{ text: \"{} {}/{}\"; color: {}; }}", i18n::tr(CLASS_BTN_KEYS[k]), on, ids.len(), col));
    }
    // ── 셀
    let contents = format!("{}.left.scroll.contents", pop);
    let mut icon_ok = 0usize;
    for k in 0..NCELLS {
        let cell = format!("{}.cell{}", contents, k);
        match champs.get(k) {
            Some(id) => {
                let listed = config::is_listed(pos, id);
                set_label(ctx, &format!("{}.name", cell), &format!("#asset/base/text/champion?description.{}.name", id));
                uk::set_props_if_changed(ctx, &format!("{}.sel", cell), "visible", if listed { "true" } else { "false" });
                if ctx.ui_set_champion_icon(&format!("{}.icon", cell), id, 84.0, 84.0, 2.0) { icon_ok += 1; }
                uk::set_props_if_changed(ctx, &cell, "visible", "true");
            }
            None => { uk::set_props_if_changed(ctx, &cell, "visible", "false"); }
        }
    }
    let n = champs.len().min(NCELLS);
    let rows = n.div_ceil(grid_cols()); // ★09-28: 규칙 칸 켜짐 4열 / 닫힘 7열
    let h = (rows as f32) * (171.0 + 15.0) + 16.0;
    uk::set_props_if_changed(ctx, &contents, "height", &format!("{}px", h));
    let total = r.sorted.len();
    set_label(ctx, &format!("{}.filter_bar.filter_count", pop), &if n == total { String::new() } else { format!("{}/{}", n, total) });
    config::dlog(&format!("grid fill: pos={} n={} icons={} h={}", pos, n, icon_ok, h));
}
