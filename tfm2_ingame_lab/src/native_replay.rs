use crate::{arena_ui, log, mem, native};
use mod_api_stable::{ClientCtxV1, ClientSceneKindV1, SceneKindV1, StableClient};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// 12-09 Replay 모드(계산기 경기 다시보기 전용) — 타이틀 실험실을 거치지 않고 InGame 에서 바로 목록을 쓴다.
pub(crate) static STANDALONE: AtomicBool = AtomicBool::new(false);
/// config/replay_import*.txt — 버튼을 누를 때마다 이름순으로 다음 파일을 불러온다.
static IMPORT_NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 계산기 경기로 고쳐 둔 기록 — 팝업을 닫으면 원래 바이트로 되돌린다.
struct Patch { owner: usize, key: usize, originals: Vec<(usize, Vec<u8>)>, caption: String }

const TITLE: &str = "body.tfm2_native_replay_entry";
const PICKER: &str = "main.tfm2_native_replay";
const POPUP: &str = "pause_ui.replay_popup";
const BACK: &str = "pause_ui.replay_popup.tfm2_replay_back";
const CHOSEN: &str = "pause_ui.replay_popup.tfm2_replay_chosen";
const SHORTCUT: &str = "main.tfm2_replay_shortcut";
const ROWS: usize = 8;
// 0.8.0b(G2 재핀): 일시정지 팝업 스택 0x24d0→0x2a40(신 리플레이 핸들러 0x23fdb3e `[rdx+0x2a50]` len · `[rdx+0x2a48]` ptr · 원소 32B · 태그 7 그대로)
const PAUSE_STACK: usize = 0x2b20; // 0.8.0: 핸들러 변위 0x2a48->0x2b30(len +0x10)
const PAUSE_POPUP: usize = 7;
const GROW_PAUSE_STACK: usize = 0x4626de0;
// 0.8.0b: 리플레이 맵 0xf018→0xf7f8(신 핸들러 `[r14+0xf7f8]` · 버킷 0x330→0x360) · 경기 맵 0xefe8→0xf7c8 — 둘 다 hashbrown(RandomState k0·k1 +0x20/+0x28, 12-09 1호기 덤프로 확인)
const REPLAY_MAP: usize = 0xf8e0; // 0.8.0: ClientData 뒤쪽 Δ+0xe8(짝 함수 4개 0xf7c8/0xf7d0/0xf7e0/0xf7f8 -> 0xf8b0/0xf8b8/0xf8c8/0xf8e0)
const MATCH_MAP: usize = 0xf8b0;
const REPLAY_BUCKET: usize = 0x370; // 0.8.0: 키 8 + MRD 0x368

#[derive(Clone, Copy, PartialEq, Eq)]
struct Match { kind: usize, id: usize }

#[derive(Clone, Copy)]
struct Selection { event: Match, key: usize, set: usize }

struct Row {
    selection: Selection,
    text: String,
    search: String,
}

struct View {
    from_title: bool,
    active: bool,
    list_open: bool,
    pick: Option<Selection>,
    showing: Option<Selection>,
    close_popup: bool,
    rows: Vec<Row>,
    results: Vec<usize>,
    database: usize,
    page: usize,
    term: String,
    dirty: bool,
    wait_frames: usize,
    category: usize,
    import_request: bool,
    message: Option<String>,
    patch: Option<Patch>,
}

static VIEW: Mutex<View> = Mutex::new(View { from_title: false, active: false, list_open: false, pick: None, showing: None,
    close_popup: false, rows: Vec::new(), results: Vec::new(), database: 0, page: 0, term: String::new(),
    dirty: true, wait_frames: 0, category: 0, import_request: false, message: None, patch: None });

fn view() -> std::sync::MutexGuard<'static, View> { VIEW.lock().unwrap_or_else(|error| error.into_inner()) }

pub(crate) fn title_pending() -> bool { view().from_title }

