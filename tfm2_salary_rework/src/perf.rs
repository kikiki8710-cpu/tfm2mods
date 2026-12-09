// 실적 할증 — 선수 개인 수상 기록(career_awards)에서 최근 N 시즌 점수를 더한다. (0.8.0b · 0.8.0 그대로 — 0x538/0x540 · 레코드 56B)
// 근거 = REPORT\tfm2_salary_rework\RE\2026-12-09_수상기록_squad_status_오프셋.md
//   Athlete +0x530 cap / +0x538 ptr / +0x540 len : Vec<AthleteAwardRecord>, 원소 56B
//     +0x00 scope 태그 u8 (0 = League, 1 = Tournament(국제대회 — 추정))
//     +0x18 year u64 · +0x30 category u8 (0 SetMvp, 1 RatingKing, 2 KillKing, 3 AssistKing, 4 SoloKillKing,
//                                          5 AllProFirst, 6 AllProSecond, 7 AllProThird, 8 PlayoffMvp, 9 FinalsMvp)
// ⚠팀 우승 자체는 Athlete 에 없다(대회 결과는 DB 에 Vec 으로 남지 않고 뉴스 안에만 — RE 같은 파일 §2).
//   그래서 이 할증은 「개인 수상」만 본다.

use super::{ptr_ok, rd_u64, readable, Cfg};

const ATH_AWARDS_PTR: usize = 0x538;
const ATH_AWARDS_LEN: usize = 0x540;
const REC_SIZE: usize = 56;
const REC_SCOPE: usize = 0x00;
const REC_YEAR: usize = 0x18;
const REC_CATEGORY: usize = 0x30;
const MAX_RECORDS: usize = 4096;

pub const CATEGORY_NAMES: [&str; 10] = [
    "award_set_mvp", "award_rating_king", "award_kill_king", "award_assist_king", "award_solo_kill_king",
    "award_all_pro_1", "award_all_pro_2", "award_all_pro_3", "award_playoff_mvp", "award_finals_mvp",
];

/// 최근 `c.perf_years` 시즌(올해 포함) 개인 수상 점수 합. 국제대회(Tournament) 수상은 × award_tournament_mult.
/// 기록을 못 읽으면 0.
pub unsafe fn premium(c: &Cfg, ath: usize, year: i32) -> (f64, u32) {
    if year <= 0 || !ptr_ok(ath) { return (0.0, 0); }
    let len = rd_u64(ath + ATH_AWARDS_LEN) as usize;
    if len == 0 || len > MAX_RECORDS { return (0.0, 0); }
    let p = rd_u64(ath + ATH_AWARDS_PTR) as usize;
    if !readable(p, len * REC_SIZE) { return (0.0, 0); }
    let lo = year - c.perf_years + 1;
    let mut sum = 0.0;
    let mut n = 0u32;
    for i in 0..len {
        let r = p + i * REC_SIZE;
        let y = rd_u64(r + REC_YEAR);
        if y > 10_000 { continue; }
        let y = y as i32;
        if y < lo || y > year { continue; }
        let cat = core::ptr::read_unaligned((r + REC_CATEGORY) as *const u8) as usize;
        if cat >= 10 { continue; }
        let scope = core::ptr::read_unaligned((r + REC_SCOPE) as *const u8);
        let mut w = c.award_points[cat];
        if scope == 1 { w *= c.award_tournament_mult; }
        sum += w;
        n += 1;
    }
    (sum, n)
}

pub fn describe() -> &'static str {
    "실적 할증 = 개인 수상 기록(career_awards) 최근 perf_years 시즌 점수 합 (팀 우승 자체는 게임이 선수에 기록하지 않아 미반영)"
}
