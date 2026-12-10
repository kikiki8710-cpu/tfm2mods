//! 와드 엔진 (2026-12-10 · 시험용 · LAB_WARDS=1)
//! 메커니즘 = 게임 시야판(World 안 칸별 카운터)에 「칸에서 보이는 칸 목록」(게임이 맵 생성 때 만든 캐시)대로 +1 · 만료 때 −1.
//!   게임은 시야판을 매 틱 새로 만들지 않고 증분만 하므로(유닛이 칸에 들어오면 +1 · 나가면 −1) 우리 몫과 섞이지 않는다.
//!   개체 시야 상태(보임/모름)는 게임 build_visible_map 이 이 판으로 다시 계산 → 양 팀 AI 가 저절로 와드 시야를 쓴다.
//!   부시 규칙도 캐시 그대로(부시 안 와드 = 그 부시 + 바깥 · 부시 밖 와드 = 부시 안 못 봄).
//! 0.8.0 근거(정적 디스어셈 · 0x1ba8340~0x1ba83be remove 경로):
//!   시야판 World+0x10ba0 i32[2][30][30](side*0xe10 + y*0x78 + x*4) · 칸 유닛 수 World+0x127c0(같은 배치)
//!   캐시 World+0xb280 [[Vec<(u64 x,u64 y)>;30];30](원소 0x18 = {cap, ptr@+8, len@+0x10} · 행 0x2d0)
//! 판단 = 그 팀이 아는 것만(적 실제 위치 X · 시야로 본 마지막 위치·틱만). 용도:
//!   bush  = 부시 속 적에게 일방적으로 딜교 당하는 상황(사라진 적 · 안 보이는 적에게 맞음) → 가까이 있는 우리 선수가 그 부시에(12-10 개정)
//!   gank  = 안 보이는 적이 갈 수 있는 칸(마지막 위치에서 걸어서) × 우리 선수 근처 → 새로 밝혀지는 몫이 큰 칸
//!   obj   = 용·서펜트(살아 있음) 주변
//!   split = 혼자 떨어진 우리 선수 근처 위협에 가중
use crate::lab::Sim;
use std::fmt::Write;

const VIS: usize = 0x10ba0;
const CACHE: usize = 0xb280;
const CELL: i64 = 32000;
const WHY: [&str; 4] = ["bush", "gank", "obj", "split"];