pub(crate) fn cancel_title(ctx: &mut StableClient<'_>) {
    view().from_title = false;
    ctx.ui_set_visible(TITLE, false);
}

fn button(id: &str, x: usize, y: usize, width: usize, title: &str) -> String {
    format!(r#"{id}:color_icon_button {{
        @"asset/base/style/main#tertiary_button"; x: {x}px; y: {y}px; width: {width}px; height: 46px;
        text: {{ text: "{title}"; font: "asset/base/font/set/bold"; size: 19; align_x: Center; align_y: Center; }}
    }}"#)
}

pub(crate) fn open_title(ctx: &mut StableClient<'_>) {
    arena_ui::toggle(ctx, false);
    {
        let mut state = view();
        state.from_title = true;
        state.active = false;
    }
    if !ctx.ui_exists(TITLE) {
        let created = ctx.ui_spawn_source("body", r#"tfm2_native_replay_entry:color {
            x: 60px; y: 88px; width: 850px; height: 218px; color: #161721f6; rounding: Uniform { rounding: 12; }
            #title:label { @"asset/base/style/main#bold_label";
                x: 24px; y: 20px; width: 800px; height: 45px; text: "전투 실험실  /  리플레이"; size: 29; align_y: Center;
            }
            #help:label { @"asset/base/style/main#label";
                x: 24px; y: 67px; width: 800px; height: 54px; size: 20; align_y: Center;
                text: "오른쪽에서 세이브를 열면 저장 경기 목록이 나옵니다.";
            }
        }"#);
        if created {
            for (id, x, label) in [("back", 24, "스킬 실험실"), ("analysis", 225, "기록 분석")] {
                ctx.ui_spawn_source(TITLE, &button(id, x, 143, 180, label));
            }
            ctx.ui_register_click(&format!("{TITLE}.back"), "", |ctx| {
                cancel_title(ctx);
                arena_ui::toggle(ctx, true);
            });
            ctx.ui_register_click(&format!("{TITLE}.analysis"), "", |ctx| arena_ui::open_workbench(ctx, 1));
        }
    }
    ctx.ui_set_visible("body.tfm2_open_arena", false);
    ctx.ui_set_visible(TITLE, true);
}

fn database(ctx: &StableClient<'_>) -> Option<usize> {
    // The SDK wrapper holds just its callback pointer. The InGame scene
    // in 0.7.4 owns the Rc<RefCell<ClientDatabase>> at scene + 0x38.
    const _: () = assert!(size_of::<StableClient<'static>>() == size_of::<usize>());
    let raw: usize = unsafe { std::mem::transmute_copy(ctx) };
    let state = native::word(raw + std::mem::offset_of!(ClientCtxV1, state))?;
    let scene = native::word(state + 0x68)?;
    // ★0.8.0b 앱 씬 태그 InGame 6→7: stable player_team_id 구현 구 0x349e880 `mov rcx,[rcx+0x68]; cmp dword [rcx],6` → 신 0x3a5f3c0 `cmp dword [rcx],7` (state+0x68·scene+0x38·borrow +0x10 은 그대로 · ui_kit SCENE_APP_INGAME 과 같은 값)
    if native::word(scene)? as u32 != 7 { return None; }
    let owner = native::word(scene + 0x38)?;
    if native::word(owner + 0x10)? != 0 || !mem::range_ok(owner + MATCH_MAP, 0x50) {
        return None;
    }
    Some(owner)
}

fn text(ptr: usize, len: usize) -> Option<String> {
    if len > 128 { return None; }
    let mut bytes = vec![0; len];
    if len > 0 && !mem::read(ptr, &mut bytes) { return None; }
    String::from_utf8(bytes).ok()
}

fn team(ctx: &StableClient<'_>, names: &mut HashMap<usize, String>, id: usize) -> String {
    names.entry(id).or_insert_with(|| ctx.team_name(id).filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("팀 {id}"))).clone()
}

