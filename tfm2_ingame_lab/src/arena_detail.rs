use crate::arena::{self, Action, Aim, Cast, Unit, WORLD_SIZE};
#[cfg(feature = "sylas-showcase")]
use crate::arena::Scenario;
use crate::arena_placement;
#[cfg(feature = "sylas-showcase")]
use crate::{arena_native, arena_playback};
use crate::arena_ui::{self, Panel, PANEL, button_text};
use mod_api_stable::StableClient;

pub(crate) const ROOT: &str = "body.tfm2_scenario";
const UNIT_GROUP: &str = "units";
const CAST_GROUP: &str = "casts";
#[cfg(feature = "sylas-showcase")]
const SYLAS_GROUP: &str = "sylas";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Units,
    Casts,
    #[cfg(feature = "sylas-showcase")]
    Sylas,
}

#[cfg(feature = "sylas-showcase")]
fn sylas_available() -> bool { arena_native::known_champions().iter().any(|key| key == "sylas") }

fn path(id: &str) -> String { format!("{ROOT}.{id}") }

fn add(ctx: &mut StableClient<'_>, group: &str, id: &str, kind: &str, rect: (i32, i32, i32, i32), text: &str) -> bool {
    let (x, y, w, h) = rect;
    let (style, property) = match kind {
        "label" => ("label", format!("text: \"{text}\"; size: 21; align_y: Center;")),
        "text_edit" => ("text_edit", format!("placeholder: \"{text}\"; size: 20; max_length: 6; align_y: Center; padding: {{ left: 10px; right: 6px; top: 4px; bottom: 4px; }}")),
        _ => ("tertiary_button", format!("text: {{ text: \"{text}\"; size: 19; align_x: Center; align_y: Center; }}")),
    };
    let parent = if group.is_empty() { ROOT.to_owned() } else { path(group) };
    ctx.ui_spawn_source(&parent, &format!(r#"{id}:{kind} {{ @"asset/base/style/main#{style}";
        x: {x}px; y: {y}px; width: {w}px; height: {h}px; {property} }}"#))
}

