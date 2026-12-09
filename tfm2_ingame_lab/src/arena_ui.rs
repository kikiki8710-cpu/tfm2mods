use crate::{arena::{self, Action, Aim, Cast, Position, Scenario}, arena_detail, arena_native,
    arena_placement::{self, Drag}, arena_playback, arena_range, log, workbench};
use mod_api_stable::{SceneKindV1, StableClient};
use std::sync::Mutex;

pub(crate) const ROOT: &str = "body.tfm2_arena";
const OPEN: &str = "body.tfm2_open_arena";
const MENU: [&str; 5] = ["body.logo", "body.icon", "body.line1", "body.line2", "body.buttons"];
const MENU_PANELS: [&str; 10] = ["mods_popup", "mod_diagnostics_popup", "load_popup", "credits_screen",
    "multiplayer_buttons", "host_new_popup", "delete_confirm", "mod_compat_popup", "disconnect_popup", "fade"];
const HINT: &str = "지도에서 위치를 끌어 옮긴 뒤 실행하세요.";
const FEATURES: [&str; 5] = ["스킬", "리플레이", "임의 경기", "규칙", "모드"];
const SIZE: usize = 12;
const CHOOSERS: [&str; 2] = ["caster", "dummy"];
const SKILLS: [&str; 4] = ["attack", "skill", "skill2", "ult"];

struct Champion {
    key: String,
    name: String,
    search: String,
    custom: bool,
}

pub(crate) struct Panel {
    roster: Vec<Champion>,
    pub scenario: Scenario,
    pub detail: Option<arena_detail::Tab>,
    pub edit_unit: usize,
    pub edit_cast: usize,
    #[cfg(feature = "sylas-showcase")]
    pub showcase_owner: String,
    #[cfg(feature = "sylas-showcase")]
    pub showcase_loop: bool,
    #[cfg(feature = "sylas-showcase")]
    pub showcase_original: bool,
    pub dummy: usize,
    pub role: usize,
    action: Action,
    filter: String,
    page: usize,
    results: Vec<usize>,
    dirty: bool,
    hidden: bool,
    last_status: Option<String>,
    pub last_event: Option<String>,
    roster_counts: (usize, usize),
    drawn_positions: Option<(Vec<Position>, arena_placement::Camera)>,
    drag: Drag,
}

pub(crate) static PANEL: Mutex<Option<Panel>> = Mutex::new(None);

impl Panel {
    pub fn request_preview(&self) {
        arena::request(self.scenario.clone(), true);
    }

    pub fn request_sequence(&self) {
        arena::request(self.scenario.clone(), false);
    }

    pub fn unit_name(&self, index: usize) -> &str {
        let Some(unit) = self.scenario.units.get(index) else { return "없음" };
        self.champion_name(&unit.name)
    }

    pub fn champion_name<'a>(&'a self, key: &'a str) -> &'a str {
        self.roster.iter().find(|champion| champion.key == key).map_or(key, |champion| &champion.name)
    }

    #[cfg(feature = "sylas-showcase")]
    pub fn find_owner(&self, value: &str) -> Option<String> {
        let value = value.trim().to_lowercase();
        if value.is_empty() { return None; }
        let valid = |champion: &&Champion| champion.key != "sylas";
        self.roster.iter().filter(valid).find(|champion| champion.key == value || champion.name.to_lowercase() == value)
            .or_else(|| self.roster.iter().filter(valid).find(|champion| champion.search.contains(&value)))
            .map(|champion| champion.key.clone())
    }

    #[cfg(feature = "sylas-showcase")]
    pub fn other_owner(&self, forward: bool) -> Option<String> {
        let choices: Vec<_> = self.roster.iter().filter(|entry| entry.key != "sylas").collect();
        let count = choices.len();
        let index = choices.iter().position(|entry| entry.key == self.showcase_owner)?;
        Some(choices[(index + if forward { 1 } else { count - 1 }) % count].key.clone())
    }

    pub fn distance(&self) -> f32 {
        let a = self.scenario.units[0].pos;
        let Some(b) = self.scenario.units.get(self.dummy).map(|unit| unit.pos) else { return 0.0 };
        (b.0 as f32 - a.0 as f32).hypot(b.1 as f32 - a.1 as f32) / 1000.0
    }

    fn filter(&mut self, search: String) {
        self.results = self.roster.iter().enumerate()
            .filter_map(|(i, champ)| champ.search.contains(&search).then_some(i)).collect();
        self.filter = search;
        self.page = 0;
        self.dirty = true;
    }
}

fn path(child: &str) -> String { format!("{ROOT}.{child}") }