fn kind_name(kind: usize) -> &'static str {
    match kind { 0 => "튜토리얼", 1 => "공식 경기", 2 => "연습 경기", 3 => "솔로 랭크", _ => "경기" }
}

fn entries(map: usize, stride: usize) -> Option<Vec<usize>> {
    let len = native::word(map + 0x18)?;
    if len == 0 { return Some(Vec::new()); }
    let control = native::word(map)?;
    let slots = native::word(map + 8)?.checked_add(1)?;
    if slots > 2_097_152 || slots < len || !slots.is_power_of_two() { return None; }
    let mut bytes = vec![0; slots];
    if !mem::read(control, &mut bytes) { return None; }
    let mut output = Vec::with_capacity(len);
    for (index, control_byte) in bytes.into_iter().enumerate() {
        if control_byte & 0x80 == 0 {
            output.push(control.checked_sub((index + 1) * stride)?);
        }
    }
    (output.len() == len).then_some(output)
}

/// (키, MRD 주소) — 클라이언트가 받아 둔 리플레이만.
/// 0.8.0b: 서버는 **경기에 걸린 리플레이만** 보낸다(로드 때 "loading" 패킷 · 경기 종료·일정 응답 ResponseSchedule).
/// 경기 팝업·SET 클릭은 요청을 보내지 않고, 맵에 없으면 팝업 빌드가 실패한다(RE = mods_report/tfm2_ingame_lab/RE/2026-12-09_0.8.0b-클라-경기리플레이맵-수신경로.md).
fn replays(owner: usize) -> Option<Vec<(usize, usize)>> {
    entries(owner + REPLAY_MAP, REPLAY_BUCKET)?.into_iter().map(|bucket| Some((native::word(bucket)?, bucket + 8))).collect()
}

/// 경기 맵 버킷(0xb0) 마다 (경기, 리플레이 키 목록).
fn matches(owner: usize) -> Option<Vec<(Match, Vec<usize>)>> {
    let mut output = Vec::new();
    for bucket in entries(owner + MATCH_MAP, 0xb0)? {
        let kind = native::word(bucket)? as u32 as usize;
        if kind > 3 { continue; }
        let event = Match { kind, id: native::word(bucket + 8)? };
        let (ptr, len) = (native::word(bucket + 0x80)?, native::word(bucket + 0x88)?);
        if len > 64 { continue; }
        output.push((event, (0..len).filter_map(|index| native::word(ptr + index * 8)).collect()));
    }
    Some(output)
}

fn make_list(ctx: &StableClient<'_>, owner: usize) -> Option<Vec<Row>> {
    let mut by_replay = HashMap::new();
    let all_matches = matches(owner)?;
    for (event, keys) in &all_matches {
        for (index, &key) in keys.iter().enumerate() { by_replay.insert(key, (*event, index + 1)); }
    }
    let all = replays(owner)?;
    log(format_args!("native replay maps: matches={} replay keys={} loaded replays={}", all_matches.len(), by_replay.len(), all.len()));
    let mut names = HashMap::new();
    let mut rows = Vec::new();
    for (key, value) in all {
        let Some(&(event, set)) = by_replay.get(&key) else { continue };
        // 0.8.0b MatchReplayData 0x328→0x358: 0x78 앞에 0x30 끼어듦(복제 구 0x2de5c10 ↔ 신 0x2cfbbc0 변위 대조) → 플래그 0x320→0x350 · 팀 0x300/0x308→0x330/0x338 · 버전 0x60~0x70 그대로
        let flags = native::word(value + 0x360)?; // 0.8.0: MRD 전 필드 +0x10
        if flags & 0xff00 != 0 { continue; }
        let (blue, red) = (native::word(value + 0x340)?, native::word(value + 0x348)?);
        let blue = team(ctx, &mut names, blue);
        let red = team(ctx, &mut names, red);
        let version = text(native::word(value + 0x78)?, native::word(value + 0x80)?).unwrap_or_default();
        let label = kind_name(event.kind);
        let title = format!("#{key}   {blue} vs {red}   ·   {label}   ·   SET {set}");
        let search = format!("{title} {version}").to_lowercase();
        rows.push(Row { selection: Selection { event, key, set }, text: title, search });
    }
    rows.sort_unstable_by_key(|row| std::cmp::Reverse(row.selection.key));
    Some(rows)
}

