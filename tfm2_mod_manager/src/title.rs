//! 타이틀 화면: 네이티브 "모드" 버튼 자리를 우리 버튼으로 바꾸고, 누르면 웹 패널을 연다.
//! 방식(S2 ✅ 0.8.0): 네이티브 버튼을 숨기지 않고 `width: 0`·빈 글자로 만든다 → 세로 흐름(TopToBottom)의 자리는 그대로
//! 남고(높이 50 유지) 폭 0 이라 눌리지 않는다. 우리 버튼은 `body` 에 절대 위치로 그 자리에 둔다.
//! F8 = 게임 기본 창 모드 ↔ 교체 모드 전환(비상구).
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;

use mod_api_stable::{SceneKindV1, StableClient};
use serde_json::{json, Value};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetWindow, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER,
};

use crate::web_panel::{Panel, Placement};
use crate::{data, log};

const BUTTONS: &str = "body.buttons";
const NATIVE: &str = "body.buttons.mods";
const POPUP: &str = "body.mods_popup";
const OURS: &str = "body.tfm2_modmgr_open";
const OURS_SRC: &str = r##"tfm2_modmgr_open:bouncing_color_icon_button {
    @"asset/base/style/main#tertiary_button";
    @"asset/base/style/effect#bouncing";
    width: 608px;
    height: 50px;
    text: { align_x: Center; align_y: Center; size: 18; text: "#asset/base/text/ui?title.mods"; }
}"##;
const OURS_SRC_PLAIN: &str = r##"tfm2_modmgr_open:color_icon_button {
    @"asset/base/style/main#tertiary_button";
    width: 608px;
    height: 50px;
    text: { align_x: Center; align_y: Center; size: 18; text: "#asset/base/text/ui?title.mods"; }
}"##;
const COLLAPSE: &str = r##"width: 0px; text: { text: ""; }"##;
const RESTORE: &str = r##"width: 608px; text: { text: "#asset/base/text/ui?title.mods"; }"##;
/// 네이티브 모드 팝업과 같은 크기·가운데.
const PANE_W: f32 = 1532.0;
const PANE_H: f32 = 886.0;

static OPEN: AtomicBool = AtomicBool::new(false);
static OPEN_REQ: AtomicBool = AtomicBool::new(false);
static NATIVE_REQ: AtomicBool = AtomicBool::new(false);

struct State {
    panel: Option<Panel>,
    failed: bool,
    spawned: bool,
    native_mode: bool,
    applied_native: Option<bool>,
    collapse_count: u32,
    ours_pos: Option<(f32, f32)>,
    popup_visible: bool,
    was_open: bool,
    frames_since_spawn: u32,
    /// 타이틀에서 우리 버튼 위를 덮어야 하는 창들(불러오기·삭제 확인·페이드 등). 생성 때 body 자식에서 고른다.
    covers: Vec<String>,
    covered_by: Option<String>,
}

/// 우리 버튼은 body 에 맨 나중에 붙어 모든 창 위에 그려진다(12-10 유저 제보: 불러오기 창 위로 뜸).
/// 그래서 이 창들이 보이는 동안은 우리 버튼을 숨긴다. 0.8.0 title.ui 의 body 자식 기준
/// (credits_screen·fade·mods_popup·mod_diagnostics_popup·host_new_popup·load_popup·delete_fade·mod_compat_fade·
///  mod_compat_popup·delete_confirm·disconnect_fade·disconnect_popup) — 이름 규칙으로 골라 패치로 창이 늘어도 따라가게.
fn is_cover_name(name: &str) -> bool {
    name.contains("popup") || name == "fade" || name.ends_with("_fade") || name.ends_with("_screen") || name.contains("confirm")
}
const COVERS_080: [&str; 12] = [
    "credits_screen", "fade", "mods_popup", "mod_diagnostics_popup", "host_new_popup", "load_popup",
    "delete_fade", "mod_compat_fade", "mod_compat_popup", "delete_confirm", "disconnect_fade", "disconnect_popup",
];

static STATE: Mutex<State> = Mutex::new(State {
    panel: None,
    failed: false,
    spawned: false,
    native_mode: false,
    applied_native: None,
    collapse_count: 0,
    ours_pos: None,
    popup_visible: false,
    was_open: false,
    frames_since_spawn: 0,
    covers: Vec::new(),
    covered_by: None,
});

