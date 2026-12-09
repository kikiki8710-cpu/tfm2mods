use crate::{arena, arena_ui::button_text, log};
use mod_api_stable::{StableClient, UiEventKindV1};
use std::sync::Mutex;

const ROOT: &str = "body.tfm2_transport";
const SPEEDS: [(&str, f32); 6] = [("0.1배", 0.1), ("0.25배", 0.25), ("1배", 1.0),
    ("2배", 2.0), ("4배", 4.0), ("8배", 8.0)];

#[derive(Clone, Copy)]
struct Transport {
    end: usize,
    shown: usize,
    paused: bool,
    speed: usize,
    goal: Option<usize>,
    move_to: Option<usize>,
    resume: bool,
    loop_range: Option<(usize, usize)>,
    follow: bool,
    selected: usize,
    count: usize,
    drawn: Option<(usize, bool, usize, bool, usize)>,
}

const DEFAULT: Transport = Transport { end: 0, shown: 0, paused: false, speed: 2, goal: None,
    move_to: None, resume: false, loop_range: None, follow: false, selected: 0, count: 1, drawn: None };
static TRANSPORT: Mutex<Transport> = Mutex::new(DEFAULT);

pub(crate) fn reset(end: usize) {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    *state = Transport { end, speed: state.speed, follow: state.follow, ..DEFAULT };
}

#[cfg(feature = "showcase-capture")]
pub(crate) fn double_speed_for_capture() {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).speed = 3;
}

pub(crate) fn take_request() -> Option<(usize, bool)> {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    let tick = state.move_to.take()?;
    let rewind = tick < state.shown;
    if rewind { state.shown = 0; }
    state.goal = Some(tick);
    state.paused = true;
    log(format_args!("arena playback target={tick} rewind={rewind}"));
    Some((tick, rewind))
}

pub(crate) fn limit() -> usize {
    let state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    state.goal.map_or(state.end + 1, |tick| tick.max(1))
}

pub(crate) fn render_dt(at: usize, dt: f32) -> f32 {
    let state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    if let Some(goal) = state.goal {
        return if at >= goal { 0.0 } else { (dt * 8.0).min((goal - at) as f32 / 60.0) };
    }
    if state.paused { 0.0 } else { dt * SPEEDS[state.speed].1 }
}

pub(crate) fn report(tick: usize, count: usize) {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    if tick > state.end + 1 { return; }
    state.shown = tick.min(state.end);
    state.count = count.max(1);
    state.selected = state.selected.min(state.count - 1);
    if state.goal.is_some_and(|goal| tick >= goal) && state.resume {
        state.resume = false;
        state.paused = false;
        state.goal = None;
    }
    if let Some((start, end)) = state.loop_range.filter(|_| !state.paused && tick != usize::MAX) {
        if tick >= end {
            state.move_to = Some(start);
            state.resume = true;
        }
    }
}

#[cfg(feature = "sylas-showcase")]
pub(crate) fn loop_section(start: usize, end: usize) {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).loop_range = Some((start, end));
}

#[cfg(feature = "sylas-showcase")]
pub(crate) fn clear_loop() {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).loop_range = None;
}

pub(crate) fn follow_unit() -> Option<usize> {
    let state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    state.follow.then_some(state.selected)
}

pub(crate) fn selected_unit() -> usize {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).selected
}

pub(crate) fn displayed_tick() -> usize {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).shown
}

pub(crate) fn stop_follow() {
    TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).follow = false;
}

fn path(id: &str) -> String { format!("{ROOT}.{id}") }

fn seek_to(target: usize) {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    state.move_to = Some(target.min(state.end));
    state.resume = false;
}

fn seek_relative(delta: isize) {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    let baseline = state.move_to.or(state.goal).unwrap_or(state.shown);
    state.move_to = Some(baseline.saturating_add_signed(delta).min(state.end));
    state.resume = false;
}

fn toggle() {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    if state.shown >= state.end {
        state.move_to = Some(0);
        state.resume = true;
    } else {
        state.paused = !state.paused;
        state.goal = None;
    }
}

pub(crate) fn pause() {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    state.paused = true;
    state.resume = false;
}

fn speed() {
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    state.speed = (state.speed + 1) % SPEEDS.len();
}