fn envf(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
fn cell_of(x: i64, y: i64) -> usize { let cx = (x.max(0) / CELL).min(29) as usize; let cy = (y.max(0) / CELL).min(29) as usize; cy * 30 + cx }
fn cxy(c: usize) -> (i64, i64) { ((c % 30) as i64, (c / 30) as i64) }
fn cheb(a: usize, b: usize) -> i64 { let (ax, ay) = cxy(a); let (bx, by) = cxy(b); (ax - bx).abs().max((ay - by).abs()) }
fn center(c: usize) -> (i64, i64) { let (x, y) = cxy(c); (x * CELL + CELL / 2, y * CELL + CELL / 2) }

struct Ward { team: usize, cell: usize, until: usize, why: usize, owner: usize, revealed: u64, ent: u64 }

// ── 미니언 와드(12-10 시험 · LAB_WARDS_MINION=1) — 와드를 「움직이지 않는 미니언」 개체로 세운다 ──
// 함수·오프셋 = 0.8.0 정식(tfm2_cannon_minion src\game.rs · MIG manifest tfm2_inhibitor 「ver 0.8.0」 값과 같음)
const RVA_ENTITY_CLONE: usize = 0x1c52a30; // <Entity as Clone>::clone(out, &src)
const RVA_ADD_ENTITY: usize = 0x1c02750;   // World::add_entity(World, &mut Entity /*move*/) -> id
const W_DENSE_PTR: usize = 0x800; const W_DENSE_LEN: usize = 0x808; const ENT_STRIDE: usize = 0x788;
const E_TEAM: usize = 0x8; const E_KIND: usize = 0xC8; const E_MN_GOLD: usize = 0x110; const E_HP: usize = 0x6F0;
const KIND_MINION: u32 = 3;
const M_OK: usize = 0; const M_FAIL: usize = 1; const M_DEAD: usize = 2; const M_DRIFT: usize = 3; const M_KILLFAIL: usize = 4; const M_VISOK: usize = 5; const M_VISBAD: usize = 6;

pub struct Eng {
    pub on: bool, team: Option<u64>, tps: usize, ready: bool, bad: bool,
    modes: [bool; 4],
    life: usize, recharge: usize, max_charges: u32, range: i64, chase_r: i64, thresh: f64, gap: usize, max_own: usize,
    cache: Vec<Vec<usize>>, wall: Vec<bool>, bush: Vec<u16>,
    /// 12-10 와드 시야(모드 v0.1.3 과 같음): 칸 시야 중 칸 가운데끼리 거리 ≤ wradius 칸 · wradius < 0 = 칸 시야 그대로(챔피언과 같음)
    wview: Vec<Vec<usize>>, wradius: f64,
    teams: Vec<usize>, home: Vec<(i64, i64)>,
    charges: Vec<u32>, next_charge: Vec<usize>, next_ok: Vec<usize>, next_strat: Vec<usize>,
    wards: Vec<Ward>, wgrid: [Vec<u16>; 2],
    seen: [Vec<(usize, i64, i64)>; 2], seen2: [Vec<(i64, i64)>; 2], prev_vis: [Vec<bool>; 2], prev_pos: Vec<(i64, i64)>, vmax: [i64; 2],
    weight: [Vec<f64>; 2],
    objs: Vec<u64>,
    placed: [[u64; 4]; 2], revealed: [[u64; 4]; 2], vis_ticks: [u64; 2],
    bstat: [[u64; 4]; 2], // 부시(12-10 개정): [① 적이 부시 옆에서 사라짐 · ② 안 보이는 적에게 맞음 · ①로 설치 · ②로 설치]
    bush_near: i64, bush_mem: usize, bush_range: i64, hurt_mode: u8, // 0 끔 · 1 엄격(4칸 안 보이는 적 없음) · 2 넓힘(보이는 적과 싸우는 중이어도 · 3차 12-10)
    suspect: Vec<(usize, u16, usize, usize)>, // (팀, 부시 번호, 의심 끝 틱, 출처 0=사라짐 1=맞음)
    prev_hp: Vec<i64>, hurt_cd: Vec<usize>,
    minion: bool, mstat: [u64; 7], // [세움, 못 세움, 수명 전 죽음(적이 부숨), 밀려나 되돌림, 없애기 실패, 세운 뒤 시야 켜짐, 안 켜짐]
    zombies: Vec<(u64, usize)>,     // 없애라고 피해를 준 개체(핸들, 틱) — 2틱 뒤에도 살아 있으면 실패
    mdbg: bool,                     // LAB_WARDS_MDBG=1: 처음 와드 3개의 4틱 진단
    // 12-10 설정 파일(LAB_WARDS_CFG)로 옮긴 값 — 기본값 = 그 전 하드코딩 값(결과 비트 동일)
    min_gap: usize,
    /// 12-10(유저 「와드 설정을 설정 파일로 이것저것」): 그동안 박혀 있던 값 — 기본값 = 그 전 값(결과 비트 동일)
    think: usize, base_bush: f64, base_other: f64, spread_w: f64, lost_lead: i64,                                   // 와드 사이 최소 간격(모든 와드)
    s_start: usize, s_min_hp: i64, s_no_enemy: i64, s_keep_bush: bool, s_mem: usize, // 전략 와드 조건
    s_near: i64, s_lone: i64, s_w_near: f64, s_w_lone: f64, s_w_far: f64, s_obj_r: i64, s_obj_w: f64, // 전략 와드 칸 점수
    b_lost_r: i64, b_hurt_vis: i64, b_hurt_lost_r: i64, b_hurt_mem: usize, b_hurt_bush_r: i64, b_hurt_cd: usize, // 부시 와드 신호
    cfgline: String,
}

/// 와드 설정 읽기: 설정 파일(LAB_WARDS_CFG · JSON + 주석 · 소환사 주문 설정과 같은 문법) → 그 위에 환경변수(LAB_WARDS_*)가 있으면 덮는다.
/// 거리 단위 = 와드 칸(시야판 한 칸 = 32000 · 30×30 맵) — 소환사 주문 설정의 칸(12000)과 다르다.
struct Cr { map: std::collections::BTreeMap<String, crate::spcfg::Val>, used: std::collections::BTreeMap<String, String>, env: Vec<String> }
impl Cr {
    fn f(&mut self, key: &str, env: &str, d: f64) -> f64 {
        use crate::spcfg::Val;
        let mut v = match self.map.get(key) { Some(Val::Num(x)) => *x, Some(Val::Bool(b)) => if *b { 1.0 } else { 0.0 }, _ => d };
        if !env.is_empty() { if let Some(x) = std::env::var(env).ok().and_then(|s| s.trim().parse::<f64>().ok()) { v = x; self.env.push(env.into()); } }
        self.used.insert(key.into(), format!("{v}")); v
    }
    fn b(&mut self, key: &str, env: &str, d: bool) -> bool { self.f(key, env, if d { 1.0 } else { 0.0 }) != 0.0 }
}

impl Eng {
    /// 12-10 와드 텔레포트(소환사 주문 엔진에 넘김): 지금 서 있는 와드 (팀, 칸 가운데 x, y, 사라지는 틱)
    pub fn points(&self) -> Vec<crate::spells::WardPt> { self.wards.iter().map(|w| { let (x, y) = center(w.cell); crate::spells::WardPt { team: w.team as u64, x, y, until: w.until } }).collect() }
    pub fn new(n: usize, tps: usize) -> Self {
        let path = std::env::var("LAB_WARDS_CFG").ok().filter(|p| !p.is_empty());
        let (map, error) = match &path {
            None => (Default::default(), None),
            Some(p) => match std::fs::read_to_string(p) { Ok(t) => match crate::spcfg::parse(&t) { Ok(m) => (m, None), Err(e) => (Default::default(), Some(format!("{p}: {e} — 기본값 사용"))) }, Err(e) => (Default::default(), Some(format!("{p}: 못 읽음({e}) — 기본값 사용"))) },
        };
        let mut c = Cr { map, used: Default::default(), env: vec![] };
        // 켜기: LAB_WARDS 가 있거나, 설정 파일이 있고 enabled 가 false 가 아님
        let enabled = c.b("enabled", "", true);
        let on = std::env::var("LAB_WARDS").is_ok() || (path.is_some() && enabled);
        let team_f = c.f("team", "LAB_WARDS_TEAM", -1.0);
        let team = if team_f < 0.0 { None } else { Some(team_f.round() as u64) };
        let mut modes = [false; 4];
        let envm = std::env::var("LAB_WARDS_MODES").ok();
        for (k, w) in WHY.iter().enumerate() {
            modes[k] = c.b(&format!("use.{w}"), "", true);
            if let Some(ms) = &envm { modes[k] = ms.split(',').any(|m| m.trim() == *w); c.used.insert(format!("use.{w}"), format!("{}", modes[k])); }
        }
        if envm.is_some() { c.env.push("LAB_WARDS_MODES".into()); }
        let tk = |s: f64| (s * tps as f64).round().max(0.0) as usize;
        let cells = |k: f64| (k * CELL as f64) as i64;
        let life = tk(c.f("ward.life_s", "LAB_WARDS_LIFE", 60.0)); let recharge = tk(c.f("charge.recharge_s", "LAB_WARDS_RECHARGE", 40.0));
        let max_charges = c.f("charge.max", "LAB_WARDS_CHARGES", 2.0).round().max(0.0) as u32;
        let max_own = c.f("ward.max_per_player", "LAB_WARDS_MAXOWN", 2.0).round().max(1.0) as usize;
        let min_gap = tk(c.f("ward.min_gap_s", "", 1.0));
        let think = tk(c.f("strategic.think_every_s", "", 0.5)).max(1);
        let base_bush = c.f("strategic.base_score_bush", "", 0.01); let base_other = c.f("strategic.base_score_other", "", 0.001);
        let spread_w = c.f("strategic.unseen_enemy_weight", "", 3.0);
        let lost_lead = tk(c.f("bush.lost.lead_s", "", 0.33)) as i64;
        let wradius = c.f("ward.vision_radius_cells", "LAB_WARDS_VRADIUS", 2.0);
        let range = cells(c.f("strategic.range_cells", "LAB_WARDS_RANGE", 2.5)); let thresh = c.f("strategic.min_score", "LAB_WARDS_THRESH", 0.25);
        let gap = tk(c.f("strategic.gap_s", "LAB_WARDS_GAP", 8.0));
        let s_start = tk(c.f("strategic.start_after_s", "", 20.0)); let s_min_hp = c.f("strategic.min_hp_pct", "", 40.0).round() as i64;
        let s_no_enemy = c.f("strategic.no_visible_enemy_within", "", 6.0).round() as i64; let s_keep_bush = c.b("strategic.keep_one_for_bush", "", true);
        let s_mem = tk(c.f("strategic.enemy_memory_s", "", 25.0));
        let s_near = c.f("strategic.near_ally_cells", "", 6.0).round() as i64; let s_lone = c.f("strategic.lone_if_no_ally_within", "", 10.0).round() as i64;
        let s_w_near = c.f("strategic.weight_near_ally", "", 1.0); let s_w_lone = c.f("strategic.weight_near_lone_ally", "", 2.0); let s_w_far = c.f("strategic.weight_elsewhere", "", 0.25);
        let s_obj_r = c.f("strategic.objective_radius", "", 4.0).round() as i64; let s_obj_w = c.f("strategic.objective_weight", "", 0.012);
        let bush_near = c.f("bush.ally_within", "LAB_WARDS_BUSH_NEAR", 3.0).round() as i64; let bush_mem = tk(c.f("bush.suspect_s", "LAB_WARDS_BUSH_MEM", 5.0));
        let bush_range = cells(c.f("bush.range_cells", "LAB_WARDS_BUSH_RANGE", 4.0));
        let b_lost_r = c.f("bush.lost.bush_within", "", 2.0).round() as i64;
        let hurt_mode = c.f("bush.hurt.mode", "LAB_WARDS_HURT", 1.0).round().clamp(0.0, 2.0) as u8;
        let b_hurt_vis = c.f("bush.hurt.no_visible_enemy_within", "", 4.0).round() as i64; let b_hurt_lost_r = c.f("bush.hurt.lost_enemy_within", "", 6.0).round() as i64;
        let b_hurt_mem = tk(c.f("bush.hurt.lost_enemy_memory_s", "", 10.0)); let b_hurt_bush_r = c.f("bush.hurt.bush_within", "", 3.0).round() as i64;
        let b_hurt_cd = tk(c.f("bush.hurt.cooldown_s", "", 0.5));
        let minion = c.b("experimental.minion_ward", "LAB_WARDS_MINION", false);
        let unknown: Vec<String> = c.map.keys().filter(|k| !c.used.contains_key(*k) && !k.split('.').any(|p| p.starts_with('_'))).cloned().collect();
        if on {
            if let Some(e) = &error { println!("LAB 와드 설정 오류: {e}"); }
            if !unknown.is_empty() { println!("LAB 와드 설정: 모르는 키(무시함) {:?}", unknown); }
            if let Some(p) = &path { if error.is_none() { println!("LAB 와드 설정 {p}{}", if c.env.is_empty() { String::new() } else { format!(" (환경변수가 덮음: {})", c.env.join(",")) }); } }
        }
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let cfgline = format!("{{\"t\":\"wardcfg\",\"path\":\"{}\",\"error\":\"{}\",\"unknown\":[{}],\"env\":[{}],\"v\":{{{}}}}}",
            esc(path.as_deref().unwrap_or("")), esc(error.as_deref().unwrap_or("")),
            unknown.iter().map(|k| format!("\"{}\"", esc(k))).collect::<Vec<_>>().join(","),
            c.env.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(","),
            c.used.iter().map(|(k, v)| format!("\"{}\":\"{}\"", esc(k), esc(v))).collect::<Vec<_>>().join(","));
        Eng {
            on, team, tps, ready: false, bad: false, modes,
            life, recharge, max_charges,
            range, chase_r: (envf("LAB_WARDS_CHASE", 5.0) * CELL as f64) as i64,
            thresh, gap, max_own,
            min_gap, think, base_bush, base_other, spread_w, lost_lead, s_start, s_min_hp, s_no_enemy, s_keep_bush, s_mem, s_near, s_lone, s_w_near, s_w_lone, s_w_far, s_obj_r, s_obj_w,
            b_lost_r, b_hurt_vis, b_hurt_lost_r, b_hurt_mem, b_hurt_bush_r, b_hurt_cd, cfgline,
            cache: vec![], wview: vec![], wradius, wall: vec![], bush: vec![], teams: vec![], home: vec![(0, 0); n],
            charges: vec![0; n], next_charge: vec![0; n], next_ok: vec![0; n], next_strat: vec![0; n],
            wards: vec![], wgrid: [vec![0; 900], vec![0; 900]],
            seen: [vec![(0, 0, 0); n], vec![(0, 0, 0); n]], seen2: [vec![(0, 0); n], vec![(0, 0); n]], prev_vis: [vec![false; n], vec![false; n]], prev_pos: vec![(0, 0); n], vmax: [0; 2],
            weight: [vec![0.0; 900], vec![0.0; 900]], objs: vec![],
            placed: [[0; 4]; 2], revealed: [[0; 4]; 2], vis_ticks: [0; 2], bstat: [[0; 4]; 2],
            bush_near, bush_mem, bush_range, hurt_mode,
            suspect: vec![], prev_hp: vec![0; n], hurt_cd: vec![0; n],
            minion, mstat: [0; 7], zombies: vec![],
            mdbg: std::env::var("LAB_WARDS_MDBG").is_ok(),
        }
    }
    fn uses(&self, team: usize) -> bool { self.team.map_or(true, |t| t as usize == team) }
    unsafe fn vis_cell(&self, w: usize, side: usize, c: usize) -> i32 { crate::rd::<i32>(w + VIS + side * 0xe10 + (c / 30) * 0x78 + (c % 30) * 4) }
    unsafe fn bump(&mut self, w: usize, side: usize, cell: usize, d: i32) {
        for k in 0..self.wview[cell].len() {
            let v = self.wview[cell][k];
            // 미니언 와드면 시야는 게임이 그 개체로 처리한다 → 시야판엔 쓰지 않고 집계 장부(wgrid)만
            if !self.minion { let p = (w + VIS + side * 0xe10 + (v / 30) * 0x78 + (v % 30) * 4) as *mut i32; *p += d; }
            let g = &mut self.wgrid[side][v]; *g = if d > 0 { *g + 1 } else { g.saturating_sub(1) };
        }
    }

    unsafe fn setup(&mut self, sm: &Sim, ps: &[u64], out: &mut String) -> bool {
        let w = sm.world();
        // 선수 개체가 다 생긴 뒤에 시작(첫 틱 전엔 0)
        if ps.iter().any(|h| sm.ent(*h) == 0) { return false; }
        // 캐시 읽기(정적 · 맵 생성 때 1회 만들어진 것)
        let mut cache = vec![vec![]; 900];
        for c in 0..900 {
            let (x, y) = (c % 30, c / 30);
            let e = w + CACHE + y * 0x2d0 + x * 0x18;
            let (ptr, len) = (crate::read_word(e + 8).unwrap_or(0), crate::read_word(e + 0x10).unwrap_or(usize::MAX));
            if len > 200 || (len > 0 && ptr < 0x10000) { println!("LAB 와드 FAIL 캐시 칸 {c} len={len}"); return false; }
            for k in 0..len {
                let (vx, vy) = (crate::read_word(ptr + k * 16).unwrap_or(99), crate::read_word(ptr + k * 16 + 8).unwrap_or(99));
                if vx >= 30 || vy >= 30 { println!("LAB 와드 FAIL 캐시 원소 {c}/{k}"); return false; }
                cache[c].push(vy * 30 + vx);
            }
        }
        self.cache = cache;
        self.wall = self.cache.iter().map(|v| v.is_empty()).collect();
        // 부시 = 내가 보는 칸 중 나를 못 보는 칸이 있음(게임 규칙: 대상이 다른 부시면 목록에서 뺀다 → 부시 칸만 비대칭) · 부시 번호 = 서로 보이는 이웃끼리 묶음
        let sees = |a: usize, b: usize, ch: &Vec<Vec<usize>>| ch[a].contains(&b);
        let nb = |c: usize| -> Vec<usize> { let (x, y) = cxy(c); [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)].iter().filter_map(|(dx, dy)| { let (nx, ny) = (x + dx, y + dy); if (0..30).contains(&nx) && (0..30).contains(&ny) { Some((ny * 30 + nx) as usize) } else { None } }).collect() };
        let isb: Vec<bool> = (0..900).map(|c| !self.wall[c] && self.cache[c].iter().any(|&n| n != c && !sees(n, c, &self.cache))).collect();
        let mut bush = vec![0u16; 900]; let mut id = 0u16;
        for c in 0..900 {
            if !isb[c] || bush[c] != 0 { continue; }
            id += 1; let mut st = vec![c]; bush[c] = id;
            while let Some(a) = st.pop() { for n in nb(a) { if isb[n] && bush[n] == 0 && sees(a, n, &self.cache) && sees(n, a, &self.cache) { bush[n] = id; st.push(n); } } }
        }
        self.bush = bush;
        // 와드 시야 = 칸 시야 중 칸 가운데끼리 거리 ≤ 반지름(칸) · 반지름 < 0 이면 칸 시야 그대로(챔피언과 같음)
        let r2 = self.wradius * self.wradius;
        self.wview = (0..900).map(|c| { let (x, y) = cxy(c); self.cache[c].iter().copied().filter(|&v| { let (vx, vy) = cxy(v); self.wradius < 0.0 || (((vx - x) * (vx - x) + (vy - y) * (vy - y)) as f64) <= r2 }).collect() }).collect();
        // 자체 점검: 선수가 서 있는 칸은 자기 팀 시야판 > 0 이어야 한다(오프셋 검증)
        self.teams = ps.iter().map(|h| sm.team_of(*h) as usize).collect();
        let mut ok = 0; let mut tot = 0;
        for (i, h) in ps.iter().enumerate() {
            let e = sm.ent(*h); if e == 0 { continue; }
            let Some((x, y)) = sm.pos(e) else { continue };
            self.home[i] = (x as i64, y as i64);
            tot += 1; if self.teams[i] < 2 && self.vis_cell(w, self.teams[i], cell_of(x as i64, y as i64)) > 0 { ok += 1; }
        }
        let nwall = self.wall.iter().filter(|&&b| b).count(); let nbush = self.bush.iter().filter(|&&b| b != 0).count();
        let avg = self.cache.iter().map(|v| v.len()).sum::<usize>() as f64 / (900 - nwall).max(1) as f64;
        let wavg = self.wview.iter().map(|v| v.len()).sum::<usize>() as f64 / (900 - nwall).max(1) as f64;
        let _ = writeln!(out, "{}", self.cfgline);
        let _ = writeln!(out, "{{\"t\":\"wardsetup\",\"wall\":{nwall},\"bush_cells\":{nbush},\"bush_ids\":{id},\"avg_view\":{avg:.1},\"ward_view\":{wavg:.1},\"selfcheck\":[{ok},{tot}],\"modes\":{:?},\"team\":{}}}",
            WHY.iter().enumerate().filter(|(k, _)| self.modes[*k]).map(|(_, w)| *w).collect::<Vec<_>>(), self.team.map_or(-1, |t| t as i64));
        println!("LAB 와드 엔진: 벽 {nwall} · 부시 칸 {nbush}({id}묶음) · 평균 시야 {avg:.1}칸 · 자체 점검 {ok}/{tot}");
        if tot == 0 || ok != tot { println!("LAB 와드 FAIL 자체 점검(시야판 오프셋)"); return false; }
        for i in 0..ps.len() { self.charges[i] = self.max_charges; }
        let mut bmap = String::new(); for c in 0..900 { bmap.push(if self.wall[c] { '#' } else if self.bush[c] != 0 { 'b' } else { '.' }); }
        let _ = writeln!(out, "{{\"t\":\"wardmap\",\"m\":\"{bmap}\"}}");
        true
    }

    /// 미니언 와드 세우기: 같은 팀 살아 있는 미니언을 복제(처치 골드 0) → World 에 넣고 → 와드 칸 중심으로 옮기고 → 이동·공격 −100% 영구 버프.
    /// 반환 = 새 개체 핸들(0 = 실패)
    unsafe fn spawn_ward_minion(&mut self, sm: &Sim, team: usize, cell: usize) -> u64 {
        let w = sm.world(); let base = crate::GAME_BASE.load(std::sync::atomic::Ordering::Relaxed);
        let (Some(p), Some(n)) = (crate::read_word(w + W_DENSE_PTR), crate::read_word(w + W_DENSE_LEN)) else { return 0 };
        if base == 0 || n > 100_000 || p < 0x10000 { return 0; }
        let Some(src) = (0..n).map(|k| p + k * ENT_STRIDE).find(|&e| crate::rd::<u32>(e + E_KIND) == KIND_MINION && crate::rd::<u64>(e + E_TEAM) == team as u64 && crate::rd::<u64>(e + E_HP) > 0) else { return 0 };
        let before: std::collections::HashSet<u64> = sm.entities().into_iter().collect();
        let mut buf = vec![0u64; ENT_STRIDE / 8 + 16];
        let b = buf.as_mut_ptr() as usize;
        let clone: extern "win64" fn(*mut u8, *const u8) -> usize = std::mem::transmute(base + RVA_ENTITY_CLONE);
        let add: extern "win64" fn(usize, *mut u8) -> u64 = std::mem::transmute(base + RVA_ADD_ENTITY);
        clone(b as *mut u8, src as *const u8);
        *((b + E_MN_GOLD) as *mut u64) = 0; // 처치 골드 0
        add(w, b as *mut u8); // buf 내용은 World 로 옮겨졌다(move) — Vec 은 바이트만 해제
        drop(buf);
        let Some(h) = sm.entities().into_iter().find(|h| !before.contains(h)) else { return 0 };
        let (x, y) = center(cell);
        sm.sp_pos(h, x as u64, y as u64);
        let mut bf = crate::spells::BuffV1::timed("tfm2_ward", 0); bf.duration_kind = 0; // 0 = 영구(대포 모드 B_DURATION 0 과 같은 뜻 · 추정)
        bf.move_speed_mult = -100; bf.attack_mult = -100; bf.attack_speed_mult = -100;
        sm.sp_buff(h, &bf);
        h
    }
    unsafe fn kill_ward_minion(&mut self, sm: &Sim, h: u64, t: usize) {
        if h == 0 || !sm.alive(h) { return; }
        let mx = sm.hp(h).map_or(0, |x| x.1);
        sm.sp_dmg_fixed(h, h, mx * 10 + 100_000);
        self.zombies.push((h, t));
    }
    unsafe fn drop_ward(&mut self, sm: &Sim, k: usize, t: usize) -> Ward {
        let wd = self.wards.remove(k); self.bump(sm.world(), wd.team, wd.cell, -1);
        if self.minion { self.kill_ward_minion(sm, wd.ent, t); }
        wd
    }

    unsafe fn place(&mut self, sm: &Sim, i: usize, cell: usize, why: usize, val: f64, t: usize, out: &mut String) {
        let team = self.teams[i];
        // 롤처럼: 내 와드가 한도면 가장 오래된 것을 지운다
        while self.wards.iter().filter(|wd| wd.owner == i).count() >= self.max_own {
            let k = self.wards.iter().enumerate().filter(|(_, wd)| wd.owner == i).min_by_key(|(_, wd)| wd.until).map(|(k, _)| k).unwrap();
            let wd = self.drop_ward(sm, k, t);
            let _ = writeln!(out, "{{\"t\":\"wardend\",\"tick\":{t},\"i\":{},\"cell\":[{},{}],\"why\":\"{}\",\"revealed\":{},\"replaced\":true}}", wd.owner, wd.cell % 30, wd.cell / 30, WHY[wd.why], wd.revealed);
        }
        let mut ent = 0;
        if self.minion {
            ent = self.spawn_ward_minion(sm, team, cell);
            if ent == 0 { self.mstat[M_FAIL] += 1; return; } // 같은 팀 미니언이 없으면(경기 초반) 못 세운다 — 충전은 안 쓴다
            self.mstat[M_OK] += 1;
        }
        self.bump(sm.world(), team, cell, 1);
        self.charges[i] -= 1; if self.next_charge[i] <= t { self.next_charge[i] = t + self.recharge; }
        self.next_ok[i] = t + self.min_gap; // 와드 사이 최소 간격(기본 1초)
        self.wards.push(Ward { team, cell, until: t + self.life, why, owner: i, revealed: 0, ent });
        self.placed[team][why] += 1;
        let (x, y) = cxy(cell);
        let _ = writeln!(out, "{{\"t\":\"ward\",\"tick\":{t},\"i\":{i},\"team\":{team},\"cell\":[{x},{y}],\"why\":\"{}\",\"val\":{val:.3},\"bush\":{}}}", WHY[why], self.bush[cell]);
    }

    /// 팀별 칸 가중치(30틱마다) — 그 팀이 아는 것만
    unsafe fn weights(&mut self, sm: &Sim, st: &[(bool, i64, i64, i64)], team: usize, t: usize) {
        let n = st.len();
        let mut w = vec![0.0f64; 900];
        for c in 0..900 { if !self.wall[c] { w[c] = if self.bush[c] != 0 { self.base_bush } else { self.base_other }; } }
        // 혼자 떨어진 우리 선수(10칸 안 아군 없음)
        let ours: Vec<usize> = (0..n).filter(|&i| self.teams[i] == team && st[i].0).collect();
        let lone: Vec<bool> = (0..n).map(|i| self.teams[i] == team && st[i].0 && !ours.iter().any(|&j| j != i && cheb(cell_of(st[i].1, st[i].2), cell_of(st[j].1, st[j].2)) <= self.s_lone)).collect();
        if self.modes[1] || self.modes[3] {
            let v = self.vmax[team].max(200);
            for j in 0..n {
                if self.teams[j] == team || !st[j].0 || self.prev_vis[team][j] { continue; }
                let (lt, lx, ly) = self.seen[team][j];
                let dt = t.saturating_sub(lt);
                if dt > self.s_mem { continue; }
                let steps = ((v * dt as i64) / CELL + 1).min(30) as usize;
                // 걸어서 갈 수 있는 칸(8방향 · 벽 제외)
                let s0 = cell_of(lx, ly);
                let mut dist = vec![usize::MAX; 900]; dist[s0] = 0; let mut q = std::collections::VecDeque::from([s0]); let mut reach = vec![];
                while let Some(a) = q.pop_front() {
                    reach.push(a); if dist[a] >= steps { continue; }
                    let (ax, ay) = cxy(a);
                    for dy in -1..=1i64 { for dx in -1..=1i64 { let (nx, ny) = (ax + dx, ay + dy); if !(0..30).contains(&nx) || !(0..30).contains(&ny) { continue; } let b = (ny * 30 + nx) as usize; if self.wall[b] || dist[b] != usize::MAX { continue; } dist[b] = dist[a] + 1; q.push_back(b); } }
                }
                let p = 1.0 / reach.len().max(1) as f64;
                for &c in &reach {
                    // 우리 선수 6칸 안 = 1(혼자 떨어진 선수면 split 켰을 때 2) · 그 밖 = 0.25(gank 켰을 때만)
                    let mut near = 0.0f64;
                    for &i in &ours { if cheb(c, cell_of(st[i].1, st[i].2)) <= self.s_near { let f = if self.modes[3] && lone[i] { self.s_w_lone } else if self.modes[1] { self.s_w_near } else { 0.0 }; near = near.max(f); } }
                    if near == 0.0 { if self.modes[1] { near = self.s_w_far; } else { continue; } }
                    w[c] += self.spread_w * p * near;
                }
            }
        }
        if self.modes[2] {
            if t % 300 == 0 || self.objs.is_empty() { self.objs = sm.entities().into_iter().filter(|&h| matches!(sm.pget(696, h) as u32, 3 | 4)).collect(); }
            for &h in &self.objs {
                if !sm.ent_bool(104, h) { continue; }
                let Some((x, y)) = sm.pos(h) else { continue };
                let oc = cell_of(x as i64, y as i64);
                for c in 0..900 { if !self.wall[c] && cheb(c, oc) <= self.s_obj_r { w[c] += self.s_obj_w; } }
            }
        }
        self.weight[team] = w;
    }

    fn best_cell_in_bush(&self, from: (i64, i64), bid: u16) -> Option<usize> {
        let r = self.bush_range;
        (0..900).filter(|&c| self.bush[c] == bid).filter(|&c| { let (x, y) = center(c); (x - from.0).pow(2) + (y - from.1).pow(2) <= r * r }).min_by_key(|&c| { let (x, y) = center(c); (x - from.0).pow(2) + (y - from.1).pow(2) })
    }
}