pub(crate) fn open_workbench(ctx: &mut StableClient<'_>, feature: usize) {
    let state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_ref() else { return };
    let snapshot = workbench::snapshot(&panel.scenario, panel.action, panel.dummy);
    match workbench::open(feature, &snapshot) {
        Ok(()) if arena::playing() => arena_playback::pause(),
        Ok(()) => {}
        Err(error) => {
            log(format_args!("workbench open failed: {error}"));
            ctx.ui_set_text(&path("status"), error);
            arena_detail::status(ctx, error);
        }
    }
}

pub(crate) fn button_text(ctx: &mut StableClient<'_>, path: &str, text: &str, selected: bool) {
    let text = text.replace(['"', '\\'], "");
    let (bg, fg) = if selected { ("#d9f2edff", "#215d55ff") } else { ("#222631ff", "#eef2f5ff") };
    ctx.ui_set_properties(path, &format!(
        "btn: {{ color: {bg}; back_color: {bg}; }} text: {{ text: \"{text}\"; color: {fg}; font: \"asset/base/font/set/bold\"; size: 18; align_x: Center; align_y: Center; }}"
    ));
}

pub(crate) fn mutate(f: impl FnOnce(&mut Panel)) {
    if let Some(panel) = PANEL.lock().unwrap_or_else(|err| err.into_inner()).as_mut() {
        f(panel);
        panel.dirty = true;
    }
}

fn start(ctx: &mut StableClient<'_>) {
    let value = ctx.ui_text_edit_text(&path("distance")).unwrap_or_default();
    if let Some(panel) = PANEL.lock().unwrap_or_else(|err| err.into_inner()).as_mut() {
        let current = panel.distance();
        let input = value.trim();
        if panel.dummy >= panel.scenario.units.len() {
            ctx.ui_set_text(&path("status"), "상세 설정에서 허수아비를 추가하세요.");
            return;
        }
        if !input.is_empty() {
            let Some(distance) = input.parse::<u16>().ok().filter(|value| (0..=1360).contains(value)) else {
                ctx.ui_set_text(&path("status"), "거리는 0~1360 사이로 입력하세요.");
                return;
            };
            if f32::from(distance) != current.round() {
                let a = panel.scenario.units[0].pos;
                let b = panel.scenario.units[panel.dummy].pos;
                let direction = if current == 0.0 { (1.0, 0.0) } else {
                    ((b.0 as f32 - a.0 as f32) / (current * 1000.0),
                     (b.1 as f32 - a.1 as f32) / (current * 1000.0))
                };
                let scale = f32::from(distance) * 1000.0;
                panel.scenario.units[panel.dummy].pos = arena_placement::clamp((a.0 as f32 + direction.0 * scale,
                                                          a.1 as f32 + direction.1 * scale));
            }
        }
        ctx.ui_set_text_edit_text(&path("distance"), &format!("{:.0}", panel.distance()));
        panel.drag = Drag::default();
        let mut scenario = panel.scenario.clone();
        let cast_tick = 120.min(scenario.end_tick.saturating_sub(1));
        scenario.casts = vec![Cast { tick: cast_tick, action: panel.action, target: panel.dummy, aim: Aim::Auto }];
        arena::request(scenario, false);
    }
}

fn roster(ctx: &StableClient<'_>) -> Vec<Champion> {
    let base: Vec<_> = include_str!("arena_roster.txt").lines().collect();
    let mut keys: Vec<_> = base.iter().map(|key| key.to_string()).collect();
    keys.extend(ctx.champion_names());
    keys.extend_from_slice(arena_native::known_champions());
    keys.sort_unstable();
    keys.dedup();
    keys.retain(|s| !s.is_empty() && s.len() <= 100);
    let mut roster: Vec<_> = keys.into_iter().map(|key| {
        let name = ctx.i18n(&format!("#asset/base/text/champion?description.{key}.name"))
            .filter(|name| !name.is_empty() && !name.starts_with('#')).unwrap_or_else(|| key.clone());
        let search = format!("{} {}", key.to_lowercase(), name.to_lowercase());
        let custom = !base.contains(&key.as_str()) && !arena_native::base_champions().contains(&key);
        Champion { key, name, search, custom }
    }).collect();
    roster.sort_by(|a, b| a.name.cmp(&b.name));
    roster
}

pub(crate) fn toggle(ctx: &mut StableClient<'_>, open: bool) {
    mutate(|panel| {
        if !open { crate::arena_checkpoint::save(&panel.scenario, panel.action, panel.dummy); }
        panel.hidden = !open;
        panel.drag = Drag::default();
        panel.detail = None;
        if open { panel.request_preview(); } else { arena::close(); }
    });
    for item in MENU { ctx.ui_set_visible(item, !open); }
    ctx.ui_set_visible(OPEN, !open);
    ctx.ui_set_visible(ROOT, open);
    ctx.ui_set_visible(arena_detail::ROOT, false);
    ctx.ui_set_visible(arena_placement::ROOT, open);
    arena_placement::map_active(open);
}