pub(crate) fn setup(ctx: &mut StableClient<'_>) -> bool {
    if !ctx.ui_spawn_source("body", r#"tfm2_transport:color {
        x: 76px; y: 856px; width: 838px; height: 148px; visible: false;
        color: #161721f5; rounding: Uniform { rounding: 10; }
        #bar:slider { x: 14px; y: 17px; width: 516px; height: 17px; ratio: 0;
            background: Color { prop: { color: #434957ff; rounding: Uniform { rounding: 8; } } }
            foreground: Color { prop: { color: #74e0ceff; rounding: Uniform { rounding: 8; } } }
            view_min_ratio: 0.025;
        }
        #tick:text_edit { @"asset/base/style/main#text_edit";
            x: 545px; y: 8px; width: 112px; height: 36px; max_length: 5; align_y: Center;
            placeholder: "틱 이동";
            size: 17; padding: { left: 6px; right: 4px; top: 2px; bottom: 2px; }
        }
        #counter:label { @"asset/base/style/main#label";
            x: 671px; y: 8px; width: 153px; height: 37px; size: 18; align_y: Center;
        }
    }"#) { return false; }
    for (id, x, width, title) in [
        ("back60", 14, 72, "−60"), ("back1", 94, 64, "−1"), ("play", 167, 125, "멈춤"),
        ("next1", 301, 64, "+1"), ("next60", 374, 72, "+60"), ("speed", 455, 93, "1배"),
        ("follow", 557, 146, "따라가기"), ("actor", 712, 111, "시전자"),
    ] {
        if !ctx.ui_spawn_source(ROOT, &format!(r#"{id}:color_icon_button {{
            @"asset/base/style/main#tertiary_button"; x: {x}px; y: 57px; width: {width}px; height: 49px;
            text: {{ text: "{title}"; size: 17; align_x: Center; align_y: Center; }} }}"#)) { return false; }
    }
    for (id, delta) in [("back60", -60), ("back1", -1), ("next1", 1), ("next60", 60)] {
        ctx.ui_register_click(&path(id), "", move |_| seek_relative(delta));
    }
    ctx.ui_register_click(&path("play"), "", |_| toggle());
    ctx.ui_register_click(&path("speed"), "", |_| speed());
    ctx.ui_register_click(&path("follow"), "", |_| {
        let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
        state.follow = !state.follow;
        if state.follow {
            if let Some(pos) = crate::arena_range::position(state.selected) { crate::arena_placement::focus(pos); }
        }
    });
    ctx.ui_register_click(&path("actor"), "", |_| {
        let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
        state.selected = (state.selected + 1) % state.count;
        if state.follow {
            if let Some(pos) = crate::arena_range::position(state.selected) { crate::arena_placement::focus(pos); }
        }
    });
    ctx.ui_register_path_events(&path("tick"), |ctx| {
        if ctx.ui_current_event().is_some_and(|e| e.kind == Some(UiEventKindV1::TextEditComplete)) {
            if let Some(tick) = ctx.ui_text_edit_text(&path("tick")).and_then(|s| s.parse().ok()) { seek_to(tick); }
        }
    });
    true
}

pub(crate) fn update(ctx: &mut StableClient<'_>, show: bool) {
    let active = show && arena::playing();
    if ctx.ui_visible(ROOT) != Some(active) { ctx.ui_set_visible(ROOT, active); }
    if !active { return; }
    // Playback updates the slider's presentation too. Read pointer gestures
    // directly so those updates do not feed back into a new seek.
    static SLIDING: Mutex<Option<f64>> = Mutex::new(None);
    let mut sliding = SLIDING.lock().unwrap_or_else(|err| err.into_inner());
    let mouse = crate::arena_placement::pointer();
    if mouse.is_some_and(|((x, y), down)| !down && (60.0..930.0).contains(&x) && (154.0..856.0).contains(&y)) {
        let amount = if crate::arena_placement::shift_held() { 60 } else { 1 };
        if ctx.key_pressed("Space") { toggle(); }
        if ctx.key_pressed("Left") || ctx.key_pressed("ArrowLeft") { seek_relative(-amount); }
        if ctx.key_pressed("Right") || ctx.key_pressed("ArrowRight") { seek_relative(amount); }
        if ctx.key_pressed("Home") { seek_to(0); }
        if ctx.key_pressed("End") {
            let end = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner()).end;
            seek_to(end);
        }
    }
    let mut state = TRANSPORT.lock().unwrap_or_else(|err| err.into_inner());
    if let Some(((x, y), true)) = mouse {
        if sliding.is_some() || (90.0..=606.0).contains(&x) && (864.0..=908.0).contains(&y) {
            let ratio = f64::from(((x - 90.0) / 516.0).clamp(0.0, 1.0));
            *sliding = Some(ratio);
            ctx.ui_set_slider_ratio(&path("bar"), ratio);
            return;
        }
    } else if let Some(ratio) = sliding.take() {
        state.move_to = Some((ratio * state.end as f64).round() as usize);
        state.resume = false;
    }
    let shown = state.shown;
    let now = (shown, state.paused, state.speed, state.follow, state.selected);
    if state.drawn == Some(now) { return; }
    state.drawn = Some(now);
    ctx.ui_set_slider_ratio(&path("bar"), shown as f64 / state.end.max(1) as f64);
    ctx.ui_set_text(&path("counter"), &format!("{shown} / {}틱", state.end));
    button_text(ctx, &path("play"), if state.paused || shown >= state.end { "재생" } else { "멈춤" }, false);
    button_text(ctx, &path("speed"), SPEEDS[state.speed].0, false);
    button_text(ctx, &path("follow"), "따라가기", state.follow);
    button_text(ctx, &path("actor"), &if state.selected == 0 { "시전자".into() } else { format!("{}번", state.selected) }, false);
}
