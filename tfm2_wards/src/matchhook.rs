//! 경기 훅: 경기마다 와드 엔진을 만들고 매 틱 돌린다 + 와드를 박을 때 그림(LoopAnimation view effect)을 수명만큼 한 번 띄운다(v0.1.4).
//! 게임은 경기 계산을 여러 스레드에서 돌릴 수 있어 엔진은 스레드별(thread_local) — 한 스레드가 경기를 하나씩 순서대로 돈다고 본다(소환사 주문 모드와 같은 전제).
//! 엔진은 결정적(난수·시계 없음)이라 서버 미리 계산과 화면 재생이 같은 결과를 낸다.
//! 기록(tfm2_wards.log) = 경기마다 설정·준비·요약 한 줄씩(출처 종류/경기/세트 머리말 · 1 서버 미리 계산 · 2 화면 재생 · 3 관전 · 4 다시보기).
use crate::{sim::Sim, wards};
use mod_api_stable::{StableMatchHook, StableSim};
use std::cell::RefCell;

pub const TPS: usize = 60;
/// [팀][부시 안] — 부시 안 와드 = 반투명 그림(부시 안 챔피언처럼 · 12-10 유저)
const FX_NAME: [[&str; 2]; 2] = [["ward_blue_at", "ward_blue_bush_at"], ["ward_red_at", "ward_red_bush_at"]];
/// 그림 자리 = 칸 가운데 + 팀별로 좌우 조금(파랑 왼쪽 · 빨강 오른쪽 · 지도 좌표 1000 = 화면 1px). 실제 와드 자리(시야)는 칸 그대로.
/// 같은 칸에 두 팀 와드가 있으면 겹치지 않고 나란히 보인다(12-10 유저). 팀과 칸만으로 정해져 fog.rs 가 같은 값으로 인스턴스를 찾는다.
pub const SPREAD: i64 = 3000;
pub fn fx_pos(team: usize, cell: usize) -> (i64, i64) { let (x, y) = wards::center(cell); (x + if team == 0 { -SPREAD } else { SPREAD }, y) }

struct Run { eng: wards::Eng, ps: Vec<u64>, origin: String, fx_ok: u64, fx_fail: u64, pub_ver: u64, last_t: usize, served: u64 }
/// 화면에 보이는 경기의 시뮬인가(출처 2 화면 재생 · 3 관전 · 4 다시보기) — 그 시뮬의 와드 이력만 화면 안개로 보낸다
fn is_view(origin: &str) -> bool { matches!(origin.split('/').next(), Some("2" | "3" | "4")) }
/// 화면 안개 쪽에 이 경기 와드 이력을 넘긴다(바뀌었을 때만)
fn publish(run: &mut Run) {
    if !is_view(&run.origin) || run.pub_ver == run.eng.hist_ver { return; }
    let mut g = crate::fog::VIEW.lock().unwrap_or_else(|e| e.into_inner());
    let same = g.as_ref().map_or(false, |v| v.key == run.origin);
    if same { if let Some(v) = g.as_mut() { v.hist.clone_from(&run.eng.hist); } }
    else { *g = Some(crate::fog::ViewWards { key: run.origin.clone(), cache: run.eng.cache().clone(), hist: run.eng.hist.clone(), life: run.eng.life(), killed: vec![] }); }
    run.pub_ver = run.eng.hist_ver;
}
thread_local! { static RUN: RefCell<Option<Run>> = const { RefCell::new(None) }; }

fn origin_text(s: &Sim) -> String {
    s.origin().map(|o| format!("{}/{}/{}", o.kind, o.match_id as i64, o.set_index as i64)).unwrap_or_else(|| "?".into())
}
fn write(prefix: &str, body: &str) { for l in body.lines() { crate::log(&format!("{prefix} {l}")); } }
fn finish(r: &Run) {
    let mut out = String::new();
    wards::summary(&r.eng, &mut out);
    if r.eng.on { out.push_str(&format!("{{\"t\":\"wardfx\",\"ok\":{},\"fail\":{},\"tp_served\":{}}}\n", r.fx_ok, r.fx_fail, r.served)); }
    // 화면 안개(누적 · 게임 켠 뒤부터): 격자 함수가 불린 수 · 와드 칸을 밝힌 수
    use std::sync::atomic::Ordering::Relaxed;
    out.push_str(&format!("{{\"t\":\"wardfog\",\"calls\":{},\"lit\":{},\"kills\":{}}}\n", crate::fog::CALLS.load(Relaxed), crate::fog::LIT.load(Relaxed), crate::fog::KILLS.load(Relaxed)));
    write(&format!("{} end", r.origin), &out);
}

