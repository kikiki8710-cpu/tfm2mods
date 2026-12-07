use mod_api_stable::{ClientSceneKindV1, StableClient};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;

const SUBMIT: &str = "main.selected.state.register";
const COVER: &str = "main.selected.state.tfm2_api_draft_cover";
const POPUP_PARENT: &str = "main.popup_container";
const POPUP: &str = "main.popup_container.tfm2_api_draft_popup";

const OPEN_COVER: &str = r#"tfm2_api_draft_cover:color_icon_button {
    anchor_x:1; pivot_x:1; anchor_y:0.5; pivot_y:0.5;
    width:256px; height:40px; z:20;
    btn:{color:#00000000; back_color:#00000000;}
}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Waiting,
    Ready,
    Failed,
}

impl Gate {
    fn copy(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Waiting => (
                "아직 API 응답이 오지 않았습니다.",
                "이대로 시작하시겠습니까?",
                "그대로 시작",
            ),
            Self::Ready => (
                "API 계획이 준비됐습니다.",
                "시작을 누르면 상대 AI에 계획을 적용합니다.",
                "시작",
            ),
            Self::Failed => (
                "API 요청에 실패했습니다.",
                "다시 보내거나 기존 AI로 시작할 수 있습니다.",
                "그대로 시작",
            ),
        }
    }
}

#[derive(Default)]
struct Dialog {
    open: bool,
    rendered: Option<Gate>,
    geometry: Option<Layout>,
}

static UI: Mutex<Dialog> = Mutex::new(Dialog {
    open: false,
    rendered: None,
    geometry: None,
});
static RETRY: AtomicBool = AtomicBool::new(false);

pub fn match_screen(ctx: &StableClient<'_>) -> bool {
    ctx.client_main_tab().is_some_and(|tab| {
        matches!(
            tab.to_ascii_lowercase().as_str(),
            "today_match" | "enemy_lineup" | "todaymatch" | "enemylineup"
        )
    }) || [
        "main.top.right.today_match",
        "main.top.right.enemy_lineup",
        "today_match",
        "enemy_lineup",
    ]
    .into_iter()
    .any(|path| ctx.ui_visible(path) == Some(true))
}

pub fn take_retry() -> bool {
    RETRY.swap(false, Relaxed)
}

pub fn reset() {
    *UI.lock().unwrap_or_else(|error| error.into_inner()) = Dialog::default();
    RETRY.store(false, Relaxed);
}

pub fn starting_without_plan() -> bool {
    let mut dialog = UI.lock().unwrap_or_else(|error| error.into_inner());
    let previous = std::mem::take(&mut *dialog);
    previous.open && matches!(previous.rendered, Some(Gate::Waiting | Gate::Failed))
}

fn lineup_complete(ctx: &StableClient<'_>) -> bool {
    (0..5).all(|index| {
        ctx.ui_visible(&format!("main.selected.list.athlete{index}.non_select")) == Some(false)
    })
}