fn pause_length(owner: usize) -> Option<usize> { native::word(owner + PAUSE_STACK + 0x10) }

fn valid_layout() -> bool {
    let base = native::image_base();
    base != 0 && native::matches(base + GROW_PAUSE_STACK, b"\x56\x57\x48\x83\xec\x48\x48\x89\xce\x48\x8b\x11")
        && native::matches(base + 0x32eb1f4, b"\xe8\xc7\x6a\x47\xff\x90\x48\x83\xbd\x50\x1e\x00")
}

fn show_match(owner: usize, event: Match) -> bool {
    if !valid_layout() || pause_length(owner) != Some(0) { return false; }
    let vec = owner + PAUSE_STACK;
    let borrow = owner + 0x10;
    if native::word(borrow) != Some(0) || !mem::write(borrow, &usize::MAX.to_le_bytes()) {
        return false;
    }
    struct Borrow(usize);
    impl Drop for Borrow {
        fn drop(&mut self) { mem::write(self.0, &0usize.to_le_bytes()); }
    }
    let _borrow = Borrow(borrow);
    if native::word(vec) == Some(0) {
        type Grow = unsafe extern "C-unwind" fn(usize);
        let grow: Grow = unsafe { std::mem::transmute(native::image_base() + GROW_PAUSE_STACK) };
        unsafe { grow(vec) };
    }
    let Some(ptr) = native::word(vec + 8) else { return false };
    if native::word(vec).is_none_or(|cap| cap == 0 || cap > 512) { return false; }
    let record = [PAUSE_POPUP, event.kind, event.id, 0];
    let bytes: Vec<_> = record.into_iter().flat_map(usize::to_le_bytes).collect();
    mem::write(ptr, &bytes) && mem::write(vec + 0x10, &1usize.to_le_bytes())
}

fn close_match(owner: usize) -> bool {
    if !valid_layout() || native::word(owner + 0x10) != Some(0) {
        return false;
    }
    let Some(len) = pause_length(owner).filter(|&len| (1..=512).contains(&len)) else { return false };
    let Some(ptr) = native::word(owner + PAUSE_STACK + 8) else { return false };
    native::word(ptr + (len - 1) * 32).is_some_and(|tag| tag as u32 as usize == PAUSE_POPUP)
        && mem::write(owner + PAUSE_STACK + 0x10, &(len - 1).to_le_bytes())
}

