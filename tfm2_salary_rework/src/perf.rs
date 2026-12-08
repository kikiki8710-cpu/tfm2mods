// 실적 할증 (수상·우승) — 오프셋 RE 대기 중인 자리.
// 확정 전까지는 0 을 돌려준다(할증 없음).

pub unsafe fn premium(_db: usize, _ath: usize, _year: i32, _years: i32) -> f64 { 0.0 }

pub fn describe() -> &'static str { "실적 할증 미구현(수상·우승 기록 오프셋 확인 전) — 0 으로 계산" }