pub fn tick(ctx: &mut StableClient<'_>) {
    if ctx.client_scene_kind() != Some(ClientSceneKindV1::Lineup) || !ctx.ui_exists(SUBMIT) {
        reset();
        return;
    }
    let api_gate = super::api_gate(ctx);
    let mut dialog = UI.lock().unwrap_or_else(|error| error.into_inner());
    if !ctx.ui_exists(COVER) {
        *dialog = Dialog::default();
        let Some(gate) = api_gate else { return };
        if gate == Gate::Ready || !ctx.ui_spawn_source("main.selected.state", OPEN_COVER) {
            return;
        }
        let cover_registered = ctx.ui_register_click(COVER, "", |_| {
            let mut state = UI.lock().unwrap_or_else(|error| error.into_inner());
            state.open = true;
        });
        if !cover_registered {
            ctx.ui_remove_node(COVER);
            return;
        }
    }

    let Some(gate) = api_gate else {
        ctx.ui_set_visible(POPUP, false);
        ctx.ui_set_visible(COVER, false);
        *dialog = Dialog::default();
        return;
    };
    let Some(layout) = Layout::read(ctx) else {
        ctx.ui_set_visible(COVER, false);
        return;
    };
    if !dialog.open {
        ctx.ui_set_properties(
            COVER,
            &format!("width:{}px; height:{}px;", layout.button.w, layout.button.h),
        );
        ctx.ui_set_visible(COVER, gate != Gate::Ready && lineup_complete(ctx));
        return;
    }

    if !ctx.ui_exists(POPUP) || dialog.geometry != Some(layout) {
        ctx.ui_remove_node(POPUP);
        if !ctx.ui_spawn_source(POPUP_PARENT, &layout.source()) {
            dialog.open = false;
            ctx.ui_set_visible(COVER, false);
            return;
        }
        let wait = ctx.ui_register_click(&format!("{POPUP}.wait"), "", |ctx| {
            ctx.ui_set_text(
                &format!("{POPUP}.message"),
                "응답이 오면 시작 버튼이 바뀝니다.",
            );
        });
        let retry = ctx.ui_register_click(&format!("{POPUP}.retry"), "", |_| {
            RETRY.store(true, Relaxed)
        });
        if !wait || !retry {
            ctx.ui_remove_node(POPUP);
            dialog.open = false;
            ctx.ui_set_visible(COVER, false);
            return;
        }
        dialog.geometry = Some(layout);
        dialog.rendered = None;
    }
    if dialog.rendered != Some(gate) {
        let (title, message, primary) = gate.copy();
        ctx.ui_set_text(&format!("{POPUP}.title"), title);
        ctx.ui_set_text(&format!("{POPUP}.message"), message);
        ctx.ui_set_visible(&format!("{POPUP}.wait"), gate == Gate::Waiting);
        ctx.ui_set_visible(&format!("{POPUP}.retry"), gate == Gate::Failed);
        ctx.ui_set_text(&format!("{POPUP}.primary_label"), primary);
        dialog.rendered = Some(gate);
    }
    ctx.ui_set_visible(COVER, false);
    ctx.ui_set_visible(POPUP, true);
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }

    fn properties(self) -> String {
        format!(
            "x:{}px; y:{}px; width:{}px; height:{}px;",
            self.x, self.y, self.w, self.h
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    screen: Rect,
    button: Rect,
}

impl Layout {
    fn read(ctx: &StableClient<'_>) -> Option<Self> {
        let viewport = ctx.ui_node_rect(POPUP_PARENT)?;
        let native = ctx.ui_node_rect(SUBMIT)?;
        let snap = |value: f32| (value * 10.0).round() / 10.0;
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            w: snap(viewport.2),
            h: snap(viewport.3),
        };
        let button = Rect {
            x: snap(native.0 - viewport.0),
            y: snap(native.1 - viewport.1),
            w: snap(native.2),
            h: snap(native.3),
        };
        (button.w > 0.0
            && button.h > 0.0
            && button.x >= 0.0
            && button.y >= 0.0
            && button.right() <= screen.w + 1.0
            && button.bottom() <= screen.h + 1.0)
            .then_some(Self { screen, button })
    }

    fn shade(self) -> [Rect; 4] {
        let button = self.button;
        [
            Rect {
                x: 0.0,
                y: 0.0,
                w: self.screen.w,
                h: button.y,
            },
            Rect {
                x: 0.0,
                y: button.y,
                w: button.x,
                h: button.h,
            },
            Rect {
                x: button.right(),
                y: button.y,
                w: (self.screen.w - button.right()).max(0.0),
                h: button.h,
            },
            Rect {
                x: 0.0,
                y: button.bottom(),
                w: self.screen.w,
                h: (self.screen.h - button.bottom()).max(0.0),
            },
        ]
    }

    // The native submit node stays at its original coordinates and receives
    // the click through the only opening in the scrim. Its engine handler
    // retains validation, roster serialization and the stadium transition.
    fn source(self) -> String {
        let b = self.button;
        let left = (b.right() - 658.0).max(8.0);
        let top = (b.y - 124.0).max(0.0);
        let card_width = (b.right() + 6.0).min(self.screen.w) - left;
        let mut source =
            "tfm2_api_draft_popup:empty { width:100%; height:100%; z:640; visible:false;\n"
                .to_owned();
        for (index, rect) in self.shade().into_iter().enumerate() {
            if rect.w > 0.0 && rect.h > 0.0 {
                source.push_str(&format!(
                    "#shade{index}:color_icon_button {{ {} btn:{{color:#00000090;}} }}\n",
                    rect.properties()
                ));
            }
        }

        source.push_str(&format!(r#"
        #panel:color {{ x:{left}px; y:{top}px; width:{card_width}px; height:{}px;
            color:#202431ff; rounding:Uniform {{ rounding:10; }} ignore_event:true; }}
        #footer:color {{ x:{left}px; y:{}px; width:{}px; height:{}px;
            color:#202431ff; ignore_event:true; }}
        #accent:color {{ x:{}px; y:{}px; width:46px; height:3px; color:#43d5bbff; ignore_event:true; }}
        #title:label {{ @"asset/base/style/main#bold_label"; x:{}px; y:{}px; width:{}px; height:38px;
            size:23; color:#f5f6f9ff; align_y:Center; ignore_event:true; text:""; }}
        #message:label {{ @"asset/base/style/main#label"; x:{}px; y:{}px; width:{}px; height:34px;
            size:17; color:#bbc5dbff; align_y:Center; ignore_event:true; text:""; }}
        "#, b.y-top, b.y, b.x-left, b.h, left+23.0,top+17.0,
        left+23.0,top+28.0,card_width-36.0, left+23.0,top+70.0,card_width-36.0));

        source.push_str(&format!(
            r#"
        #primary_skin:color {{ {} color:#f4f5f8ff;
            rounding:Uniform {{ rounding:5; }} ignore_event:true; }}
        #primary_label:label {{ @"asset/base/style/main#bold_label"; {}
            size:18; color:#161721ff; align_x:Center; align_y:Center;
            ignore_event:true; text:""; }}
        "#,
            b.properties(),
            b.properties()
        ));
        let secondary_width = (b.x - left - 36.0).clamp(100.0, 216.0);
        let secondary_x = b.x - secondary_width - 12.0;
        for (id, label) in [("wait", "대기"), ("retry", "다시 보내기")] {
            source.push_str(&format!(
                r#"
            #{id}:color_icon_button {{ @"asset/base/style/main#tertiary_button";
                x:{secondary_x}px; y:{}px; width:{secondary_width}px; height:{}px; visible:false;
                text:{{ text:"{label}"; align_x:Center; align_y:Center; size:18; }}
            }}"#,
                b.y, b.h
            ));
        }
        source.push('}');
        source
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrim_only_leaves_the_native_start_button_clickable() {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
        };
        let button = Rect {
            x: 1620.0,
            y: 997.0,
            w: 256.0,
            h: 40.0,
        };
        let layout = Layout { screen, button };
        let shade = layout.shade();
        let total: f32 = shade.iter().map(|rect| rect.w * rect.h).sum();
        assert_eq!(total + button.w * button.h, screen.w * screen.h);
        assert!(shade.iter().all(|rect| rect.x >= button.right()
            || rect.right() <= button.x
            || rect.y >= button.bottom()
            || rect.bottom() <= button.y));
    }

    #[test]
    fn a_ready_response_changes_the_primary_button_to_start() {
        assert_eq!(Gate::Waiting.copy().2, "그대로 시작");
        assert_eq!(Gate::Ready.copy().2, "시작");
        assert_eq!(Gate::Failed.copy().2, "그대로 시작");
    }
}