/// 웹 → 모드 메시지. 웹뷰 스레드에서 불린다(게임 UI 는 만지지 않는다 — 플래그만).
pub fn on_message(m: &Value) -> Option<Value> {
    match m["kind"].as_str()? {
        "hello" | "refresh" => Some(data::scan_mods()),
        "set_enabled" => Some(data::set_enabled(m)),
        "save_tree" => data::save_tree(m),
        "open_folder" => data::open_folder(m),
        "log" => {
            log(&format!("[web] {}", m["text"].as_str().unwrap_or("")));
            None
        }
        "close" => {
            OPEN.store(false, Relaxed);
            None
        }
        "native" => {
            NATIVE_REQ.store(true, Relaxed);
            OPEN.store(false, Relaxed);
            None
        }
        _ => None,
    }
}

fn dump_buttons(ctx: &StableClient<'_>, tag: &str) {
    let mut line = format!("[S2] 버튼 배치({tag}):");
    for name in ctx.ui_child_names(BUTTONS) {
        let path = format!("{BUTTONS}.{name}");
        let vis = ctx.ui_visible(&path);
        match ctx.ui_node_rect(&path) {
            Some((x, y, w, h)) => line.push_str(&format!(" {name}[{:?}]=({x:.0},{y:.0},{w:.0}x{h:.0})", vis)),
            None => line.push_str(&format!(" {name}[{:?}]=?", vis)),
        }
    }
    if let Some((x, y, w, h)) = ctx.ui_node_rect(OURS) {
        line.push_str(&format!(" | 우리=({x:.0},{y:.0},{w:.0}x{h:.0}) vis={:?}", ctx.ui_visible(OURS)));
    }
    log(&line);
}

