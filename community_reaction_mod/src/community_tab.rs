use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;

use mod_api_stable::{StableClient, UiEventKindV1};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::web_panel::{Panel, Placement};

const SIDEBAR: &str = "main.top.left";
const TAB_GROUP: &str = "main.top.left.etc_category";
const TAB: &str = "main.top.left.etc_category.crm_community_tab";
const SECTION_LABELS: [&str; 6] = [
    "main.top.left.group_today",
    "main.top.left.group_team",
    "main.top.left.group_competition",
    "main.top.left.group_market",
    "main.top.left.group_club",
    "main.top.left.group_data",
];
const BUTTON: &str = r#"crm_community_tab:color_icon_button {
        x: 12px;
        width: 240px;
        height: 38px;
        btn: {
            color: #00000000;
            back_color: #00000000;
            stroke: 0;
            rounding: Uniform { rounding: 8; }
        }
        icon: {
            source: "asset/community_reaction_mod/ui/icons/tf-mark";
            color: #a9b2c2ff;
            rect: { x: 12; y: 7; w: 24; h: 24; }
        }
        text: {
            text: "커뮤니티";
            font: "asset/base/font/set/regular";
            color: #a9b2c2ff;
            rect: { x: 44; y: 0; w: 150; h: 38; }
            align_x: Left;
            align_y: Center;
            size: 18;
        }
        hover_sound: "asset/base/sound/sfx/UI_mouse_hover";
        click_sound: "asset/base/sound/sfx/UI_mouse_click";
    }