fn setup(ctx: &mut StableClient<'_>) -> bool {
    let roster = roster(ctx);
    if roster.is_empty() || !ctx.ui_spawn_source("body", include_str!("arena.ui")) || !ctx.ui_exists(ROOT) {
        return false;
    }
    if !ctx.ui_spawn_source("body", include_str!("arena_placement.ui")) || !ctx.ui_spawn_source("body", r#"
        tfm2_open_arena:color_icon_button {
            @"asset/base/style/main#tertiary_button";
            x: 1740px; y: 28px; width: 152px; height: 38px;
            text: { text: "실험실 열기"; font: "asset/base/font/set/bold"; size: 17; align_x: Center; align_y: Center; }
        }
    "#) {
        return false;
    }
    if !ctx.ui_register_click(OPEN, "", |ctx| {
        crate::native_replay::cancel_title(ctx);
        toggle(ctx, true);
    }) { return false; }
    arena_placement::setup_markers(ctx);
    for (index, label) in FEATURES.into_iter().enumerate() {
        let x = index * 126;
        let button = path(&format!("tabs.feature{index}"));
        let source = format!(r#"feature{index}:color_icon_button {{
            @"asset/base/style/main#tertiary_button";
            x: {x}px; width: 118px; height: 46px;
        }}"#);
        if !ctx.ui_spawn_source(&path("tabs"), &source) { return false; }
        button_text(ctx, &button, label, index == 0);
        if index != 0 {
            ctx.ui_register_click(&button, "", move |ctx| {
                if index == 1 { crate::native_replay::open_title(ctx); }
                else { open_workbench(ctx, index); }
            });
        }
    }
    for idx in 0..SIZE {
        let x = idx % 3 * 280;
        let y = idx / 3 * 64;
        let source = format!(r#"champ{idx}:color_icon_button {{ @"asset/base/style/main#tertiary_button";
            x: {x}px; y: {y}px; width: 270px; height: 54px;
        }}"#);
        if !ctx.ui_spawn_source(&path("choices"), &source) { return false; }
        if !ctx.ui_register_click(&path(&format!("choices.champ{idx}")), "", move |_| {
            mutate(|panel| {
                if let Some(champion) = panel.results.get(panel.page * SIZE + idx) {
                    let role = if panel.role == 0 { 0 } else { panel.dummy };
                    if let Some(unit) = panel.scenario.units.get_mut(role) {
                        unit.name = panel.roster[*champion].key.clone();
                        panel.request_preview();
                    }
                }
            });
        }) { return false; }
    }
    for (role, button) in CHOOSERS.iter().enumerate() {
        ctx.ui_register_click(&path(button), "", move |_| mutate(|panel| panel.role = role));
    }
    for (action, button) in Action::ALL.into_iter().zip(SKILLS) {
        ctx.ui_register_click(&path(button), "", move |_| mutate(|panel| panel.action = action));
    }
    ctx.ui_register_click(&path("prev"), "", |_| mutate(|panel| panel.page = panel.page.saturating_sub(1)));
    ctx.ui_register_click(&path("next"), "", |_| mutate(|panel| {
        if (panel.page + 1) * SIZE < panel.results.len() { panel.page += 1; }
    }));
    ctx.ui_register_click(&path("run"), "", start);
    ctx.ui_register_click(&path("menu"), "", |ctx| toggle(ctx, false));
    ctx.ui_register_click(&path("placement"), "", |_| mutate(|panel| panel.request_preview()));
    ctx.ui_register_click(&path("advanced"), "", arena_detail::open);
    if !arena_detail::setup(ctx) || !arena_playback::setup(ctx) || !arena_range::setup(ctx) { return false; }
    let (scenario, action, dummy) = crate::arena_checkpoint::load().unwrap_or_else(|| (Scenario::default(), Action::Skill2, 1));
    let panel = Panel {
        results: (0..roster.len()).collect(), roster, role: 0, action,
        filter: String::new(), page: 0, dirty: true, hidden: true, last_status: None, last_event: None,
        roster_counts: (arena_native::known_champions().len(), arena_native::base_champions().len()),
        scenario, detail: None, edit_unit: 0, edit_cast: 0, dummy,
        #[cfg(feature = "sylas-showcase")]
        showcase_owner: "lancer".into(),
        #[cfg(feature = "sylas-showcase")]
        showcase_loop: true,
        #[cfg(feature = "sylas-showcase")]
        showcase_original: false,
        drawn_positions: None, drag: Drag::default(),
    };
    ctx.ui_set_text_edit_text(&path("distance"), &format!("{:.0}", panel.distance()));
    *PANEL.lock().unwrap_or_else(|err| err.into_inner()) = Some(panel);
    true
}

