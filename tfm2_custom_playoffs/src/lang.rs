//! 화면 문구 언어 (v0.2.4 · 2026-12-02): 게임 언어가 한국어면 한국어, 그 밖(en·ja·de·vi)은 영어.
//! 판정 = 게임 i18n 샘플 문구에 한글이 있나(tfm2_summoner_spells·custom_tier 와 같은 방식). 클라이언트가 ~5초마다 다시 본다.
//! 서버 쪽 메시지(적용 결과·오류)도 같은 값을 읽는다(한 프로세스 · 싱글 플레이).
//! ⚠영어 글꼴에는 한글이 없어 □ 로 깨지므로 우리 문구는 반드시 게임 언어를 따라야 한다.
use mod_api_stable::StableClient;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering::Relaxed};

const SAMPLE: &str = "#asset/base/text/ui?main.champion_info.reset_tier";
static KO: AtomicU8 = AtomicU8::new(2); // 0 영어 · 1 한국어 · 2 아직 모름(→ 영어)
static GEN: AtomicU64 = AtomicU64::new(0); // 언어가 바뀔 때마다 +1

pub fn ko() -> bool {
    KO.load(Relaxed) == 1
}

/// 고정 문구 한/영
pub fn l(ko_s: &'static str, en: &'static str) -> &'static str {
    if ko() {
        ko_s
    } else {
        en
    }
}

#[cfg(test)]
pub fn set_ko(v: bool) {
    KO.store(u8::from(v), Relaxed);
}

pub fn gen() -> u64 {
    GEN.load(Relaxed)
}

/// 클라이언트 post_update 에서 매 프레임 부름(모를 때는 매번, 알면 ~5초마다)
pub fn poll(ctx: &mut StableClient<'_>, frame: u64) {
    if frame % 300 != 1 && KO.load(Relaxed) != 2 {
        return;
    }
    let Some(s) = ctx.i18n(SAMPLE) else { return };
    if s.is_empty() || s.starts_with('#') {
        return;
    }
    let v = if s.chars().any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c)) { 1 } else { 0 };
    if KO.swap(v, Relaxed) != v {
        GEN.fetch_add(1, Relaxed);
    }
}

/// 한/영 format!: `tr!("{n}팀", "{n} teams")` — 이름 붙은 자리표시자는 둘 다 같은 이름을 써야 한다.
#[macro_export]
macro_rules! tr {
    ($ko:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::lang::ko() { format!($ko $(, $arg)*) } else { format!($en $(, $arg)*) }
    };
}
