//! 내 팀 선발 5명(팀 기록 last_starting 순서 = 포지션 순서로 본다 — ⬜1호기에서 확인) + 이름.
//! 선례 = tfm2_detail_tactics roster.rs(계약 team_id 로 내 팀 소속 재확인).
use mod_api_stable::{ClientSceneKindV1, RecordKindV1 as R, StableClient};
use serde_json::Value;
use std::sync::Mutex;

/// (athlete_id, 이름) × 선발 순서
static STARTERS: Mutex<Vec<(u64, String)>> = Mutex::new(Vec::new());
pub fn starters() -> Vec<(u64, String)> { STARTERS.lock().unwrap_or_else(|e| e.into_inner()).clone() }

#[derive(Default)]
pub struct Roster { team: Option<usize>, refresh: u64 }
fn contract_team(text: &str) -> Option<u64> { serde_json::from_str::<Value>(text).ok()?.get("InContract")?.get("team_id")?.as_u64() }
impl Roster {
    pub fn tick(&mut self, ctx: &StableClient<'_>, frame: u64) {
        // 경기·밴픽 화면에서는 관리 DB 조회가 비어 있을 수 있다 — 관리 화면에서 읽은 명단을 유지
        if ctx.client_scene_kind() != Some(ClientSceneKindV1::Main) && !STARTERS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() { return; }
        let team = ctx.player_team_id();
        if team != self.team { self.team = team; self.refresh = 0; }
        let Some(team) = team else { return };
        if frame < self.refresh { return; }
        self.refresh = frame + 120;
        let Some(s) = ctx.record_get_json(R::Team, team, "last_starting") else { return };
        let Ok(Value::Array(a)) = serde_json::from_str::<Value>(&s) else { return };
        let mut out = vec![];
        for id in a.iter().filter_map(Value::as_u64).take(5) {
            if ctx.record_get_json(R::Athlete, id as usize, "contract").and_then(|s| contract_team(&s)) != Some(team as u64) { continue; }
            let nm = ctx.record_get_json(R::Athlete, id as usize, "name").and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.as_str().map(str::to_string)).unwrap_or_else(|| format!("#{id}"));
            out.push((id, nm));
        }
        let mut g = STARTERS.lock().unwrap_or_else(|e| e.into_inner());
        if *g != out { crate::log(&format!("선발 {:?}", out)); *g = out; }
    }
}
pub fn clear() { STARTERS.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