fn render(ctx: &mut StableClient<'_>, panel: &mut Panel) {
    for (role, button) in CHOOSERS.iter().enumerate() {
        let label = if role == 0 { "시전자".to_owned() } else { format!("허수아비 {}", panel.dummy) };
        let name = panel.unit_name(if role == 0 { 0 } else { panel.dummy });
        button_text(ctx, &path(button), &format!("{label} · {name}"), role == panel.role);
    }
    for (action, button) in Action::ALL.into_iter().zip(SKILLS) {
        button_text(ctx, &path(button), action.name(), action == panel.action);
    }
    let pages = panel.results.len().div_ceil(SIZE);
    let page = if pages == 0 { "검색 결과 없음".to_string() } else { format!("{} / {pages} 페이지", panel.page + 1) };
    ctx.ui_set_text(&path("page"), &page);
    for idx in 0..SIZE {
        let button = path(&format!("choices.champ{idx}"));
        let pick = panel.results.get(panel.page * SIZE + idx);
        ctx.ui_set_visible(&button, pick.is_some());
        if let Some(&pick) = pick {
            let champion = &panel.roster[pick];
            let caption = if champion.custom { format!("{} · 모드", champion.name) } else { champion.name.clone() };
            let index = if panel.role == 0 { 0 } else { panel.dummy };
            button_text(ctx, &button, &caption, panel.scenario.units.get(index).is_some_and(|unit| unit.name == champion.key));
        }
    }
    panel.dirty = false;
}

pub(crate) fn update(ctx: &mut StableClient<'_>) {
    if ctx.scene_kind() != Some(SceneKindV1::Title) || !ctx.ui_exists("body.buttons") {
        arena_placement::map_active(false);
        return;
    }
    if !ctx.ui_exists(ROOT) {
        let ready = setup(ctx);
        log(format_args!("arena ui ready={ready}"));
        if !ready { return; }
    }
    #[cfg(feature = "showcase-capture")]
    arena_detail::poll_capture_request(ctx);
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    arena_playback::update(ctx, !panel.hidden);
    if panel.hidden {
        arena_range::update(ctx, false, 0, None);
        let show = !crate::native_replay::title_pending() && ctx.ui_visible("body.buttons") == Some(true) && !MENU_PANELS.iter()
            .any(|item| ctx.ui_visible(&format!("body.{item}")) == Some(true));
        if ctx.ui_visible(OPEN) != Some(show) { ctx.ui_set_visible(OPEN, show); }
        return;
    }
    let sizes = (arena_native::known_champions().len(), arena_native::base_champions().len());
    if panel.roster_counts != sizes {
        panel.roster = roster(ctx);
        panel.roster_counts = sizes;
        panel.filter(panel.filter.clone());
    }
    let filter = ctx.ui_text_edit_text(&path("search")).unwrap_or_default().trim().to_lowercase();
    if filter != panel.filter {
        panel.filter(filter);
    }
    let editing = !arena::playing();
    let mut positions: Vec<_> = panel.scenario.units.iter().map(|unit| unit.pos).collect();
    let committed = panel.drag.update(&mut positions, editing);
    if ctx.ui_visible(arena_placement::ROOT) != Some(editing) {
        ctx.ui_set_visible(arena_placement::ROOT, editing);
    }
    if editing {
        let moved = !panel.scenario.units.iter().zip(&positions).all(|(unit, &pos)| unit.pos == pos);
        if moved {
            for (unit, &pos) in panel.scenario.units.iter_mut().zip(&positions) { unit.pos = pos; }
            arena::move_preview(&positions);
        }
        if moved || committed {
            ctx.ui_set_text_edit_text(&path("distance"), &format!("{:.0}", panel.distance()));
            if panel.detail == Some(arena_detail::Tab::Units) { arena_detail::sync_coordinates(ctx, panel); }
        }
        let camera = arena_placement::camera();
        if !panel.drawn_positions.as_ref().is_some_and(|last| last.0 == positions && last.1 == camera) {
            arena_placement::draw(ctx, &positions, camera);
            panel.drawn_positions = Some((positions, camera));
        }
    }
    let viewed = if editing { 0 } else { arena_playback::selected_unit() };
    arena_range::update(ctx, true, viewed, editing.then_some(panel.scenario.units[0].pos));
    if panel.dirty { render(ctx, panel); }
    arena_detail::report_event(ctx, panel);
    let status = arena::status();
    if status != panel.last_status {
        let text = status.as_deref().unwrap_or(HINT);
        ctx.ui_set_text(&path("status"), text);
        arena_detail::status(ctx, text);
        panel.last_status = status;
    }
}