fn setup(ctx: &mut StableClient<'_>) -> bool {
    if !ctx.ui_spawn_source("main", r#"tfm2_native_replay:color {
        x: 415px; y: 122px; width: 1090px; height: 836px; color: #161721ff;
        visible: false; rounding: Uniform { rounding: 14; }
        #title:label { @"asset/base/style/main#bold_label";
            x: 32px; y: 17px; width: 730px; height: 55px; size: 32; align_y: Center;
            text: "전투 실험실  /  리플레이";
        }
        #search:text_edit { @"asset/base/style/main#text_edit";
            x: 32px; y: 106px; width: 765px; height: 47px; size: 21; max_length: 48; align_y: Center;
            padding: { left: 13px; right: 8px; top: 2px; bottom: 2px; }
            placeholder: "팀 · 연도 · 기록 번호 검색";
        }
        #notice:label { @"asset/base/style/main#label";
            x: 32px; y: 162px; width: 1026px; height: 42px; size: 18; align_y: Center;
        }
        #page:label { @"asset/base/style/main#label";
            x: 414px; y: 730px; width: 256px; height: 46px; size: 19; align_x: Center; align_y: Center;
        }
    }"#) { return false; }
    let standalone = STANDALONE.load(Ordering::Relaxed);
    let last = if standalone { ("import", 809, 730, 249, "계산기 경기") } else { ("analysis", 809, 730, 249, "기록 분석") };
    for (id, x, y, width, label) in [("close", 897, 22, 161, "목록 닫기"), ("type", 816, 106, 242, "모든 경기"),
        ("prev", 32, 730, 146, "이전"), ("next", 191, 730, 146, "다음"), last]
    {
        if !ctx.ui_spawn_source(PICKER, &button(id, x, y, width, label)) { return false; }
    }
    for index in 0..ROWS {
        let name = format!("row{index}");
        let path = format!("{PICKER}.{name}");
        if !ctx.ui_spawn_source(PICKER, &button(&name, 32, 211 + 63 * index, 1026, "")) { return false; }
        ctx.ui_register_click(&path, "", move |_| {
            let mut state = view();
            if let Some(&row) = state.results.get(state.page * ROWS + index) {
                state.pick = Some(state.rows[row].selection);
            }
        });
    }
    ctx.ui_register_click(&format!("{PICKER}.close"), "", |ctx| {
        let mut state = view();
        state.list_open = false;
        state.showing = None;
        ctx.ui_set_visible(PICKER, false);
    });
    ctx.ui_register_click(&format!("{PICKER}.type"), "", |_| {
        let mut state = view();
        state.category = (state.category + 1) % 4;
        state.filter();
    });
    ctx.ui_register_click(&format!("{PICKER}.prev"), "", |_| {
        let mut state = view();
        state.page = state.page.saturating_sub(1);
        state.dirty = true;
    });
    ctx.ui_register_click(&format!("{PICKER}.next"), "", |_| {
        let mut state = view();
        if (state.page + 1) * ROWS < state.results.len() { state.page += 1; }
        state.dirty = true;
    });
    if standalone {
        ctx.ui_register_click(&format!("{PICKER}.import"), "", |_| view().import_request = true);
    } else {
        ctx.ui_register_click(&format!("{PICKER}.analysis"), "", |ctx| arena_ui::open_workbench(ctx, 1));
    }
    true
}

impl View {
    fn filter(&mut self) {
        self.results = self.rows.iter().enumerate().filter_map(|(index, row)| {
            ((self.category == 0 || row.selection.event.kind == self.category)
                && self.term.split_whitespace().all(|word| row.search.contains(word)))
                .then_some(index)
        }).collect();
        self.page = 0;
        self.dirty = true;
    }
}

fn render(ctx: &mut StableClient<'_>, state: &mut View) {
    let pages = state.results.len().div_ceil(ROWS).max(1);
    ctx.ui_set_text(&format!("{PICKER}.page"), &format!("{} / {pages}", state.page + 1));
    let title = if state.category == 0 { "모든 경기" } else { kind_name(state.category) };
    arena_ui::button_text(ctx, &format!("{PICKER}.type"), title, state.category != 0);
    let status = if let Some(message) = &state.message {
        message.clone()
    } else if state.rows.is_empty() {
        "이 세이브에 재생 가능한 저장 경기가 없습니다.".to_owned()
    } else {
        format!("{}건   ·   경기를 고른 뒤 게임의 다시보기 버튼으로 SET을 재생하세요.", state.results.len())
    };
    ctx.ui_set_text(&format!("{PICKER}.notice"), &status);
    for index in 0..ROWS {
        let path = format!("{PICKER}.row{index}");
        let row = state.results.get(state.page * ROWS + index).map(|&i| &state.rows[i]);
        ctx.ui_set_visible(&path, row.is_some());
        if let Some(row) = row { arena_ui::button_text(ctx, &path, &row.text, false); }
    }
    state.dirty = false;
}

