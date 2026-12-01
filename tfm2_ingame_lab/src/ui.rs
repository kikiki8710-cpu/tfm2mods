use crate::skill;
use mod_api_stable::StableClient;
use std::sync::Mutex;

const POPUP: &str = "pause_ui.replay_popup";
const PANEL_ID: &str = "tfm2_ingame_lab";
const PANEL: &str = "pause_ui.replay_popup.tfm2_ingame_lab";
const SEED: &str = "pause_ui.replay_popup.tfm2_ingame_lab.seed";
const STATUS: &str = "pause_ui.replay_popup.tfm2_ingame_lab.status";
const CONTROLS: &str = include_str!("controls.ui");
const SKILL_PANEL: &str = "pause_ui.replay_popup.tfm2_ingame_lab_skill";
const SKILL_CONTROLS: &str = include_str!("skill_controls.ui");
const SKILL_HINT: &str = "pause_ui.replay_popup.tfm2_ingame_lab_skill.hint";
const DISTANCE: &str = "pause_ui.replay_popup.tfm2_ingame_lab_skill.distance";
const TIMING: &str = "pause_ui.replay_popup.tfm2_ingame_lab_skill.timing";
const LANES: [&str; 2] = [
    "pause_ui.replay_popup.tfm2_ingame_lab_skill.caster",
    "pause_ui.replay_popup.tfm2_ingame_lab_skill.target",
];

pub(crate) enum Request {
    Seed(u64),
    Skill(skill::Settings),
}

static PENDING: Mutex<Option<Request>> = Mutex::new(None);
static SETTINGS: Mutex<skill::Settings> = Mutex::new(skill::Settings {
    lanes: [0, 0], distance: 18, cast_seconds: 2,
});

pub(crate) fn take_request() -> Option<Request> {
    PENDING.lock().unwrap_or_else(|err| err.into_inner()).take()
}

fn read_seed(ctx: &StableClient<'_>) -> Result<Option<u64>, ()> {
    let text = ctx.ui_text_edit_text(SEED).ok_or(())?;
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let number = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16),
        None => text.parse(),
    };
    number.map(Some).map_err(|_| ())
}

fn queue_seed(ctx: &mut StableClient<'_>) {
    let seed = read_seed(ctx);
    *PENDING.lock().unwrap_or_else(|err| err.into_inner()) = seed.ok().flatten().map(Request::Seed);
    let status = match seed {
        Ok(Some(_)) => "다음 SET에 적용",
        Ok(None) => "원본 시드",
        Err(()) => "시드 형식 오류",
    };
    ctx.ui_set_text(STATUS, status);
}

fn read_number(ctx: &StableClient<'_>, path: &str, default: u64, max: u64) -> Option<u64> {
    let text = ctx.ui_text_edit_text(path)?;
    let text = text.trim();
    if text.is_empty() {
        return Some(default);
    }
    text.parse().ok().filter(|value| (1..=max).contains(value))
}

fn queue_skill(ctx: &mut StableClient<'_>) {
    let mut pending = PENDING.lock().unwrap_or_else(|err| err.into_inner());
    let Some(distance) = read_number(ctx, DISTANCE, 18, 90) else {
        *pending = None;
        ctx.ui_set_text(SKILL_HINT, "거리는 1~90 사이의 숫자로 입력하세요.");
        return;
    };
    let Some(cast_seconds) = read_number(ctx, TIMING, 2, 8) else {
        *pending = None;
        ctx.ui_set_text(SKILL_HINT, "시전 시간은 1~8초 사이의 숫자로 입력하세요.");
        return;
    };
    let mut settings = SETTINGS.lock().unwrap_or_else(|err| err.into_inner());
    settings.distance = distance;
    settings.cast_seconds = cast_seconds as usize;
    *pending = Some(Request::Skill(*settings));
    ctx.ui_set_text(STATUS, "스킬 시험 대기");
    ctx.ui_set_text(SKILL_HINT, "다시보기 버튼으로 시험할 SET을 선택하세요.");
}

fn show_lane(ctx: &mut StableClient<'_>, team: usize, lane: usize) {
    let name = skill::LANE_NAMES[lane];
    ctx.ui_set_properties(LANES[team], &format!(
        "text: {{ text: \"{name}  ›\"; font: \"asset/base/font/set/bold\"; size: 15; align_x: Center; align_y: Center; }}"
    ));
}

fn setup_skill(ctx: &mut StableClient<'_>) -> bool {
    if !ctx.ui_spawn_source(POPUP, SKILL_CONTROLS)
        || !ctx.ui_exists(SKILL_PANEL)
        || !ctx.ui_set_properties(POPUP, "height: 548px;")
    {
        return false;
    }
    let settings = *SETTINGS.lock().unwrap_or_else(|err| err.into_inner());
    for (team, path) in LANES.iter().enumerate() {
        show_lane(ctx, team, settings.lanes[team]);
        if !ctx.ui_register_click(path, "", move |ctx| {
            let mut settings = SETTINGS.lock().unwrap_or_else(|err| err.into_inner());
            let lane = (settings.lanes[team] + 1) % skill::LANE_NAMES.len();
            settings.lanes[team] = lane;
            show_lane(ctx, team, lane);
        }) {
            return false;
        }
    }
    ctx.ui_set_text_edit_text(DISTANCE, &settings.distance.to_string());
    ctx.ui_set_text_edit_text(TIMING, &settings.cast_seconds.to_string());
    if let Some(result) = skill::take_result() {
        let message = if result.hp_before == usize::MAX {
            "직전 시험에서 캐릭터를 배치하지 못했습니다.".to_owned()
        } else if result.sent {
            format!("스킬1 입력 완료  ·  대상 체력 {} → {}", result.hp_before, result.hp_after)
        } else {
            format!("스킬1 시전 불가  ·  대상 체력 {} → {}", result.hp_before, result.hp_after)
        };
        ctx.ui_set_text(SKILL_HINT, &message);
    }
    ctx.ui_register_click("pause_ui.replay_popup.tfm2_ingame_lab_skill.run", "", queue_skill)
}

pub(crate) fn update(ctx: &mut StableClient<'_>, enable_skill: bool) {
    if ctx.ui_visible(POPUP) != Some(true) {
        if take_request().is_some() {
            ctx.ui_set_text(STATUS, "적용 대기 없음");
        }
        return;
    }
    if ctx.ui_exists(PANEL) {
        return;
    }
    if ctx.ui_spawn_source(POPUP, CONTROLS)
        && ctx.ui_exists(PANEL)
        && ctx.ui_register_click("pause_ui.replay_popup.tfm2_ingame_lab.apply", "", queue_seed)
    {
        let skill_ready = enable_skill && setup_skill(ctx);
        crate::log(format_args!("B ui=ready skill={skill_ready}"));
    } else {
        // The popup can be rebuilt when a different match is selected.
        if ctx.ui_child_names(POPUP).iter().any(|name| name == PANEL_ID) {
            ctx.ui_set_text(STATUS, "실험실 조작을 초기화하지 못했습니다");
        }
    }
}