pub unsafe fn tick(eng: &mut Eng, sm: &Sim, ps: &[u64], t: usize, out: &mut String) {
    if !eng.on || eng.bad { return; }
    if !eng.ready {
        if ps.iter().any(|h| sm.ent(*h) == 0) { if t > 600 { println!("LAB 와드 FAIL 10초 지나도 선수 개체 없음"); eng.bad = true; } return; }
        if !eng.setup(sm, ps, out) { eng.bad = true; return; }
        eng.ready = true;
    }
    let n = ps.len(); let w = sm.world(); let tps = eng.tps;
    // (살았나, x, y, hp%)
    let st: Vec<(bool, i64, i64, i64)> = ps.iter().map(|h| { let e = sm.ent(*h); if e == 0 || !sm.alive(e) { return (false, 0, 0, 0); } let (x, y) = sm.pos(e).unwrap_or((0, 0)); let (hp, mx) = sm.hp(e).unwrap_or((0, 1)); (hp > 0, x as i64, y as i64, hp as i64 * 100 / (mx as i64).max(1)) }).collect();
    let ents: Vec<u64> = ps.iter().map(|h| sm.ent(*h)).collect();
    // 속도 추정(그 팀 자기 선수의 틱당 이동 · 점멸 같은 순간이동 제외)
    for i in 0..n { if st[i].0 { let d = (((st[i].1 - eng.prev_pos[i].0).pow(2) + (st[i].2 - eng.prev_pos[i].1).pow(2)) as f64).sqrt() as i64; if t > 0 && d < 3000 && eng.teams[i] < 2 { let v = &mut eng.vmax[eng.teams[i]]; *v = (*v).max(d); } eng.prev_pos[i] = (st[i].1, st[i].2); } }
    // 1) 팀별 앎 갱신 + 와드 덕분에 본 적(통계)
    let mut lost: Vec<(usize, usize)> = vec![]; // (팀, 방금 안 보이게 된 적)
    for team in 0..2usize {
        for j in 0..n {
            if eng.teams[j] == team { continue; }
            if !st[j].0 { eng.seen[team][j] = (t, eng.home[j].0, eng.home[j].1); eng.prev_vis[team][j] = false; continue; } // 죽은 적 = 기지(게임 Blackboard 와 같은 취급)
            let v = sm.vis(team as u64, ents[j]);
            if v {
                eng.seen2[team][j] = (eng.seen[team][j].1, eng.seen[team][j].2);
                eng.seen[team][j] = (t, st[j].1, st[j].2);
                let c = cell_of(st[j].1, st[j].2);
                let g = eng.wgrid[team][c] as i32;
                if g > 0 && eng.vis_cell(w, team, c) - g <= 0 {
                    eng.vis_ticks[team] += 1;
                    if let Some(k) = eng.wards.iter().position(|wd| wd.team == team && eng.wview[wd.cell].contains(&c)) { eng.wards[k].revealed += 1; let why = eng.wards[k].why; eng.revealed[team][why] += 1; }
                }
            } else if eng.prev_vis[team][j] { lost.push((team, j)); }
            eng.prev_vis[team][j] = v;
        }
    }
    // 2) 만료 · 충전
    let mut k = 0;
    while k < eng.wards.len() {
        if t >= eng.wards[k].until { let wd = eng.drop_ward(sm, k, t); let _ = writeln!(out, "{{\"t\":\"wardend\",\"tick\":{t},\"i\":{},\"cell\":[{},{}],\"why\":\"{}\",\"revealed\":{}}}", wd.owner, wd.cell % 30, wd.cell / 30, WHY[wd.why], wd.revealed); } else { k += 1; }
    }
    // 미니언 와드 점검: 적에게 부서졌나 · 밀려났나 · 세운 다음 틱에 게임 시야가 켜졌나 · 없앤 개체가 정말 사라졌나
    if eng.minion {
        let mut k = 0;
        while k < eng.wards.len() {
            let h = eng.wards[k].ent;
            if !sm.alive(h) {
                let wd = eng.wards.remove(k); eng.bump(w, wd.team, wd.cell, -1); eng.mstat[M_DEAD] += 1;
                // 누가 부쉈나(추정용): 와드 칸 3칸 안 적 챔피언 수 · 적 미니언 수 · 적 포탑 수(stable 종류 1 미니언 · 2 포탑 추정)
                let (mut ec, mut em, mut et) = (0, 0, 0);
                for j in 0..n { if eng.teams[j] != wd.team && st[j].0 && cheb(wd.cell, cell_of(st[j].1, st[j].2)) <= 3 { ec += 1; } }
                for e in sm.entities() { if sm.pget(88, e) as usize == wd.team || !sm.alive(e) { continue; } let kd = sm.pget(696, e) as u32; if kd != 1 && kd != 2 { continue; }
                    if let Some((x, y)) = sm.pos(e) { if cheb(wd.cell, cell_of(x as i64, y as i64)) <= 3 { if kd == 1 { em += 1; } else { et += 1; } } } }
                let _ = writeln!(out, "{{\"t\":\"warddead\",\"tick\":{t},\"i\":{},\"cell\":[{},{}],\"why\":\"{}\",\"age\":{},\"revealed\":{},\"near\":[{ec},{em},{et}]}}", wd.owner, wd.cell % 30, wd.cell / 30, WHY[wd.why], t + eng.life - wd.until, wd.revealed);
                continue;
            }
            let (cx, cy) = center(eng.wards[k].cell);
            if let Some((x, y)) = sm.pos(h) {
                let age = t + eng.life - eng.wards[k].until;
                if eng.mdbg && eng.mstat[M_OK] <= 3 && age <= 4 {
                    // 진단: 원시 개체(+0x6E0/+0x6E8 좌표가 같은 것)의 버프 이름들 · HP
                    let mut names = vec![];
                    if let (Some(p), Some(nn)) = (crate::read_word(w + W_DENSE_PTR), crate::read_word(w + W_DENSE_LEN)) {
                        for q in 0..nn.min(100_000) { let e = p + q * ENT_STRIDE; if crate::rd::<u64>(e + 0x6E0) == x && crate::rd::<u64>(e + 0x6E8) == y && crate::rd::<u32>(e + E_KIND) == KIND_MINION {
                            let (bp, bl) = (crate::rd::<usize>(e + 0x350), crate::rd::<usize>(e + 0x358));
                            for z in 0..bl.min(16) { let r = bp + z * 0x120; let ln = crate::rd::<u32>(r).min(60) as usize; names.push(String::from_utf8_lossy(std::slice::from_raw_parts((r + 4) as *const u8, ln)).into_owned()); } } }
                    }
                    let _ = writeln!(out, "{{\"t\":\"wardmdbg\",\"tick\":{t},\"h\":{h},\"age\":{age},\"pos\":[{x},{y}],\"ctr\":[{cx},{cy}],\"hp\":{:?},\"buffs\":{:?}}}", sm.hp(h), names);
                }
                if (x as i64 - cx).abs() + (y as i64 - cy).abs() > 2000 { sm.sp_pos(h, cx as u64, cy as u64); eng.mstat[M_DRIFT] += 1; }
            }
            k += 1;
        }
        // 세운 지 1틱 된 와드: 그 칸 자기 팀 시야판 > 0 이어야 한다(게임이 미니언 시야를 켰나)
        for wd in &eng.wards { if wd.until == t + eng.life - 1 { if eng.vis_cell(w, wd.team, wd.cell) > 0 { eng.mstat[M_VISOK] += 1; } else { eng.mstat[M_VISBAD] += 1; } } }
        let z = std::mem::take(&mut eng.zombies);
        for (h, t0) in z { if sm.alive(h) { if t > t0 + 2 { eng.mstat[M_KILLFAIL] += 1; } else { eng.zombies.push((h, t0)); } } }
    }
    for i in 0..n { if eng.charges[i] < eng.max_charges && t >= eng.next_charge[i] && eng.next_charge[i] > 0 { eng.charges[i] += 1; eng.next_charge[i] = if eng.charges[i] < eng.max_charges { t + eng.recharge } else { 0 }; } }
    // 3) bush (12-10 개정) = 「부시 속 적에게 일방적으로 딜교 당하는 상황」 없애기 — 추격만이 아니라 부시 가까이 있는 모든 경우
    //   의심 부시 ① 보던 적이 부시 옆에서 사라짐(들어간 틱엔 이미 안 보여 마지막 칸은 부시 바깥 → 이동 방향 0.33초 앞 · 2칸 안 부시)
    //   의심 부시 ② 우리 선수가 맞는데 4칸 안에 보이는 적 챔피언이 없고, 10초 안에 6칸 안에서 사라진 적이 있음 → 그 적 마지막 위치에 가까운, 내 3칸 안 부시
    //   의심은 bush_mem(5초) 유지 · 우리 선수가 그 부시 bush_near(3칸) 안 + 와드 사거리(bush_range 4칸) 안이면 박는다 · 체력 조건 없음(맞는 쪽일수록 시야가 필요)
    let hpabs: Vec<i64> = ents.iter().map(|&e| if e == 0 { 0 } else { sm.hp(e).map_or(0, |(h, _)| h as i64) }).collect();
    if eng.modes[0] {
        for (team, j) in lost {
            if !eng.uses(team) { continue; }
            let (_, lx, ly) = eng.seen[team][j];
            let (px, py) = eng.seen2[team][j]; let (fx, fy) = (lx + (lx - px) * eng.lost_lead, ly + (ly - py) * eng.lost_lead);
            let lc = cell_of(lx, ly);
            let Some(bc) = (0..900).filter(|&c| eng.bush[c] != 0 && cheb(c, lc) <= eng.b_lost_r).min_by_key(|&c| { let (x, y) = center(c); (x - fx).pow(2) + (y - fy).pow(2) }) else { continue };
            eng.bstat[team][0] += 1;
            eng.suspect.push((team, eng.bush[bc], t + eng.bush_mem, 0));
        }
        if eng.hurt_mode > 0 {
            for i in 0..n {
                let team = eng.teams[i];
                let dropped = st[i].0 && hpabs[i] < eng.prev_hp[i];
                if team > 1 || !eng.uses(team) || !dropped || t < eng.hurt_cd[i] { continue; }
                let me = cell_of(st[i].1, st[i].2);
                // 1(엄격): 4칸 안에 보이는 적 챔피언이 있으면 그 적에게 맞은 것으로 보고 넘김
                // 2(넓힘): 보이는 적과 싸우는 중이어도 — 한타·2:2 딜교에서 부시 속 다른 적에게도 맞는 경우를 잡는다(아래 「근처에서 사라진 적」 조건은 그대로)
                if eng.hurt_mode == 1 && (0..n).any(|j| eng.teams[j] != team && st[j].0 && sm.vis(team as u64, ents[j]) && cheb(me, cell_of(st[j].1, st[j].2)) <= eng.b_hurt_vis) { continue; }
                // 근처에서 최근 사라진(지금 안 보이는) 적
                let Some(j) = (0..n).filter(|&j| eng.teams[j] != team && st[j].0 && !eng.prev_vis[team][j] && t.saturating_sub(eng.seen[team][j].0) <= eng.b_hurt_mem)
                    .filter(|&j| cheb(me, cell_of(eng.seen[team][j].1, eng.seen[team][j].2)) <= eng.b_hurt_lost_r)
                    .min_by_key(|&j| t - eng.seen[team][j].0) else { continue };
                let (lx, ly) = (eng.seen[team][j].1, eng.seen[team][j].2);
                let Some(bc) = (0..900).filter(|&c| eng.bush[c] != 0 && cheb(c, me) <= eng.b_hurt_bush_r).min_by_key(|&c| { let (x, y) = center(c); (x - lx).pow(2) + (y - ly).pow(2) }) else { continue };
                eng.hurt_cd[i] = t + eng.b_hurt_cd;
                eng.bstat[team][1] += 1;
                eng.suspect.push((team, eng.bush[bc], t + eng.bush_mem, 1));
            }
        }
        eng.suspect.retain(|s| s.2 > t);
        let mut k = 0;
        while k < eng.suspect.len() {
            let (team, bid, _, src) = eng.suspect[k];
            if (0..900).any(|c| eng.bush[c] == bid && eng.wgrid[team][c] > 0) { eng.suspect.remove(k); continue; }
            let near = |i: usize| (0..900).filter(|&c| eng.bush[c] == bid).map(|c| cheb(c, cell_of(st[i].1, st[i].2))).min().unwrap_or(99);
            let cand = (0..n).filter(|&i| eng.teams[i] == team && st[i].0 && eng.charges[i] > 0 && t >= eng.next_ok[i] && near(i) <= eng.bush_near)
                .filter_map(|i| eng.best_cell_in_bush((st[i].1, st[i].2), bid).map(|c| (near(i), i, c))).min();
            if let Some((_, i, c)) = cand {
                eng.place(sm, i, c, 0, 1.0 + src as f64, t, out);
                eng.bstat[team][2 + src] += 1;
                eng.suspect.remove(k);
            } else { k += 1; }
        }
    }
    for i in 0..n { eng.prev_hp[i] = hpabs[i]; }
    // 4) 전략 와드(30틱마다 가중치 · 선수마다 엇갈려 판단)
    if !(eng.modes[1] || eng.modes[2] || eng.modes[3]) || t < eng.s_start { return; }
    if t % eng.think == 0 { for team in 0..2 { if eng.uses(team) { eng.weights(sm, &st, team, t); } } }
    for i in 0..n {
        let team = eng.teams[i];
        if team > 1 || !eng.uses(team) || (t + i * 3) % eng.think != 0 || !st[i].0 { continue; }
        if eng.charges[i] == 0 || t < eng.next_ok[i] || t < eng.next_strat[i] || st[i].3 < eng.s_min_hp { continue; }
        // 교전 중이면 안 함(보이는 적이 s_no_enemy 칸 안 · 기본 6)
        let me = cell_of(st[i].1, st[i].2);
        if (0..n).any(|j| eng.teams[j] != team && st[j].0 && sm.vis(team as u64, ents[j]) && cheb(me, cell_of(st[j].1, st[j].2)) <= eng.s_no_enemy) { continue; }
        // 부시 대응용으로 1개는 남겨 둔다(bush 켬 + 충전 1)
        if eng.s_keep_bush && eng.modes[0] && eng.charges[i] < 2 && eng.max_charges >= 2 { continue; }
        let mut best: Option<(f64, usize)> = None;
        for c in 0..900 {
            if eng.wall[c] { continue; }
            let (x, y) = center(c); if (x - st[i].1).pow(2) + (y - st[i].2).pow(2) > eng.range * eng.range { continue; }
            if eng.wards.iter().any(|wd| wd.team == team && cheb(wd.cell, c) <= 2) { continue; }
            let mut val = 0.0; for &v in &eng.wview[c] { if eng.vis_cell(w, team, v) == 0 { val += eng.weight[team][v]; } }
            if best.map_or(true, |b| val > b.0) { best = Some((val, c)); }
        }
        let Some((val, c)) = best else { continue };
        if val < eng.thresh { continue; }
        // 용도 이름: 가중치 출처 중 큰 것(기록용)
        let lone = !(0..n).any(|j| j != i && eng.teams[j] == team && st[j].0 && cheb(me, cell_of(st[j].1, st[j].2)) <= eng.s_lone);
        let why = if eng.modes[2] && eng.objs.iter().any(|&h| sm.ent_bool(104, h) && sm.pos(h).map_or(false, |(x, y)| cheb(c, cell_of(x as i64, y as i64)) <= 5)) { 2 } else if eng.modes[3] && lone { 3 } else { 1 };
        eng.place(sm, i, c, why, val, t, out);
        eng.next_strat[i] = t + eng.gap;
    }
}

pub fn summary(eng: &Eng, out: &mut String) {
    if !eng.on { return; }
    let _ = writeln!(out, "{{\"t\":\"wardsum\",\"ok\":{},\"placed\":{:?},\"revealed\":{:?},\"ward_only_vis_ticks\":{:?},\"bush_events\":{:?},\"minion\":{},\"mstat\":{:?}}}", eng.ready && !eng.bad, eng.placed, eng.revealed, eng.vis_ticks, eng.bstat, eng.minion, eng.mstat);
}