"#;
const TAB_IDLE: &str = r#"
    btn: { back_color: #00000000; }
    icon: { color: #a9b2c2ff; }
    text: { color: #a9b2c2ff; }
    hover: {
        btn: { back_color: #242a38ff; }
        icon: { color: #f2f3f5ff; }
        text: { color: #f2f3f5ff; }
    }
"#;
const TAB_OPEN: &str = r#"
    btn: { back_color: #394487ff; }
    icon: { color: #f2f3f5ff; }
    text: { color: #f2f3f5ff; }
    hover: {
        btn: { back_color: #465299ff; }
        icon: { color: #ffffffff; }
        text: { color: #ffffffff; }
    }
"#;

static OPEN: AtomicBool = AtomicBool::new(false);
static TAB_ACTIVATED: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<State> = Mutex::new(State {
    panel: None,
    game_tab: None,
    placement: None,
    highlighted: false,
    failed: false,
});

struct State {
    panel: Option<Panel>,
    game_tab: Option<String>,
    placement: Option<Placement>,
    highlighted: bool,
    failed: bool,
}

fn close() {
    OPEN.store(false, Relaxed);
}

fn watch_sidebar_navigation(ctx: &mut StableClient<'_>) {
    for name in ctx.ui_child_names(SIDEBAR) {
        if name != "home" && !name.ends_with("_category") {
            continue;
        }
        let group = format!("{SIDEBAR}.{name}");
        let paths = std::iter::once(group.clone())
            .chain(ctx.ui_child_names(&group).into_iter().map(|child| format!("{group}.{child}")));
        for path in paths.filter(|path| path != TAB) {
            ctx.ui_register_path_events(&path, |ctx| {
                if OPEN.load(Relaxed)
                    && ctx.ui_current_event().and_then(|event| event.kind) == Some(UiEventKindV1::Click)
                {
                    close();
                }
            });
        }
    }
}

pub fn in_management(ctx: &StableClient<'_>) -> bool {
    ctx.ui_exists(TAB_GROUP) && ctx.ui_exists("main.top.left.group_data")
}

pub fn tick(ctx: &mut StableClient<'_>, loaded: bool) {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !loaded {
        TAB_ACTIVATED.store(false, Relaxed);
        close();
        state.game_tab = None;
        state.placement = None;
        if let Some(panel) = &state.panel {
            panel.place(None, false);
        }
        return;
    }
    if !ctx.ui_exists(TAB) && ctx.ui_exists(TAB_GROUP) {
        if ctx.ui_spawn_source(TAB_GROUP, BUTTON)
            && ctx.ui_register_click(TAB, "", |_| {
                TAB_ACTIVATED.store(true, Relaxed);
            })
        {
            // The desktop sidebar fills the full height with its original rows.
            // Recover one row from the spacing and section labels.
            ctx.ui_set_properties(SIDEBAR, "child_type: TopToBottom { spacing: 0px; }");
            for label in SECTION_LABELS {
                ctx.ui_set_properties(label, "height: 17px;");
            }
            ctx.ui_set_properties(TAB_GROUP, "height: 164px;");
            ctx.ui_set_properties(TAB, TAB_IDLE);
            watch_sidebar_navigation(ctx);
            state.highlighted = false;
        } else {
            ctx.ui_remove_node(TAB);
        }
        return;
    }

    if state.panel.as_ref().is_some_and(Panel::is_finished) {
        state.panel = None;
        state.failed = true;
        close();
        ctx.ui_set_properties(TAB, r#"text: { text: "커뮤니티 다시 열기"; }"#);
    }
    if TAB_ACTIVATED.swap(false, Relaxed) {
        if OPEN.fetch_xor(true, Relaxed) {
            state.game_tab = None;
        } else {
            state.game_tab = ctx.client_main_tab();
        }
    } else if OPEN.load(Relaxed) {
        // Native tab changes also arrive through keyboard shortcuts. The mouse
        // position can already belong to another window when the event is read.
        let active_tab = ctx.client_main_tab();
        if ctx.key_pressed("Escape")
            || (active_tab.is_some() && state.game_tab.is_some() && active_tab != state.game_tab)
        {
            close();
        } else if state.game_tab.is_none() {
            state.game_tab = active_tab;
        }
    }

    if let Some(placement) = body_placement(ctx) {
        state.placement = Some(placement);
    }
    if let Some(placement) = state.placement {
        if state.panel.is_none() && (!state.failed || OPEN.load(Relaxed)) {
            if let Some((window, path)) = game_window().zip(crate::mod_dir()) {
                match Panel::start(
                    window,
                    PathBuf::from(path).join("TFA2_gallery.html"),
                    placement,
                    close,
                ) {
                    Ok(panel) => {
                        state.panel = Some(panel);
                        if state.failed {
                            ctx.ui_set_properties(TAB, r#"text: { text: "커뮤니티"; }"#);
                            state.failed = false;
                        }
                    }
                    Err(error) => {
                        eprintln!(
                            "[community_reaction_mod] Unable to start community tab: {error}"
                        );
                        state.failed = true;
                        close();
                        ctx.ui_set_properties(TAB, r#"text: { text: "커뮤니티 다시 열기"; }"#);
                    }
                }
            }
        }
        if let Some(panel) = &state.panel {
            panel.place(Some(placement), OPEN.load(Relaxed));
        }
    }
    let open = OPEN.load(Relaxed);
    if state.highlighted != open
        && ctx.ui_set_properties(TAB, if open { TAB_OPEN } else { TAB_IDLE })
    {
        state.highlighted = open;
    }
}

fn body_placement(ctx: &StableClient<'_>) -> Option<Placement> {
    let (sidebar_x, _, sidebar_width, _) = ctx.ui_node_rect(SIDEBAR)?;
    let canvas @ (x, y, width, height) = ctx.ui_node_rect("main")?;
    let body_x = sidebar_x + sidebar_width + 16.0;
    let body_width = x + width - body_x - 16.0;
    // Keep the stock action bar visible and match the side and bottom insets.
    // Use the persistent shell: the stock right-hand container can be hidden.
    let top_inset = 70.0;
    let bottom_inset = 16.0;
    let body_height = height - top_inset - bottom_inset;
    (sidebar_width > 0.0 && body_width > 80.0 && body_height > 80.0).then_some(Placement {
        pane: (body_x, y + top_inset, body_width, body_height),
        canvas,
    })
}

fn game_window() -> Option<usize> {
    unsafe {
        let window = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        (pid == GetCurrentProcessId() && !window.is_invalid()).then_some(window.0 as usize)
    }
}