fn management(ctx: &mut StableClient<'_>) {
    let mut state = view();
    if state.from_title {
        state.from_title = false;
        state.active = true;
        state.list_open = true;
        state.database = 0;
        state.dirty = true;
    }
    if !state.active && STANDALONE.load(Ordering::Relaxed) {
        state.active = true;
        state.database = 0;
    }
    if !state.active { return; }
    let Some(owner) = database(ctx) else { return };
    if state.patch.as_ref().is_some_and(|patch| patch.owner != owner) {
        // 다른 세이브로 바뀜 = 고친 기록의 메모리는 이미 게임이 버렸다 → 쓰지 않고 잊는다(새 문자열·목록은 cap=0 이라 게임이 해제하지 않음).
        state.patch = None;
        log(format_args!("calc replay patch dropped (database changed)"));
    }
    if state.close_popup {
        state.close_popup = false;
        if state.showing.is_some() && ctx.ui_visible(POPUP) == Some(true) && close_match(owner) {
            if let Some(selection) = state.showing.take() {
                log(format_args!("native replay list returned match={}", selection.event.id));
            }
            restore(&mut state, owner);
        }
    }
    if let Some(selection) = state.showing {
        if ctx.ui_visible(POPUP) == Some(true) && pause_length(owner).is_some_and(|len| len > 0) {
            ctx.ui_set_visible(PICKER, false);
            state.wait_frames = 0;
            if !ctx.ui_exists(BACK) && ctx.ui_spawn_source(POPUP, &button("tfm2_replay_back", 790, 16, 176, "기록 목록")) {
                ctx.ui_register_click(BACK, "", |_| view().close_popup = true);
            }
            if !ctx.ui_exists(CHOSEN) {
                ctx.ui_spawn_source(POPUP, r#"tfm2_replay_chosen:label {
                @"asset/base/style/main#label"; x: 192px; y: 20px; width: 590px; height: 34px;
                size: 17; align_y: Center; color: #cce7e2ff;
                }"#);
            }
            let caption = match &state.patch {
                Some(patch) if patch.key == selection.key => patch.caption.clone(),
                _ => format!("선택한 기록 #{} · SET {}", selection.key, selection.set),
            };
            if ctx.ui_text(CHOSEN).as_deref() != Some(caption.as_str()) {
                ctx.ui_set_text(CHOSEN, &caption);
            }
            return;
        }
        if ctx.ui_visible("ingame") == Some(true) || ctx.ui_visible("main.ingame") == Some(true)
            || ctx.client_scene_kind() != Some(ClientSceneKindV1::Main)
        {
            state.wait_frames = 0;
            return;
        }
        state.wait_frames = (state.wait_frames + 1).min(18);
        if pause_length(owner) != Some(0) || state.wait_frames < 18 { return; }
        // 팝업이 닫힌 채 18프레임 = 다시보기 끝 → 고친 기록을 되돌린다.
        state.showing = None;
        restore(&mut state, owner);
    }
    if pause_length(owner) != Some(0) || ctx.client_scene_kind() != Some(ClientSceneKindV1::Main)
        || ctx.ui_visible("main") != Some(true) { return; }
    if !ctx.ui_exists(SHORTCUT) && ctx.ui_spawn_source("main", &button("tfm2_replay_shortcut", 420, 997, 208, "리플레이 실험실")) {
        ctx.ui_register_click(SHORTCUT, "", |_| {
            let mut state = view();
            state.list_open = true;
            state.database = 0;
        });
    }
    ctx.ui_set_visible(SHORTCUT, !state.list_open);
    if !state.list_open { return; }
    if !ctx.ui_exists(PICKER) && !setup(ctx) { return; }
    if state.database != owner {
        state.database = owner;
        state.rows = make_list(ctx, owner).unwrap_or_default();
        state.filter();
        log(format_args!("native replay index size={}", state.rows.len()));
    }
    if std::mem::take(&mut state.import_request) {
        restore(&mut state, owner);
        match import(owner, &state.rows) {
            Ok((selection, patch)) => {
                state.message = None;
                state.patch = Some(patch);
                if show_match(owner, selection.event) {
                    state.showing = Some(selection);
                    state.wait_frames = 0;
                    ctx.ui_set_visible(PICKER, false);
                    log(format_args!("calc replay opened key={} set={} match={}", selection.key, selection.set, selection.event.id));
                    return;
                }
                restore(&mut state, owner);
                state.message = Some("경기 팝업을 열지 못했습니다(일시정지 팝업이 이미 열려 있음?).".into());
            }
            Err(error) => {
                log(format_args!("calc replay import failed: {error}"));
                state.message = Some(format!("계산기 경기 불러오기 실패: {error}"));
            }
        }
        state.dirty = true;
    }
    if let Some(selection) = state.pick.take() {
        state.message = None;
        if show_match(owner, selection.event) {
            state.showing = Some(selection);
            state.wait_frames = 0;
            ctx.ui_set_visible(PICKER, false);
            log(format_args!("native replay opened key={} set={} kind={} match={}",
                selection.key, selection.set, selection.event.kind, selection.event.id));
            return;
        }
        state.dirty = true;
    }
    ctx.ui_set_visible(PICKER, true);
    let term = ctx.ui_text_edit_text(&format!("{PICKER}.search")).unwrap_or_default().trim().to_lowercase();
    if term != state.term { state.term = term; state.filter(); }
    if state.dirty { render(ctx, &mut state); }
}

