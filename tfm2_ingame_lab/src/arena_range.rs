use crate::{arena::{Action, Position}, arena_placement::{self, Camera}, arena_ui::button_text};
use mod_api_stable::StableClient;
use std::sync::Mutex;

const ROOT: &str = "body.tfm2_range";
const COLORS: [&str; 4] = ["#f2c14ebc", "#7ed492bc", "#7ab4ffbc", "#ff8fe0bc"];

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Reading {
    pub pos: Position,
    pub range: [Option<(usize, usize)>; 4],
    pub hp: (usize, usize),
}

struct State {
    mask: u8,
    readings: Vec<Reading>,
    presented: Option<(u8, Reading, Camera, usize)>,
}

static STATE: Mutex<State> = Mutex::new(State { mask: 0, readings: Vec::new(), presented: None });

pub(crate) fn clear() {
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    state.readings.clear();
    state.presented = None;
}

pub(crate) fn update_readings(readings: Vec<Reading>) {
    STATE.lock().unwrap_or_else(|err| err.into_inner()).readings = readings;
}

pub(crate) fn position(index: usize) -> Option<Position> {
    STATE.lock().unwrap_or_else(|err| err.into_inner()).readings.get(index).map(|reading| reading.pos)
}

fn button(index: usize) -> String { format!("{ROOT}.button{index}") }
fn ring(index: usize) -> String { format!("{ROOT}.ring{index}") }

pub(crate) fn setup(ctx: &mut StableClient<'_>) -> bool {
    if !ctx.ui_spawn_source("body", r#"tfm2_range:empty {
        x: 60px; y: 60px; width: 870px; height: 960px; visible: false;
        #info:label { @"asset/base/style/main#label";
            x: 493px; y: 70px; width: 337px; height: 45px; size: 16; align_y: Center; }
    }"#) { return false; }
    for (index, color) in COLORS.into_iter().enumerate() {
        let x = 16 + 116 * index;
        if !ctx.ui_spawn_source(ROOT, &format!(r#"ring{index}:color {{
            color: {color}; back_color: #00000000; stroke: 2;
            ignore_event: true; visible: false; rounding: Uniform {{ rounding: 1000; }}
        }}"#)) || !ctx.ui_spawn_source(ROOT, &format!(r#"button{index}:color_icon_button {{
            @"asset/base/style/main#tertiary_button";
            x: {x}px; y: 70px; width: 109px; height: 42px;
        }}"#)) { return false; }
        ctx.ui_register_click(&button(index), "", move |_| {
            STATE.lock().unwrap_or_else(|err| err.into_inner()).mask ^= 1 << index;
        });
    }
    true
}

pub(crate) fn update(ctx: &mut StableClient<'_>, show: bool, index: usize, initial: Option<Position>) {
    if ctx.ui_visible(ROOT) != Some(show) { ctx.ui_set_visible(ROOT, show); }
    if !show { return; }
    let mut state = STATE.lock().unwrap_or_else(|err| err.into_inner());
    let mut reading = state.readings.get(index).copied().unwrap_or_default();
    if let Some(pos) = initial { reading.pos = pos; }
    let camera = arena_placement::camera();
    let updated = (state.mask, reading, camera, index);
    if state.presented == Some(updated) { return; }
    let change_mask = state.presented.is_none_or(|old| old.0 != state.mask);
    state.presented = Some(updated);
    let (x, y) = arena_placement::project(camera, reading.pos);
    let mut numbers = Vec::new();
    for (slot, action) in Action::ALL.into_iter().enumerate() {
        let enabled = state.mask & (1 << slot) != 0;
        if change_mask { button_text(ctx, &button(slot), action.name(), enabled); }
        let range = reading.range[slot].filter(|_| enabled);
        let clip = range.and_then(|(base, reach)| {
            let radius = reach as f32 / 1000.0 * camera.zoom * arena_placement::PIXELS_PER_UNIT;
            numbers.push(format!("{} {base}", action.name()));
            let cx = x - arena_placement::LEFT;
            let cy = y - arena_placement::TOP;
            (radius >= 1.0 && cx - radius >= 0.0 && cx + radius <= arena_placement::WIDTH
                && cy - radius >= 0.0 && cy + radius <= arena_placement::HEIGHT)
                .then_some((cx - radius, cy - radius, radius))
        });
        ctx.ui_set_visible(&ring(slot), clip.is_some());
        if let Some((x, y, radius)) = clip {
            let dia = radius * 2.0;
            ctx.ui_set_properties(&ring(slot), &format!("x: {x}px; y: {y}px; width: {dia}px; height: {dia}px; rounding: Uniform {{ rounding: {radius}; }}"));
        }
    }
    let label = if numbers.is_empty() { format!("체력 {} / {}", reading.hp.0, reading.hp.1) } else { numbers.join("  ") };
    ctx.ui_set_text(&format!("{ROOT}.info"), &label);
}