pub(crate) fn setup(ctx: &mut StableClient<'_>) -> bool {
    if !ctx.ui_spawn_source("body", r#"tfm2_scenario:color {
        x: 970px; y: 72px; width: 890px; height: 936px;
        visible: false; color: #161721ff; rounding: Uniform { rounding: 14; }
        #units:empty { x: 0px; y: 0px; width: 890px; height: 936px; }
        #casts:empty { x: 0px; y: 0px; width: 890px; height: 936px; visible: false; }
    }"#) { return false; }

    #[cfg(feature = "sylas-showcase")]
    if !ctx.ui_spawn_source(ROOT, "sylas:empty { width: 890px; height: 936px; visible: false; }") {
        return false;
    }
    #[cfg(feature = "sylas-showcase")]
    let wide_tabs = !sylas_available();
    #[cfg(not(feature = "sylas-showcase"))]
    let wide_tabs = true;
    let (tab_width, casts_x) = if wide_tabs { (405, 455) } else { (260, 315) };
    let buttons = [
        ("", "units_tab", (30, 93, tab_width, 53), "시전자·허수아비"),
        ("", "casts_tab", (casts_x, 93, tab_width, 53), "시전 순서·전투"),
        #[cfg(feature = "sylas-showcase")]
        ("", "sylas_tab", (600, 93, 260, 53), "사일러스 궁 구경"),
        (UNIT_GROUP, "prev", (30, 169, 76, 50), "이전"),
        (UNIT_GROUP, "next", (784, 169, 76, 50), "다음"),
        (UNIT_GROUP, "add", (30, 243, 210, 48), "허수아비 추가"),
        (UNIT_GROUP, "remove", (254, 243, 155, 48), "삭제"),
        (UNIT_GROUP, "team", (423, 243, 161, 48), "적"),
        (UNIT_GROUP, "pick", (598, 243, 262, 48), "챔피언 고르기"),
        (UNIT_GROUP, "apply", (30, 551, 227, 49), "배치 적용"),
        (UNIT_GROUP, "reset", (490, 551, 370, 49), "기본 배치로"),
        (CAST_GROUP, "prev", (30, 169, 76, 50), "이전"),
        (CAST_GROUP, "next", (784, 169, 76, 50), "다음"),
        (CAST_GROUP, "add", (30, 243, 200, 49), "시전 추가"),
        (CAST_GROUP, "remove", (242, 243, 128, 49), "삭제"),
        (CAST_GROUP, "action", (382, 243, 230, 49), "스킬1"),
        (CAST_GROUP, "aim", (624, 243, 236, 49), "자동"),
        (CAST_GROUP, "minions", (30, 445, 307, 53), "미니언 나오기"),
        (CAST_GROUP, "apply", (353, 445, 205, 53), "순서 적용"),
        (CAST_GROUP, "default", (574, 445, 286, 53), "기본 시전 순서"),
        (CAST_GROUP, "run", (30, 559, 475, 56), "시전 순서 실행"),
        (CAST_GROUP, "advanced_rules", (521, 559, 339, 56), "규칙·모드 적용 시험"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "previous", (30, 250, 160, 48), "이전"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "next", (206, 250, 160, 48), "다음"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "loop", (387, 250, 473, 48), "궁만 되풀이"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "steal", (30, 345, 405, 58), "사일러스로 보기"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "original", (455, 345, 405, 58), "원본으로 보기"),
        ("", "back", (30, 848, 193, 43), "기본 화면"),
    ];
    let labels = [
        ("", "title", (30, 23, 830, 53), "스킬 실험실  /  상세 설정"),
        (UNIT_GROUP, "info", (125, 169, 635, 50), ""),
        (UNIT_GROUP, "level_label", (30, 328, 105, 45), "레벨"),
        (UNIT_GROUP, "hp_label", (428, 328, 105, 45), "체력"),
        (UNIT_GROUP, "x_label", (30, 414, 105, 45), "X 좌표"),
        (UNIT_GROUP, "y_label", (428, 414, 105, 45), "Y 좌표"),
        (UNIT_GROUP, "hint", (30, 483, 830, 45), "좌표 0~960000 · 시전자 레벨 0은 자동 · 체력 0은 최대"),
        (UNIT_GROUP, "distance_label", (277, 551, 114, 49), "기본 거리"),
        (UNIT_GROUP, "distance_info", (30, 664, 830, 48), ""),
        (CAST_GROUP, "info", (125, 169, 635, 50), ""),
        (CAST_GROUP, "tick_label", (30, 333, 105, 45), "시전 틱"),
        (CAST_GROUP, "target_label", (300, 333, 116, 45), "대상 번호"),
        (CAST_GROUP, "end_label", (587, 333, 105, 45), "끝 틱"),
        (CAST_GROUP, "hint", (30, 639, 830, 54), "60틱 = 1초 · 대상 0은 시전자 · 시전마다 쿨타임 초기화"),
        (CAST_GROUP, "event", (30, 687, 830, 46), ""),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "owner_label", (30, 172, 186, 54), "궁 주인"),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "owner", (30, 429, 830, 54), ""),
        #[cfg(feature = "sylas-showcase")]
        (SYLAS_GROUP, "hint", (30, 500, 830, 60), "챔피언 이름으로 검색합니다. 사일러스가 궁을 뺏고 다시 시전합니다."),
        ("", "status", (30, 731, 830, 84), ""),
    ];
    let fields = [
        (UNIT_GROUP, "level", (142, 328, 223, 45), "0~18"),
        (UNIT_GROUP, "hp", (540, 328, 320, 45), "0"),
        (UNIT_GROUP, "x", (142, 414, 223, 45), "480000"),
        (UNIT_GROUP, "y", (540, 414, 320, 45), "480000"),
        (UNIT_GROUP, "distance", (392, 551, 86, 49), "14000"),
        (CAST_GROUP, "tick", (141, 333, 130, 45), "60"),
        (CAST_GROUP, "target", (420, 333, 115, 45), "1"),
        (CAST_GROUP, "end", (693, 333, 167, 45), "700"),
    ];
    if !buttons.into_iter().all(|(group, id, rect, text)| add(ctx, group, id, "color_icon_button", rect, text))
        || !labels.into_iter().all(|(group, id, rect, text)| add(ctx, group, id, "label", rect, text))
        || !fields.into_iter().all(|(group, id, rect, text)| add(ctx, group, id, "text_edit", rect, text))
    { return false; }
    #[cfg(feature = "sylas-showcase")]
    if !ctx.ui_spawn_source(&path(SYLAS_GROUP), r#"query:text_edit { @"asset/base/style/main#text_edit";
        x: 216px; y: 172px; width: 644px; height: 54px; size: 20; align_y: Center; max_length: 38;
        padding: { left: 11px; right: 6px; top: 4px; bottom: 4px; } placeholder: "챔피언 검색";
    }"#) { return false; }

    ctx.ui_set_text_edit_text(&path("units.distance"), "14000");
    let handlers: &[(&str, fn(&mut StableClient<'_>))] = &[
        ("units_tab", |ctx| switch(ctx, Tab::Units)), ("casts_tab", |ctx| switch(ctx, Tab::Casts)),
        #[cfg(feature = "sylas-showcase")]
        ("sylas_tab", |ctx| switch(ctx, Tab::Sylas)),
        ("units.prev", |ctx| page_unit(ctx, false)), ("units.next", |ctx| page_unit(ctx, true)),
        ("units.add", add_dummy), ("units.remove", remove_dummy), ("units.team", toggle_team),
        ("units.pick", pick_champion), ("units.apply", |ctx| { change(ctx, Tab::Units, |panel| {
            arena_placement::focus(panel.scenario.units[panel.edit_unit].pos);
        }, true); }),
        ("units.reset", reset_positions), ("casts.prev", |ctx| page_cast(ctx, false)),
        ("casts.next", |ctx| page_cast(ctx, true)), ("casts.add", add_cast),
        ("casts.remove", remove_cast), ("casts.action", |ctx| cycle_cast(ctx, true)),
        ("casts.aim", |ctx| cycle_cast(ctx, false)), ("casts.minions", toggle_minions),
        ("casts.apply", |ctx| { change(ctx, Tab::Casts, |_| {}, false); }),
        ("casts.default", default_casts), ("casts.run", run), ("casts.advanced_rules", run_with_rules), ("back", back),
        #[cfg(feature = "sylas-showcase")]
        ("sylas.previous", |ctx| sylas_step(ctx, false)),
        #[cfg(feature = "sylas-showcase")]
        ("sylas.next", |ctx| sylas_step(ctx, true)),
        #[cfg(feature = "sylas-showcase")]
        ("sylas.steal", |ctx| sylas_run(ctx, false)),
        #[cfg(feature = "sylas-showcase")]
        ("sylas.original", |ctx| sylas_run(ctx, true)),
        #[cfg(feature = "sylas-showcase")]
        ("sylas.loop", sylas_loop),
    ];
    handlers.iter().all(|&(id, handler)| ctx.ui_register_click(&path(id), "", handler))
}

pub(crate) fn status(ctx: &mut StableClient<'_>, text: &str) { ctx.ui_set_text(&path("status"), text); }

pub(crate) fn report_event(ctx: &mut StableClient<'_>, panel: &mut Panel) {
    if panel.detail != Some(Tab::Casts) { return; }
    let next = arena::cast_report(panel.edit_cast);
    if next != panel.last_event {
        ctx.ui_set_text(&path("casts.event"), next.as_deref().unwrap_or(""));
        panel.last_event = next;
    }
}

pub(crate) fn open(ctx: &mut StableClient<'_>) {
    arena_ui::mutate(|panel| {
        panel.detail = Some(Tab::Units);
        panel.edit_unit = if panel.role == 0 { 0 } else { panel.dummy.min(panel.scenario.units.len() - 1) };
        if crate::arena::playing() { panel.request_preview(); }
        render(ctx, panel);
    });
    ctx.ui_set_visible(arena_ui::ROOT, false);
    ctx.ui_set_visible(ROOT, true);
}

fn switch(ctx: &mut StableClient<'_>, tab: Tab) {
    #[cfg(feature = "sylas-showcase")]
    if tab == Tab::Sylas && !sylas_available() { return; }
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    if let Some(old) = panel.detail.filter(|old| *old != tab) {
        if let Err(message) = read_values(ctx, panel, old) { status(ctx, message); return; }
        if old == Tab::Units { panel.request_preview(); }
    }
    panel.detail = Some(tab);
    if tab == Tab::Units && arena::playing() { panel.request_preview(); }
    render(ctx, panel);
}

fn back(ctx: &mut StableClient<'_>) {
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    if let Some(tab) = panel.detail {
        if let Err(message) = read_values(ctx, panel, tab) { status(ctx, message); return; }
        if tab == Tab::Units { panel.request_preview(); }
    }
    panel.detail = None;
    ctx.ui_set_visible(ROOT, false);
    ctx.ui_set_visible(arena_ui::ROOT, true);
    let distance = format!("{:.0}", panel.distance());
    ctx.ui_set_text_edit_text(&format!("{}.distance", arena_ui::ROOT), &distance);
}

fn read(ctx: &StableClient<'_>, id: &str, limit: usize) -> Option<usize> {
    ctx.ui_text_edit_text(&path(id))?.trim().parse::<usize>().ok().filter(|&value| value <= limit)
}

fn write(ctx: &mut StableClient<'_>, id: &str, value: impl ToString) {
    ctx.ui_set_text_edit_text(&path(id), &value.to_string());
}

fn read_values(ctx: &StableClient<'_>, panel: &mut Panel, tab: Tab) -> Result<(), &'static str> {
    match tab {
        Tab::Units => {
            let index = panel.edit_unit;
            let x = read(ctx, "units.x", WORLD_SIZE as usize).ok_or("X 좌표는 0~960000입니다.")?;
            let y = read(ctx, "units.y", WORLD_SIZE as usize).ok_or("Y 좌표는 0~960000입니다.")?;
            let level = read(ctx, "units.level", 18).ok_or("레벨은 0~18입니다.")?;
            let hp = read(ctx, "units.hp", 999_999).ok_or("체력은 0~999999입니다.")?;
            let unit = &mut panel.scenario.units[index];
            unit.pos = (x as u64, y as u64);
            unit.hp = hp;
            unit.level = if index == 0 { level } else { level.max(1) };
        }
        Tab::Casts => {
            let end = read(ctx, "casts.end", 36_000).filter(|&tick| tick >= 3).ok_or("끝 틱은 3~36000입니다.")?;
            if let Some(cast) = panel.scenario.casts.get_mut(panel.edit_cast) {
                let tick = read(ctx, "casts.tick", end - 1).filter(|&tick| tick >= 2).ok_or("시전 틱은 2 이상이고 끝 틱보다 작아야 합니다.")?;
                let target = read(ctx, "casts.target", panel.scenario.units.len() - 1).ok_or("존재하는 대상 번호를 입력하세요.")?;
                cast.tick = tick;
                cast.target = target;
            }
            panel.scenario.end_tick = end;
        }
        #[cfg(feature = "sylas-showcase")]
        Tab::Sylas => {
            let query = ctx.ui_text_edit_text(&path("sylas.query")).unwrap_or_default();
            if !query.trim().is_empty() {
                panel.showcase_owner = panel.find_owner(&query).ok_or("궁 주인 검색 결과가 없습니다.")?;
            }
        }
    }
    Ok(())
}

fn render(ctx: &mut StableClient<'_>, panel: &Panel) {
    let units = panel.detail == Some(Tab::Units);
    let casts = panel.detail == Some(Tab::Casts);
    ctx.ui_set_visible(&path(UNIT_GROUP), units);
    ctx.ui_set_visible(&path(CAST_GROUP), casts);
    button_text(ctx, &path("units_tab"), "시전자·허수아비", units);
    button_text(ctx, &path("casts_tab"), "시전 순서·전투", casts);
    #[cfg(feature = "sylas-showcase")]
    {
        let sylas = panel.detail == Some(Tab::Sylas);
        let available = sylas_available();
        ctx.ui_set_properties(&path("units_tab"), if available { "width: 260px;" } else { "width: 405px;" });
        ctx.ui_set_properties(&path("casts_tab"), if available { "x: 315px; width: 260px;" } else { "x: 455px; width: 405px;" });
        ctx.ui_set_visible(&path(SYLAS_GROUP), sylas);
        ctx.ui_set_visible(&path("sylas_tab"), available);
        button_text(ctx, &path("sylas_tab"), "사일러스 궁 구경", sylas);
        if sylas {
            button_text(ctx, &path("sylas.loop"), if panel.showcase_loop { "궁만 되풀이 · 켜짐" } else { "궁만 되풀이 · 꺼짐" }, panel.showcase_loop);
            ctx.ui_set_text(&path("sylas.owner"), &format!("선택한 궁 주인 · {}", panel.champion_name(&panel.showcase_owner)));
        }
    }
    if units {
        let index = panel.edit_unit;
        let name = panel.unit_name(index);
        let title = if index == 0 { format!("0 · 시전자 · {name}") } else { format!("{index} · 허수아비 · {name}") };
        ctx.ui_set_text(&path("units.info"), &title);
        let unit = &panel.scenario.units[index];
        button_text(ctx, &path("units.team"), if unit.team == 0 { "아군" } else { "적" }, unit.team == 0);
        ctx.ui_set_visible(&path("units.team"), index != 0);
        ctx.ui_set_visible(&path("units.remove"), index != 0);
        write(ctx, "units.level", unit.level);
        write(ctx, "units.hp", unit.hp);
        sync_coordinates(ctx, panel);
    } else if casts {
        let index = panel.edit_cast;
        let cast = panel.scenario.casts.get(index);
        let text = cast.map_or_else(|| "등록된 시전 없음".into(), |cast| format!("{} / {} · {}틱 · 대상 {}", index + 1, panel.scenario.casts.len(), cast.tick, cast.target));
        ctx.ui_set_text(&path("casts.info"), &text);
        for id in ["action", "aim", "remove", "tick", "tick_label", "target", "target_label"] {
            ctx.ui_set_visible(&path(&format!("casts.{id}")), cast.is_some());
        }
        if let Some(cast) = cast {
            button_text(ctx, &path("casts.action"), cast.action.name(), false);
            button_text(ctx, &path("casts.aim"), cast.aim.name(), false);
            write(ctx, "casts.tick", cast.tick);
            write(ctx, "casts.target", cast.target);
        }
        write(ctx, "casts.end", panel.scenario.end_tick);
        button_text(ctx, &path("casts.minions"), if panel.scenario.minions { "미니언 · 켜짐" } else { "미니언 · 꺼짐" }, panel.scenario.minions);
    }
}

pub(crate) fn sync_coordinates(ctx: &mut StableClient<'_>, panel: &Panel) {
    let unit = &panel.scenario.units[panel.edit_unit];
    write(ctx, "units.x", unit.pos.0);
    write(ctx, "units.y", unit.pos.1);
    let caster = panel.scenario.units[0].pos;
    let distance = (unit.pos.0 as f64 - caster.0 as f64).hypot(unit.pos.1 as f64 - caster.1 as f64);
    let warning = arena_placement::tower_warning(unit.pos, unit.team);
    ctx.ui_set_text(&path("units.distance_info"), &format!("시전자와 거리 {distance:.0}{warning}"));
}

fn change(ctx: &mut StableClient<'_>, tab: Tab, apply: impl FnOnce(&mut Panel), preview: bool) -> bool {
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return false };
    if let Err(message) = read_values(ctx, panel, tab) { status(ctx, message); return false; }
    apply(panel);
    if preview { panel.request_preview(); }
    render(ctx, panel);
    true
}

fn run_with_rules(ctx: &mut StableClient<'_>) {
    if change(ctx, Tab::Casts, |_| {}, false) {
        arena_ui::open_workbench(ctx, 5);
    }
}

fn page_unit(ctx: &mut StableClient<'_>, forward: bool) {
    change(ctx, Tab::Units, |panel| {
        let count = panel.scenario.units.len();
        panel.edit_unit = (panel.edit_unit + if forward { 1 } else { count - 1 }) % count;
    }, true);
}

fn add_dummy(ctx: &mut StableClient<'_>) {
    change(ctx, Tab::Units, |panel| {
        let count = panel.scenario.units.len();
        let red = panel.scenario.units.iter().filter(|unit| unit.team == 1).count();
        if count >= 10 { return; }
        let team = usize::from(red < 5);
        let (x, y) = panel.scenario.units[0].pos;
        let offset = if team == 1 { 20_000.0 } else { -20_000.0 };
        let pos = arena_placement::clamp((x as f32 + offset, y as f32 + 11_000.0 * count as f32));
        panel.scenario.units.push(Unit { name: "knight".into(), team, pos, level: 1, hp: 0 });
        panel.edit_unit = count;
        panel.dummy = count;
    }, true);
}

fn remove_dummy(ctx: &mut StableClient<'_>) {
    change(ctx, Tab::Units, |panel| {
        let index = panel.edit_unit;
        if index == 0 { return; }
        panel.scenario.units.remove(index);
        for cast in &mut panel.scenario.casts {
            if cast.target > index { cast.target -= 1; }
            else if cast.target == index { cast.target = 0; }
        }
        panel.edit_unit = index.min(panel.scenario.units.len() - 1);
        panel.dummy = panel.dummy.min(panel.scenario.units.len() - 1).max(1);
    }, true);
}

fn toggle_team(ctx: &mut StableClient<'_>) {
    change(ctx, Tab::Units, |panel| {
        let index = panel.edit_unit;
        if index == 0 { return; }
        let team = 1 - panel.scenario.units[index].team;
        if panel.scenario.units.iter().filter(|unit| unit.team == team).count() < 5 {
            panel.scenario.units[index].team = team;
        }
    }, true);
}

fn pick_champion(ctx: &mut StableClient<'_>) {
    if change(ctx, Tab::Units, |panel| {
        panel.role = usize::from(panel.edit_unit != 0);
        if panel.role == 1 { panel.dummy = panel.edit_unit; }
    }, false) {
        back(ctx);
        arena_ui::mutate(|_| {});
    }
}

fn reset_positions(ctx: &mut StableClient<'_>) {
    let Some(distance) = read(ctx, "units.distance", WORLD_SIZE as usize) else {
        status(ctx, "기본 거리는 0~960000입니다."); return;
    };
    change(ctx, Tab::Units, |panel| {
        panel.scenario.units[0].pos = (480_000, 480_000);
        let mut counts = [0usize; 2];
        for unit in panel.scenario.units.iter_mut().skip(1) {
            let n = counts[unit.team] as f32;
            let direction = if counts[unit.team] % 2 == 1 { -1.0 } else { 1.0 };
            let y = 480_000.0 + direction * (n / 2.0).ceil() * 9_000.0;
            let x = 480_000.0 + if unit.team == 1 { distance as f32 } else { -(distance as f32) };
            unit.pos = arena_placement::clamp((x, y));
            counts[unit.team] += 1;
        }
        arena_placement::reset_camera();
    }, true);
}

fn page_cast(ctx: &mut StableClient<'_>, forward: bool) {
    change(ctx, Tab::Casts, |panel| {
        let count = panel.scenario.casts.len();
        if count > 0 { panel.edit_cast = (panel.edit_cast + if forward { 1 } else { count - 1 }) % count; }
    }, false);
}

fn add_cast(ctx: &mut StableClient<'_>) {
    change(ctx, Tab::Casts, |panel| {
        if panel.scenario.casts.len() >= 24 { return; }
        let tick = panel.scenario.casts.last().map_or(60, |cast| cast.tick + 160).min(panel.scenario.end_tick - 1);
        panel.edit_cast = panel.scenario.casts.len();
        panel.scenario.casts.push(Cast { tick, action: Action::Skill, target: usize::from(panel.scenario.units.len() > 1), aim: Aim::Auto });
    }, false);
}

fn remove_cast(ctx: &mut StableClient<'_>) {
    arena_ui::mutate(|panel| {
        if panel.edit_cast < panel.scenario.casts.len() { panel.scenario.casts.remove(panel.edit_cast); }
        panel.edit_cast = panel.edit_cast.min(panel.scenario.casts.len().saturating_sub(1));
        render(ctx, panel);
    });
}

fn cycle_cast(ctx: &mut StableClient<'_>, action: bool) {
    change(ctx, Tab::Casts, |panel| {
        if let Some(cast) = panel.scenario.casts.get_mut(panel.edit_cast) {
            if action {
                let i = Action::ALL.iter().position(|&item| item == cast.action).unwrap_or(0);
                cast.action = Action::ALL[(i + 1) % Action::ALL.len()];
            } else {
                let i = Aim::ALL.iter().position(|&item| item == cast.aim).unwrap_or(0);
                cast.aim = Aim::ALL[(i + 1) % Aim::ALL.len()];
            }
        }
    }, false);
}

fn toggle_minions(ctx: &mut StableClient<'_>) {
    change(ctx, Tab::Casts, |panel| { panel.scenario.minions = !panel.scenario.minions; }, false);
}

fn default_casts(ctx: &mut StableClient<'_>) {
    arena_ui::mutate(|panel| {
        panel.scenario.end_tick = 700;
        panel.scenario.casts = [Action::Skill, Action::Skill2, Action::Ultimate].into_iter().enumerate().map(|(i, action)| {
            Cast { tick: 60 + i * 160, action, target: usize::from(panel.scenario.units.len() > 1), aim: Aim::Auto }
        }).collect();
        panel.edit_cast = 0;
        render(ctx, panel);
    });
}

fn run(ctx: &mut StableClient<'_>) {
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    if let Err(message) = read_values(ctx, panel, Tab::Casts) { status(ctx, message); return; }
    if panel.scenario.casts.iter().any(|cast| cast.tick >= panel.scenario.end_tick) {
        status(ctx, "모든 시전 틱은 끝 틱보다 작아야 합니다."); return;
    }
    panel.request_sequence();
}

#[cfg(feature = "sylas-showcase")]
fn sylas_step(ctx: &mut StableClient<'_>, forward: bool) {
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    if let Err(message) = read_values(ctx, panel, Tab::Sylas) { status(ctx, message); return; }
    if let Some(next) = panel.other_owner(forward) { panel.showcase_owner = next; }
    ctx.ui_set_text_edit_text(&path("sylas.query"), "");
    start_showcase(ctx, panel, panel.showcase_original);
}

#[cfg(feature = "sylas-showcase")]
fn sylas_run(ctx: &mut StableClient<'_>, original: bool) {
    let mut state = PANEL.lock().unwrap_or_else(|err| err.into_inner());
    let Some(panel) = state.as_mut() else { return };
    if let Err(message) = read_values(ctx, panel, Tab::Sylas) { status(ctx, message); return; }
    ctx.ui_set_text_edit_text(&path("sylas.query"), "");
    start_showcase(ctx, panel, original);
}

#[cfg(feature = "sylas-showcase")]
fn sylas_loop(ctx: &mut StableClient<'_>) {
    arena_ui::mutate(|panel| {
        panel.showcase_loop = !panel.showcase_loop;
        if !panel.showcase_loop {
            arena_playback::clear_loop();
        } else if arena::playing() {
            arena_playback::loop_section(145, showcase_end(&panel.showcase_owner) - 10);
        }
        render(ctx, panel);
    });
}

#[cfg(feature = "showcase-capture")]
pub(crate) fn poll_capture_request(ctx: &mut StableClient<'_>) {
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static INBOX: OnceLock<Option<PathBuf>> = OnceLock::new();
    static CHECKED: Mutex<Option<Instant>> = Mutex::new(None);
    let Some(inbox) = INBOX.get_or_init(|| std::env::var_os("TFM2_SHOWCASE_REQUEST").map(PathBuf::from)) else { return };
    let mut checked = CHECKED.lock().unwrap_or_else(|err| err.into_inner());
    if checked.is_some_and(|time| time.elapsed() < Duration::from_millis(120)) { return; }
    *checked = Some(Instant::now());
    let Ok(owner) = std::fs::read_to_string(inbox) else { return };
    let owner = owner.trim();
    if owner == "#roster" {
        if !sylas_available() {
            if arena::current().is_none() { arena_ui::toggle(ctx, true); }
            return;
        }
        let roster = arena_native::known_champions().join("\n");
        let _ = std::fs::write(inbox.with_extension("roster"), roster);
        let _ = std::fs::remove_file(inbox);
        return;
    }
    if owner == "sylas" || !arena_native::known_champions().iter().any(|name| name == owner) {
        if !sylas_available() && arena::current().is_none() { arena_ui::toggle(ctx, true); return; }
        crate::log(format_args!("arena capture unavailable owner={owner}"));
        let _ = std::fs::remove_file(inbox);
        return;
    }
    if !sylas_available() {
        if arena::current().is_none() { arena_ui::toggle(ctx, true); }
        return;
    }
    if std::fs::remove_file(inbox).is_err() { return; }
    if arena::current().is_none() { arena_ui::toggle(ctx, true); }
    arena_ui::mutate(|panel| {
        panel.detail = Some(Tab::Sylas);
        panel.showcase_owner = owner.to_owned();
        panel.showcase_loop = false;
        ctx.ui_set_visible(ROOT, true);
        start_showcase(ctx, panel, false);
        arena_playback::double_speed_for_capture();
    });
}

#[cfg(feature = "sylas-showcase")]
fn showcase_plan(owner: &str) -> (&'static str, usize, &'static [Action]) {
    use Action::{Attack, Skill, Skill2};
    let (kind, follow) = include_str!("arena_showcase.tsv").lines().find_map(|line| {
        let (key, details) = line.split_once('\t')?;
        if key != owner { return None; }
        let (kind, tick) = details.split_once('\t')?;
        Some((kind, tick.parse::<usize>().ok()?))
    }).unwrap_or(("fight", 225));
    let actions: &[Action] = match owner {
        "priest" | "bard" => &[Attack],
        "clown" | "goblin" | "gunner" | "magic_knight" | "poison_dart_hunter" | "siege_breaker"
        | "test_mod_twitch" | "test_mod_vayne" => &[Attack, Attack, Attack],
        _ => match kind {
            "cc" => &[Skill, Attack, Skill2],
            "ally" | "exec" => &[Attack, Skill],
            _ => &[Attack, Skill, Attack],
        },
    };
    let follow = match owner {
        "goblin" => 236,
        "test_mod_jhin" => 365,
        "priest" | "bard" => follow.max(390),
        "kaguya" => 435,
        "utsuho" => 540,
        _ => follow.max(215),
    };
    (kind, follow, actions)
}

#[cfg(feature = "sylas-showcase")]
fn showcase_end(owner: &str) -> usize {
    if owner == "utsuho" { 625 } else { 520 }
}

#[cfg(feature = "sylas-showcase")]
fn start_showcase(ctx: &mut StableClient<'_>, panel: &mut Panel, original: bool) {
    panel.showcase_original = original;
    let owner = panel.showcase_owner.as_str();
    let caster = if original { owner } else { "sylas" };
    let mut roles = ["archer", "ogre", "hammerer", "pyromancer", "shield_bearer"]
        .into_iter().filter(|&name| name != owner && name != caster);
    let ally = roles.next().unwrap();
    let primary = roles.next().unwrap();
    let dummy = if original { roles.next().unwrap() } else { owner };
    let backup = roles.next().unwrap();
    let (kind, follow, follow_up) = showcase_plan(owner);
    let target = match (owner, kind) {
        ("goblin", _) | (_, "ally") => 1,
        ("scarecrow" | "skeleton", _) => 2,
        (_, "exec") => 4,
        _ => 2,
    };
    let start = (447_000, 477_000);
    let ally_pos = if target == 1 { (420_000, 503_000) } else { (406_000, 518_000) };
    let (primary_pos, source_pos) = if owner == "ghost" {
        ((513_000, 497_000), (491_000, 467_000))
    } else {
        ((496_000, 481_000), (512_000, 440_000))
    };
    let backup_pos = match owner {
        "test_mod_twitch" | "test_mod_yone" | "cf_yone" | "wythm_braum" => (530_000, 484_000),
        _ if target == 4 => (483_000, 518_000),
        _ if kind == "area" => (518_000, 511_000),
        _ => (517_000, 529_000),
    };
    let end_tick = showcase_end(owner);
    let mut scenario = Scenario { end_tick, showcase: true, units: [
        (caster, 0, start, 8, 0),
        (ally, 0, ally_pos, 8, if target == 1 { 300 } else { 0 }),
        (primary, 1, primary_pos, 8, 0),
        (dummy, 1, source_pos, 8, 0),
        (backup, 1, backup_pos, 8, if target == 4 { 135 } else { 0 }),
    ].into_iter().map(|(name, team, pos, level, hp)| Unit { name: name.into(), team, pos, level, hp }).collect(),
        ..Scenario::default() };
    let aim = if original { Aim::Auto } else { Aim::Target };
    if !original {
        scenario.casts.push(Cast { tick: 60, action: Action::Ultimate, target: 3, aim });
    }
    if owner == "teemo_mod_teemo" {
        scenario.moves.push((205, 4, (499_000, 489_000)));
        scenario.moves.push((292, 4, backup_pos));
    }
    if owner == "goblin" {
        scenario.moves.push((190, 1, (450_000, 498_000)));
    }
    // Stolen ally spells resolve the wounded ally through Sylas's recast hook.
    let recast_target = if target == 1 && !original { 2 } else { target };
    scenario.casts.push(Cast { tick: 160, action: Action::Ultimate, target: recast_target, aim });
    for (index, &action) in follow_up.iter().enumerate() {
        let tick = follow + 56 * index;
        if tick + 30 < scenario.end_tick {
            scenario.casts.push(Cast { tick, action, target: 2, aim: Aim::Auto });
        }
    }
    arena_playback::stop_follow();
    arena_placement::frame(arena_placement::Camera { center: (471.0, 516.0), zoom: 0.76 });
    crate::log(format_args!("arena showcase owner={owner} original={original} plan={kind}"));
    arena::request(scenario, false);
    if panel.showcase_loop { arena_playback::loop_section(145, end_tick - 10); }
    render(ctx, panel);
}