/// 12-10 와드 텔레포트: 소환사 주문 모드(tfm2_summoner_spells)가 GetProcAddress 로 찾아 매 틱 부른다 — 같은 스레드 = 같은 경기.
///   out 에 지금 서 있는 와드를 [팀 0/1, 지도 x, 지도 y(칸 가운데), 사라지는 틱] 으로 최대 cap 개 · 반환 = 개수.
///   tick = 부르는 쪽의 지금 틱 — 이 스레드 와드 엔진의 마지막 틱과 같거나 1 앞이 아니면(다른 경기·아직 시작 전) -1(부르는 쪽은 앞 목록을 그대로 둔다).
///   ⚠이름·인자를 바꾸면 소환사 주문 모드 src/wardlink.rs 도 같이(바꿀 땐 _v2 로 새로 내고 v1 은 남긴다).
#[no_mangle]
pub unsafe extern "C" fn tfm2_wards_points_v1(tick: u64, out: *mut [i64; 4], cap: usize) -> isize {
    std::panic::catch_unwind(|| {
        RUN.with(|r| {
            let Ok(mut g) = r.try_borrow_mut() else { return -1 };
            let Some(run) = g.as_mut() else { return -1 };
            let t = tick as usize;
            if !(t == run.last_t || t == run.last_t + 1) { return -1; }
            if !run.eng.on || run.eng.bad || out.is_null() { return 0; }
            let p = run.eng.points();
            let n = p.len().min(cap);
            for (k, &(team, x, y, until)) in p.iter().take(n).enumerate() { unsafe { *out.add(k) = [team as i64, x, y, if until == usize::MAX { -1 } else { until as i64 }]; } }
            run.served += 1;
            n as isize
        })
    }).unwrap_or(-1)
}

pub struct Match;
impl StableMatchHook for Match {
    fn on_match_start(&self, sim: &mut StableSim<'_>) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let s = Sim::new(sim);
            let n = s.n_players().min(16);
            let ps: Vec<u64> = (0..n as u64).collect();
            let eng = wards::Eng::new(n, TPS);
            let origin = origin_text(&s);
            RUN.with(|r| {
                let mut g = r.borrow_mut();
                if let Some(prev) = g.as_ref() { finish(prev); } // 앞 경기 요약(경기 끝 알림이 없어 다음 경기 시작 때)
                if eng.on { write(&format!("{origin} start"), &eng.cfgline); }
                *g = Some(Run { eng, ps, origin, fx_ok: 0, fx_fail: 0, pub_ver: u64::MAX, last_t: 0, served: 0 });
            });
        }));
    }
    fn on_match_tick(&self, sim: &mut StableSim<'_>, _seed: u64) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let s = Sim::new(sim);
            let t = s.tick_no();
            RUN.with(|r| {
                let mut g = r.borrow_mut();
                let Some(run) = g.as_mut() else { return };
                run.last_t = t;
                // 경기 출처는 시작 때 아직 비어 있을 수 있다(12-10 로그: 0/-1/-1) → 정해질 때까지 다시 읽는다
                if run.origin.starts_with("0/") || run.origin == "?" { let o = origin_text(&s); if !(o.starts_with("0/") || o == "?") { run.origin = o; } }
                if !run.eng.on || run.eng.bad { return; }
                let mut out = String::new();
                wards::tick(&mut run.eng, &s, &run.ps, t, &mut out);
                // 화면 경기면 와드 이력을 화면 안개로(자체 점검을 통과해 칸 표가 생긴 뒤부터 · 새 경기는 빈 이력으로 앞 경기 것을 바로 덮는다)
                if !run.eng.cache().is_empty() { publish(run); }
                // 그림: 와드를 박은 틱에 수명(틱)만큼 떠 있는 LoopAnimation 을 한 번만 띄운다 — 다시 띄우지 않으니 겹침·순서 바뀜이 없다.
                //   (v0.1.3 까지 1초마다 다시 띄움 → 화면 시계가 f32 로 1/60 을 더해 60틱 = 0.9999997초라 매번 몇 틱 겹쳐 반투명이 매초 진해졌다 ·
                //    RE\2026-12-10_화면-이펙트-재생구조.md) · 수명 전에 사라진 와드(한도 초과)는 fog.rs 가 화면 인스턴스를 끈다.
                //   시전자 = 주인 챔피언(죽었으면 같은 팀 산 챔피언) · 부시 칸 = 반투명 그림
                if run.eng.show {
                    let life = run.eng.life() as u64;
                    for k in 0..run.eng.wards.len() {
                        let (team, cell, owner, placed) = { let w = &run.eng.wards[k]; (w.team, w.cell, w.owner, w.fx_next) };
                        if placed != t || team > 1 { continue; }
                        let own = s.ent(run.ps[owner]);
                        let caster = if s.alive(own) { own } else { run.ps.iter().map(|&h| s.ent(h)).find(|&e| s.alive(e) && s.team_of_ent(e) == team as u64).unwrap_or(own) };
                        let (x, y) = fx_pos(team, cell);
                        let name = FX_NAME[team][run.eng.in_bush(cell) as usize];
                        if s.fx_at(name, caster, x.max(0) as u64, y as u64, life) { run.fx_ok += 1; } else { run.fx_fail += 1; }
                        run.eng.wards[k].fx_next = usize::MAX;
                    }
                }
                if !out.is_empty() { let sec = t / TPS; write(&format!("{} t={t} {:02}:{:02}", run.origin, sec / 60, sec % 60), &out); }
            });
        }));
    }
}