pub fn tick(ctx: &mut StableClient<'_>) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let in_title = ctx.scene_kind() == Some(SceneKindV1::Title) && ctx.ui_exists(BUTTONS);
    if !in_title {
        if st.spawned {
            log("타이틀을 벗어남 — 패널 닫음");
        }
        st.spawned = false;
        st.applied_native = None;
        st.ours_pos = None;
        OPEN.store(false, Relaxed);
        if let Some(p) = &st.panel {
            p.place(None, false);
        }
        st.was_open = false;
        return;
    }

    // 모드 전환(F8 · 웹의 [게임 기본 창] 버튼)
    let f8 = ctx.key_pressed("F8");
    if f8 || NATIVE_REQ.swap(false, Relaxed) {
        st.native_mode = if f8 { !st.native_mode } else { true };
        OPEN.store(false, Relaxed);
        log(&format!("모드 전환 → {}", if st.native_mode { "게임 기본 창" } else { "교체(우리 창)" }));
    }

    if !ctx.ui_exists(OURS) {
        dump_buttons(ctx, "생성 전");
        let fancy = ctx.ui_spawn_source("body", OURS_SRC);
        let ok = fancy || ctx.ui_spawn_source("body", OURS_SRC_PLAIN);
        let clicked = ok && ctx.ui_register_click(OURS, "", |_| OPEN_REQ.store(true, Relaxed));
        log(&format!("우리 버튼 생성 ok={ok} (bouncing={fancy}) 클릭등록={clicked}"));
        if !ok {
            return;
        }
        st.spawned = true;
        st.applied_native = None;
        st.ours_pos = None;
        st.frames_since_spawn = 0;
        let mut covers: Vec<String> =
            ctx.ui_child_names("body").into_iter().filter(|n| is_cover_name(n)).map(|n| format!("body.{n}")).collect();
        if covers.is_empty() {
            covers = COVERS_080.iter().map(|n| format!("body.{n}")).collect();
        }
        log(&format!("덮는 창 {}개: {}", covers.len(), covers.join(", ")));
        st.covers = covers;
    }
    st.frames_since_spawn = st.frames_since_spawn.saturating_add(1);

    // 네이티브 버튼: 교체 모드면 폭 0(자리 유지·클릭 불가), 기본 모드면 원래대로.
    let native_mode = st.native_mode;
    if native_mode {
        if st.applied_native != Some(true) {
            let ok = ctx.ui_set_properties(NATIVE, RESTORE);
            log(&format!("네이티브 버튼 복원 ok={ok}"));
        }
    } else if ctx.ui_node_rect(NATIVE).is_some_and(|r| r.2 > 1.0) {
        let ok = ctx.ui_set_properties(NATIVE, COLLAPSE);
        st.collapse_count += 1;
        if st.collapse_count <= 5 || st.collapse_count % 600 == 0 {
            log(&format!("네이티브 버튼 폭 0 적용 #{} ok={ok}", st.collapse_count));
        }
    }
    st.applied_native = Some(native_mode);

    // 우리 버튼 위치 = 네이티브 버튼 자리(가로는 버튼 묶음 기준).
    let covered_by = st.covers.iter().find(|p| ctx.ui_visible(p) == Some(true)).cloned();
    if covered_by != st.covered_by {
        log(&format!("우리 버튼 가림: {:?}", covered_by));
        st.covered_by = covered_by.clone();
    }
    let show_ours = !native_mode
        && covered_by.is_none()
        && ctx.ui_visible(BUTTONS) == Some(true)
        && ctx.ui_visible(NATIVE) == Some(true);
    if show_ours {
        if let (Some(b), Some(n), Some(body)) =
            (ctx.ui_node_rect(BUTTONS), ctx.ui_node_rect(NATIVE), ctx.ui_node_rect("body"))
        {
            let pos = (b.0 - body.0, n.1 - body.1);
            if st.ours_pos != Some(pos) {
                ctx.ui_set_properties(OURS, &format!("x: {:.0}px; y: {:.0}px;", pos.0, pos.1));
                st.ours_pos = Some(pos);
            }
        }
    }
    if ctx.ui_visible(OURS) != Some(show_ours) {
        ctx.ui_set_visible(OURS, show_ours);
    }
    if st.frames_since_spawn == 10 || st.frames_since_spawn == 180 {
        dump_buttons(ctx, &format!("생성 후 {}프레임", st.frames_since_spawn));
    }

    // 네이티브 팝업 감시(교체 모드에선 열리면 안 됨)
    let popup = ctx.ui_visible(POPUP) == Some(true);
    if popup != st.popup_visible {
        log(&format!("[S2] 네이티브 모드 팝업 visible={popup} (현재 {})", if native_mode { "기본 모드" } else { "교체 모드" }));
        st.popup_visible = popup;
    }

    // 열기·닫기
    if OPEN_REQ.swap(false, Relaxed) && !native_mode {
        OPEN.store(true, Relaxed);
        if st.failed && st.panel.is_none() {
            st.failed = false; // 다시 시도
        }
        log("우리 창 열기 요청");
    }
    if OPEN.load(Relaxed) && ctx.key_pressed("Escape") {
        // 게임 쪽에서 Esc 가 잡혀도 웹이 닫기를 결정(재시작 안내창을 거치게). 패널이 없으면 바로 닫는다.
        match st.panel.as_ref() {
            Some(p) => p.send(json!({"kind": "close_request"})),
            None => OPEN.store(false, Relaxed),
        }
    }

    if st.panel.as_ref().is_some_and(Panel::is_finished) {
        st.panel = None;
        st.failed = true;
        OPEN.store(false, Relaxed);
        log("[S3] 웹 패널 스레드가 끝남(실패) — 다음 클릭에 다시 시도");
    }
    let Some(body) = ctx.ui_node_rect("body") else { return };
    let placement = Placement {
        pane: (body.0 + (body.2 - PANE_W) / 2.0, body.1 + (body.3 - PANE_H) / 2.0, PANE_W, PANE_H),
        canvas: body,
    };
    if st.panel.is_none() && !st.failed {
        if let Some(window) = game_window() {
            let page = crate::mod_dir().map(|d| d.join("web").join("index.html")).unwrap_or_default();
            match Panel::start(window, page, placement, on_message) {
                Ok(p) => {
                    log("[S3] 웹 패널 스레드 시작(미리 띄움)");
                    st.panel = Some(p);
                }
                Err(e) => {
                    log(&format!("[S3] 웹 패널 시작 실패: {e}"));
                    st.failed = true;
                }
            }
        }
    }
    let open = OPEN.load(Relaxed);
    if let Some(p) = &st.panel {
        p.place(Some(placement), open);
        if open && !st.was_open {
            p.send(json!({"kind": "opened"}));
        }
    }
    if open != st.was_open {
        log(&format!("우리 창 {}", if open { "열림" } else { "닫힘" }));
    }
    st.was_open = open;
}

/// 이 프로세스의 보이는·주인 없는 최상위 창 중 가장 큰 것 = 게임 창.
/// (0.0.1 은 전경 창 기준이라 게임이 앞에 없으면 못 찾아 미리 띄우기가 13초 늦었다 — 03 12-10)
fn game_window() -> Option<usize> {
    struct Best {
        pid: u32,
        hwnd: usize,
        area: i64,
    }
    unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> BOOL {
        let best = unsafe { &mut *(lp.0 as *mut Best) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != best.pid || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return BOOL(1);
        }
        if unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|o| !o.is_invalid()) {
            return BOOL(1);
        }
        let mut r = RECT::default();
        if unsafe { GetClientRect(hwnd, &mut r) }.is_ok() {
            let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
            if area > best.area {
                best.area = area;
                best.hwnd = hwnd.0 as usize;
            }
        }
        BOOL(1)
    }
    let mut best = Best { pid: unsafe { GetCurrentProcessId() }, hwnd: 0, area: 0 };
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut best as *mut Best as isize)) };
    (best.hwnd != 0 && best.area >= 640 * 360).then_some(best.hwnd)
}