pub(crate) fn update(ctx: &mut StableClient<'_>) {
    match ctx.scene_kind() {
        Some(SceneKindV1::InGame) => management(ctx),
        Some(SceneKindV1::Title) => {
            let mut state = view();
            if state.active {
                state.active = false;
                state.showing = None;
                state.pick = None;
                state.rows.clear();
                if state.patch.take().is_some() {
                    // 타이틀 = 세이브 메모리는 이미 해제됨 → 되돌려 쓰지 않는다.
                    log(format_args!("calc replay patch dropped (title)"));
                }
            }
            if ctx.ui_exists(TITLE) && state.from_title {
                let modal = ["load_popup", "mod_compat_popup", "mods_popup", "option", "credits_screen"].iter()
                    .any(|item| ctx.ui_visible(&format!("body.{item}")) == Some(true));
                ctx.ui_set_visible(TITLE, !modal);
            }
        }
        _ => {}
    }
}

fn restore(state: &mut View, owner: usize) {
    let Some(patch) = state.patch.take() else { return };
    if patch.owner != owner {
        log(format_args!("calc replay patch dropped (owner changed)"));
        return;
    }
    let ok = patch.originals.iter().rev().fold(true, |ok, (addr, bytes)| mem::write(*addr, bytes) && ok);
    log(format_args!("calc replay restored key={} writes={} ok={ok}", patch.key, patch.originals.len()));
}

