//! 화면 문구 언어(12-02 · 사용자 지시 「영어 대응」): 게임 언어가 한국어면 한국어, 그 밖(en·ja·de·vi)은 영어.
//! 판정 = 게임 i18n 샘플 문구에 한글이 있나(custom_tier·serpen 과 같은 방식) — 실행 중 옵션에서 언어를 바꿔도 ~5초 안에 따라간다.
//! ⚠우리 문구 언어를 게임과 맞춰야 한다: 영어 폰트에 한글을 쓰면 □ 로 깨진다(serpen 07-25 실측).
//! 포지션·챔피언 이름·확인/취소는 게임 번역을 그대로 쓴다(모든 게임 언어 지원) — 없을 때만 우리 문구.
use mod_api_stable::StableClient;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering::Relaxed};

const SAMPLE: &str = "#asset/base/text/ui?main.champion_info.reset_tier";
static KO: AtomicU8 = AtomicU8::new(2); // 0 영어 · 1 한국어 · 2 아직 모름(→ 영어)
static GEN: AtomicU64 = AtomicU64::new(0); // 언어가 바뀔 때마다 +1 (화면 쪽이 글자를 다시 쓰게)

pub fn ko() -> bool { KO.load(Relaxed) == 1 }
pub fn t(ko_s: &'static str, en: &'static str) -> &'static str { if ko() { ko_s } else { en } }
pub fn gen() -> u64 { GEN.load(Relaxed) }

/// post_update 에서(첫 프레임 + ~5초마다)
pub fn poll(ctx: &mut StableClient<'_>, frame: u64) {
    if frame % 300 != 1 && KO.load(Relaxed) != 2 { return; }
    let Some(s) = ctx.i18n(SAMPLE) else { return };
    if s.is_empty() || s.starts_with('#') { return; } // 아직 번역이 안 올라옴
    let v = if s.chars().any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c)) { 1 } else { 0 };
    if KO.swap(v, Relaxed) != v { GEN.fetch_add(1, Relaxed); crate::log(&format!("화면 언어: {}", if v == 1 { "한국어" } else { "영어" })); }
}

fn game(ctx: &mut StableClient<'_>, key: &str) -> Option<String> {
    ctx.i18n(key).filter(|s| !s.is_empty() && !s.starts_with('#'))
}
const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
const LANE_KO: [&str; 5] = ["탑", "정글", "미드", "바텀", "서포터"];
const LANE_EN: [&str; 5] = ["Top", "Jungle", "Mid", "Bottom", "Support"];
pub fn lane(ctx: &mut StableClient<'_>, r: usize) -> String {
    let r = r.min(4);
    game(ctx, &format!("#asset/base/text/ui?position.{}", LANES[r])).unwrap_or_else(|| t(LANE_KO[r], LANE_EN[r]).to_string())
}
pub fn champ(ctx: &mut StableClient<'_>, id: &str) -> String {
    game(ctx, &format!("#asset/base/text/champion?description.{id}.name")).unwrap_or_else(|| if ko() { crate::picks::champ_ko(id) } else { id.replace('_', " ") })
}
pub fn ok(ctx: &mut StableClient<'_>) -> String { game(ctx, "#asset/base/text/ui?common.ok").unwrap_or_else(|| t("확인", "OK").into()) }
pub fn cancel(ctx: &mut StableClient<'_>) -> String { game(ctx, "#asset/base/text/ui?common.cancel").unwrap_or_else(|| t("취소", "Cancel").into()) }