/// export 파일 → 틀 기록 검사 → 계산기와 같은 코드로 기록 수정 → 해시 대조. 실패하면 아무것도 남기지 않는다.
fn import(owner: usize, rows: &[Row]) -> Result<(Selection, Patch), String> {
    use crate::replay_patch as rp;
    let config = crate::module_dir().ok_or("모드 폴더를 못 찾음")?.join("config");
    let mut files: Vec<_> = std::fs::read_dir(&config).map_err(|error| format!("{} 읽기: {error}", config.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("replay_import") && name.ends_with(".txt")))
        .collect();
    files.sort();
    if files.is_empty() { return Err("config 폴더에 replay_import*.txt 가 없음".into()); }
    let path = files[IMPORT_NEXT.fetch_add(1, Ordering::Relaxed) % files.len()].clone();
    let file_name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{file_name} 읽기: {error}"))?;
    let import = rp::parse_import(&text).map_err(|error| format!("{file_name}: {error}"))?;
    if let Some(blocked) = &import.blocked { return Err(format!("게임에서 재생할 수 없는 경기({blocked})")); }
    let exe = std::env::current_exe().ok().and_then(|exe| std::fs::metadata(exe).ok()).map_or(0, |meta| meta.len());
    if import.exe_size != 0 && exe != import.exe_size {
        return Err(format!("게임 exe 크기가 다름(게임 {exe} / 계산기 {})", import.exe_size));
    }
    let key = import.template.key;
    let (_, mrd) = replays(owner).ok_or("리플레이 표를 못 읽음")?.into_iter().find(|&(found, _)| found == key as usize)
        .ok_or_else(|| format!("틀 기록 #{key} 이 게임 화면에 없음(0.8.0b 는 경기에 걸린 리플레이만 받는다 — 목록에 있는 기록으로 계산기를 돌릴 것)"))?;
    let read = |address: usize, bytes: &mut [u8]| mem::read(address, bytes);
    let now = rp::template(&read, mrd, key).ok_or("틀 기록을 못 읽음")?;
    if now != import.template {
        return Err(format!("틀 기록이 다름(세이브 id {} 시드 {} / 계산기 id {} 시드 {})", now.id, now.seed, import.template.id, import.template.seed));
    }
    let row = rows.iter().find(|row| row.selection.key == key as usize).ok_or("목록에 그 경기가 없음(짧은 기록?)")?;
    let writes = rp::plan(&read, mrd, &import.edit)?;
    let mut originals = Vec::with_capacity(writes.len());
    for write in &writes {
        let mut bytes = vec![0; write.bytes.len()];
        if !mem::read(write.addr, &mut bytes) { return Err("원래 값 읽기 실패".into()); }
        originals.push((write.addr, bytes));
    }
    let mut patch = Patch { owner, key: key as usize, originals, caption: String::new() };
    let undo = |patch: &Patch| { for (addr, bytes) in patch.originals.iter().rev() { mem::write(*addr, bytes); } };
    if !writes.iter().all(|write| mem::write(write.addr, &write.bytes)) {
        undo(&patch);
        return Err("기록 쓰기 실패".into());
    }
    let hash = rp::hash(&read, mrd);
    if hash != Some(import.hash) {
        undo(&patch);
        let game = hash.map_or_else(|| "읽기 실패".to_string(), |hash| format!("{hash:016x}"));
        return Err(format!("기록 해시 불일치(게임 {game} / 계산기 {:016x})", import.hash));
    }
    patch.caption = format!("[{file_name}] {}", caption(key, row.selection.set, &import.result));
    log(format_args!("calc replay patched file={file_name} key={key} writes={} hash={:016x} save={} {}", writes.len(), import.hash, import.save,
        import.result.join(" | ")));
    Ok((row.selection, patch))
}

/// 팝업 안내 = 계산기 결과(경기 시간·팀 킬·승자).
fn caption(key: u64, set: usize, result: &[String]) -> String {
    let mut text = format!("계산기 경기 #{key} · SET {set}");
    let field = |words: &[&str], name: &str| words.windows(2).find(|pair| pair[0] == name).and_then(|pair| pair[1].parse::<u64>().ok());
    let mut kills = [0u64; 2];
    for line in result {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.first() {
            Some(&"result") => {
                if let (Some(ticks), Some(tps)) = (field(&words, "ticks"), field(&words, "tps").filter(|&tps| tps > 0)) {
                    let seconds = ticks / tps;
                    text += &format!(" · 예상 {}:{:02}", seconds / 60, seconds % 60);
                }
                if let Some(winner) = field(&words, "winner") {
                    text += match winner { 1 => " 블루 승", 0 => " 레드 승", _ => "" };
                }
            }
            Some(&"player") => {
                if let (Some(team), Some(k)) = (field(&words, "team"), field(&words, "k")) {
                    if team < 2 { kills[team as usize] += k; }
                }
            }
            _ => {}
        }
    }
    text + &format!(" · 킬 {}:{}", kills[0], kills[1])
}
