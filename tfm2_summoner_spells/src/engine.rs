// ⚠자동 생성(tools/port_engine.py) — 원본 = tfm2_battle_lab/lab/src/spells.rs. 여기서 고치지 말고 원본을 고친 뒤 다시 돌릴 것.
//! 소환사 주문 엔진 (2026-12-01 2차 · LAB_SPELLS=1)
//! 효과 = 롤 소환사 주문을 TFM2 체력·경기 길이(평균 11분)에 맞춰 옮긴 것. 게임 효과는 모드 API(SimVtableV1)로 준다.
//! 시점 = 게임 AI 판단 신호(probe.rs 훅: e76400 그냥 도망 · 10365d0 탈출 피해 ≥ HP · 116b920 도망치는 적 못 따라잡음)
//!        + 그 순간의 실제 상태(체력·거리·걸린 CC). 정화만 매 틱 상태로 본다.
//! 들고 가는 주문 = 모두 점멸 + 포지션별 하나(탑 점화 · 정글 유체화 · 미드 방어막 · 원딜 회복 · 서폿 탈진). LAB_SPELLS_SET 로 바꿀 수 있음.
//! LAB_SPELLS_TEAM=0|1 이면 그 팀만 주문을 쓴다.
use crate::sim::Sim;
use std::fmt::Write;

/// sdk_073_stable `BuffV1` 와 같은 배치(#[repr(C)]).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuffV1 {
    pub name_buf: [u8; 64], pub name_len: usize, pub duration_kind: u32, pub duration_tick: usize,
    pub attack: i32, pub attack_mult: i32, pub magic_power: i32, pub magic_power_mult: i32, pub defence: i32, pub defence_mult: i32,
    pub hp: i32, pub hp_regen: i32, pub magic_resistance: i32, pub magic_resistance_mult: i32, pub vamp: i32, pub hp_mult: i32,
    pub move_speed_mult: i32, pub attack_speed_mult: i32, pub skill_cooldown_mult: i32, pub ult_cooldown_mult: i32, pub radius_mult: i32, pub crit_chance: i32,
    pub damage_reflect: usize, pub damaged_amplify: usize, pub damaged_reduce: usize, pub defence_penetration: usize, pub magic_resistance_penetration: usize,
    pub toughness: usize, pub heal_reduce: usize, pub range: usize, pub base_attack_enemy_max_hp_damage: usize, pub self_max_hp_damage: usize,
    pub skill_enemy_max_hp_damage: usize, pub dot_amplify: usize, pub base_attack_damaged_reduce: usize, pub skill_damaged_reduce: usize,
    pub cc_immune: bool, pub undying: bool, pub ignore_wall: bool,
}
impl BuffV1 {
    pub fn timed(name: &str, ticks: usize) -> Self {
        let mut b: BuffV1 = unsafe { std::mem::zeroed() };
        let n = name.as_bytes(); let k = n.len().min(64); b.name_buf[..k].copy_from_slice(&n[..k]); b.name_len = k;
        b.duration_kind = 1; b.duration_tick = ticks; b
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sp { Flash, Heal, Barrier, Ignite, Exhaust, Cleanse, Ghost, Teleport }
const U: i64 = 12000; // 칸 하나(모드 Summoner Spells 의 unit_world)
// 12-02: 수치·발동 조건 = spcfg(LAB_SPELLS_CFG 설정 파일) — 기본값은 이전 하드코딩과 같다
use crate::spcfg::{tk, un};
fn sq(x: i64) -> i64 { x * x }
fn cd_s(s: Sp) -> f64 { let c = crate::spcfg::c(); match s { Sp::Flash => c.cd_flash, Sp::Heal => c.cd_heal, Sp::Barrier => c.cd_barrier, Sp::Ignite => c.cd_ignite, Sp::Exhaust => c.cd_exhaust, Sp::Cleanse => c.cd_cleanse, Sp::Ghost => c.cd_ghost, Sp::Teleport => c.cd_teleport } }
fn parse(s: &str) -> Option<Sp> { Some(match s { "flash" => Sp::Flash, "heal" => Sp::Heal, "barrier" => Sp::Barrier, "ignite" => Sp::Ignite, "exhaust" => Sp::Exhaust, "cleanse" => Sp::Cleanse, "ghost" => Sp::Ghost, "teleport" => Sp::Teleport, _ => return None }) }

pub struct Eng {
    pub on: bool, team: Option<u64>, tps: usize,
    slots: Vec<Vec<(Sp, usize)>>,      // 선수별 (주문, 쓸 수 있는 틱)
    dots: Vec<(u64, u64, usize, usize, usize)>, // 점화: (시전 개체, 대상 개체, 한 번 피해, 다음 틱, 남은 횟수)
    pub used: Vec<[u32; 8]>,
    // 12-09 텔레포트(06 설계): 선수별 채널 · 출발 기지 좌표 · 마지막으로 기지 밖에 있던 좌표 · 귀환 시전 틱(설정 +0x1368)
    pub fin_stat: [u64; 4], // 끝내기 [신호, 나 없이도 깸(안 감), 시험 모드로 기록만, 시작]
    nx: Vec<(u64, i64, i64)>, fin_dest: Vec<Option<(u64, usize, i64, i64)>>, // 12-09 끝내기: 넥서스(팀, x, y) · 선수별 목적지(미니언 개체 또는 0, 아군 번호 또는 MAX, x, y)
    tp: Vec<Option<Tp>>, home: Vec<(i64, i64)>, field: Vec<(i64, i64)>, recall_ticks: i64, lanes: Vec<u64>,
    /// [채널 시작, 도착, 취소:CC, 취소:사망·대상 사망, 취소:착지 위험, 취소:다른 주문, 합류 후보(멂), 합류 조건 탈락]
    pub tp_stat: [u64; 9],
    /// 12-09 유체화 [합류 늦음, 합류 멂(유체화면 닿음), 기지 방어 걷기]
    pub gh_stat: [u64; 3],
    pub ccseen: [(u64, usize); 16], // CC 종류별 (본 틱 수, 본 최대 남은 틱)
    gcd: Vec<usize>,                  // 선수별 다음 주문 가능 틱(주문 사이 1초)
    hist: Vec<[i64; 64]>,             // 선수별 최근 64틱 HP(폭딜 감지)
    pub unmapped: u64,
    pub vis_skip: u64,                // 12-02: 대상이 안 보여서 안 쓴 횟수
    lock: Vec<u8>,                    // 12-02: 이번 틱 CC 잠금(1 = 모든 주문 · 2 = 점멸 · 4 = 정화도) — 롤처럼 기절 등에 걸리면 못 씀
    pub cc_skip: u64,
    pub tower_skip: u64,
    pub esc_fight_skip: u64,
    projlog: bool, proj_seen: std::collections::HashSet<u64>, // 12-02 점멸 회피 조사
    threats: Vec<Threat>,             // 12-02 점멸 회피: 상대 기술의 위험 구역(맞는 시각까지)
    pub skdmg: std::collections::HashMap<(usize, usize), i64>, pub cl_pend: Vec<usize>, pub br_stat: [u64; 4], pub ehist: Vec<[i64; 64]>, pub br_last: Vec<usize>, pub ptag: Vec<i64>, pub obj_stat: [u64; 6], pub ath: Vec<[u64; 17]>, pub objs: Vec<(u64, i64, i64)>, pub obj_ep: Vec<ObjEp>, pub obj_ep_stat: [u64; 6], // 12-09 기술별 실제 피해 최고치(시전자, 칸) · 정화 걸린 틱(0 = 없음) · 반응 방어막 [씀, 예상 피해로, 모름 규칙으로, 피해 기록 수]
    pub dodge_n: u64, pub dodge_nospot: u64, pub notice: [u64; 6], notice_late: std::collections::HashSet<(usize, usize, usize)>, // 12-09 알아챔: [위협 수, 처음부터 보임, 투사체로 보임, 시전자 나와서 보임, 늦게 알아채 못 피함(숨음), 보였지만 너무 가까워 못 피함] // 점멸 회피 횟수 · 피할 자리가 없어 그냥 맞은 횟수          // 12-02: 싸우러 가는 중이라 도망 점멸 안 한 횟수              // 12-02: 도망 점멸 착지가 적 포탑 사거리라 버린 횟수                 // 12-02: CC 때문에 못 쓴 판단 횟수(점검용)
    commit: Vec<(usize, usize)>,      // 선수별 (잡으러 간 적, 기억 끝 틱)
    pub rchk: (u64, u64, u64, Vec<(usize, usize, i64, i64)>), // 사거리 대조 (건수, 일치, |차| 합, 예)
    pub flash_skip: u64, // 도망 점멸 조건은 됐지만 상대 사거리 밖으로 못 벗어나 아낀 횟수
    pub flee_skip: u64,  // 진입 점멸: 더 빠르게 도망치는 적이라 평타 자리가 없어 아낀 횟수
    pub champs: Vec<String>, pub grid: usize,
    dash: std::collections::HashMap<String, Vec<usize>>, // 챔피언 → 돌진·이동기 칸(LAB_DASH json, ef5810 훅으로 모은 것)
    pub wall_fix: u64, pub wall_fail: u64,
    pub gmap: Vec<u8>,
    /// 12-10 와드 텔레포트: 양 팀 와드 목록 — 호스트가 매 틱 채운다(계산기 = wards 엔진 · 게임 = tfm2_wards 모드가 내보내는 목록). 비어 있으면 와드 텔레포트 없음
    pub wards: Vec<WardPt>,
    /// 12-10 와드 텔레포트 [와드로 출발, 와드가 사라져 취소, 와드에 착지]
    pub ward_stat: [u64; 3],
    fcheck: Vec<(usize, usize, i64, i64)>, // 점멸 확인 예약 (선수, 쓴 틱, 출발 x, y)
    tpw: Vec<TpWatch>,                       // 12-10 착지 뒤 5초 지켜보기(싸움이 났나 · 유저 「텔포로 왔는데 아무것도 안 하고 흐지부지」)
    tw: Vec<P>,                              // 살아 있는 포탑(이번 틱)
    phist: Vec<[(i64, i64); 64]>,            // 선수별 최근 64틱 위치
    tw_at: usize, pub dbg: bool,             // 포탑 다시 읽을 틱 · 진단(LAB_SPELLDBG)
    teams: Vec<u64>,                         // 12-02 가볍게: 선수별 팀(경기 중 안 바뀜 — setup 때 한 번)
    cfgline: String,                         // 12-02 설정: 결과 파일에 남길 {"t":"spellcfg",…}
}
impl Eng {
    pub fn new(n: usize, tps: usize) -> Self {
        let on = true; // 게임: 늘 켬
        let team: Option<u64> = None;
        // 12-02 설정 파일(LAB_SPELLS_CFG) — 한 번 읽어 고정. 오류·모르는 키는 화면에 알리고 결과 파일에도 남긴다
        let ld = crate::spcfg::load();
        if let Some(e) = &ld.error { println!("LAB 주문 설정 오류: {e}"); }
        if !ld.unknown.is_empty() { println!("LAB 주문 설정: 모르는 키(무시함) {:?}", ld.unknown); }
        if let Some(p) = &ld.path { if ld.error.is_none() { println!("LAB 주문 설정 {p}"); } }
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let cfgline = format!("{{\"t\":\"spellcfg\",\"path\":\"{}\",\"error\":\"{}\",\"unknown\":[{}],\"v\":{{{}}}}}",
            esc(ld.path.as_deref().unwrap_or("")), esc(ld.error.as_deref().unwrap_or("")),
            ld.unknown.iter().map(|k| format!("\"{}\"", esc(k))).collect::<Vec<_>>().join(","),
            ld.used.iter().map(|(k, v)| format!("\"{}\":\"{}\"", esc(k), esc(v))).collect::<Vec<_>>().join(","));
        crate::spcfg::set(ld.cfg);
        Eng { cfgline, on, team, tps, slots: vec![vec![]; n], dots: vec![], used: vec![[0; 8]; n], tp: vec![None; n], home: vec![(0, 0); n], field: vec![(0, 0); n], recall_ticks: 0, lanes: vec![9; n], tp_stat: [0; 9], wards: vec![], ward_stat: [0; 3], fin_stat: [0; 4], gh_stat: [0; 3], ccseen: [(0, 0); 16], gcd: vec![0; n], hist: vec![[0; 64]; n], unmapped: 0, vis_skip: 0, lock: vec![0; n], cc_skip: 0, tower_skip: 0, esc_fight_skip: 0, projlog: false, proj_seen: Default::default(), threats: vec![], skdmg: Default::default(), cl_pend: vec![0; n], br_stat: [0; 4], ehist: vec![[0; 64]; n], br_last: vec![0; n], ptag: vec![-1; n], obj_stat: [0; 6], ath: vec![], objs: vec![], obj_ep: vec![], obj_ep_stat: [0; 6], dodge_n: 0, dodge_nospot: 0, notice: [0; 6], notice_late: Default::default(), commit: vec![(usize::MAX, 0); n], rchk: (0, 0, 0, vec![]), flash_skip: 0, flee_skip: 0, champs: vec![], grid: 0, dash: load_dash(), wall_fix: 0, wall_fail: 0, gmap: load_map(), fcheck: vec![], tpw: vec![], tw: vec![], phist: vec![[(0, 0); 64]; n], tw_at: 0, dbg: false, teams: vec![], nx: vec![], fin_dest: vec![None; n] }
    }
    /// 선수별 주문 배정(포지션 = player_lane: 0 탑 · 1 정글 · 2 미드 · 3 원딜 · 4 서폿)
    pub unsafe fn setup(&mut self, sm: &Sim, ps: &[u64], out: &mut String) {
        let set = crate::spcfg::c().loadout.join(",");
        let per: Vec<Vec<Sp>> = set.split(',').map(|x| x.split('+').filter_map(parse).collect()).collect();
        self.teams = ps.iter().map(|h| sm.team_of(*h)).collect();
        // 12-09 텔레포트: 시작 위치 = 우리 기지(우물) · 귀환 시전 틱 = 게임 설정 +0x1368(RE 텔레포트-구현전-확인 §3-2)
        for (i, h) in ps.iter().enumerate() { let e = sm.ent(*h); if e != 0 { if let Some((x, y)) = sm.pos(e) { self.home[i] = (x as i64, y as i64); } } }
        self.recall_ticks = 120 /* 귀환 시전 틱 = 게임 설정 +0x1368 · 모드에선 설정 포인터가 없어 0.8.0b 계산기 실측값(300경기 모두 120) */;
        let _ = writeln!(out, "{{\"t\":\"tphome\",\"home\":{:?},\"recall_ticks\":{}}}", self.home.iter().map(|p| [p.0, p.1]).collect::<Vec<_>>(), self.recall_ticks);
        let _ = writeln!(out, "{}", self.cfgline);
        // 12-09 선수 능력치 = 선수 구조체(world vtable +0x180) +0xF8 부터 u64 17개(순서 = replay_patch FIELDS · 0.8.0b 계산기 스캔: 기록 선수 +0xc0 블록과 10명 모두 같음)
        self.ath = ps.iter().map(|h| { let p = unsafe { sm.player_mut(*h) }; let mut b = [0u64; 17]; if p >= 0x10000 { for k in 0..17 { b[k] = crate::hooks::read_word(p + 0xf8 + k * 8).unwrap_or(0) as u64; } } b }).collect();
        for (i, a) in self.ath.iter().enumerate() { let _ = writeln!(out, "{{\"t\":\"ath\",\"i\":{i},\"champ\":\"{}\",\"v\":{:?}}}", self.champs.get(i).map_or("?", |s| s.as_str()), a); } // 12-09 능력치 [last_hit, skill_avoid, skill_hit, positioning, control_speed, concentration, …]
        { let own = ps.iter().filter(|h| sm.vis(sm.team_of(**h), sm.ent(**h))).count(); let foe: usize = ps.iter().map(|h| ps.iter().filter(|g| sm.team_of(**g) != sm.team_of(*h) && sm.vis(sm.team_of(*h), sm.ent(**g))).count()).sum(); let _ = writeln!(out, "{{\"t\":\"vischeck\",\"own_visible\":{own},\"of\":{},\"enemy_visible_pairs\":{foe}}}", ps.len()); } // 12-02: 자기 팀은 늘 보여야 함(is_visible id 규약 점검)
        for (i, h) in ps.iter().enumerate() {
            let ln = sm.lane(*h) as usize; self.lanes[i] = ln as u64;
            if let Some(t) = self.team { if sm.team_of(*h) != t { continue; } }
            self.slots[i] = per.get(ln).cloned().unwrap_or_default().into_iter().map(|s| (s, 0)).collect();
            let _ = writeln!(out, "{{\"t\":\"loadout\",\"i\":{i},\"lane\":{ln},\"sp\":\"{:?}\"}}", self.slots[i].iter().map(|x| x.0).collect::<Vec<_>>());
        }
    }
    /// 선수 i 의 (주문, 다시 쓸 수 있는 틱) — 게임 모드 경기 화면 쿨타임 표시용(12-02 · 계산에는 안 씀)
    /// 선수 i 의 주문 2개를 덮는다(게임 모드 전용 · 경기 훅이 (포지션, 챔피언) 표로) — 둘 다 알아볼 수 있을 때만
    pub fn assign(&mut self, i: usize, p: &[String], why: &str, out: &mut String) {
        let v: Vec<(Sp, usize)> = p.iter().filter_map(|x| parse(x)).map(|s| (s, 0)).collect();
        if v.len() != 2 || i >= self.slots.len() { return; }
        self.slots[i] = v;
        let _ = writeln!(out, "{{\"t\":\"loadout\",\"i\":{i},\"by\":\"{why}\",\"sp\":\"{:?}\"}}", self.slots[i].iter().map(|x| x.0).collect::<Vec<_>>());
    }
    pub fn slot_view(&self, i: usize) -> Vec<(Sp, usize)> { self.slots.get(i).cloned().unwrap_or_default() }
    fn ready(&self, i: usize, s: Sp, t: usize) -> bool { t >= self.gcd[i] && !self.locked(i, s) && self.slots[i].iter().any(|(x, r)| *x == s && t >= *r) }
    /// 12-02(사용자 「CC 걸리면 못 쓰지?」): 롤 기준 — 기절·에어본·밀려남·도발·공포·매혹 = 모든 주문 잠금(정화는 기절·도발·공포·매혹 중에도 됨) · 이동기 봉인 = 점멸만 · 속박·침묵은 안 막음
    fn locked(&self, i: usize, s: Sp) -> bool { let l = self.lock.get(i).copied().unwrap_or(0); match s { Sp::Cleanse => l & 4 != 0, Sp::Flash => l & 3 != 0, _ => l & 1 != 0 } }
    fn spend(&mut self, i: usize, s: Sp, t: usize) { if s == Sp::Barrier { self.br_last[i] = t; } if s != Sp::Teleport && self.tp[i].take().is_some() { self.tp_stat[5] += 1; } let cd = tk(cd_s(s), self.tps); for x in self.slots[i].iter_mut() { if x.0 == s { x.1 = t + cd; } } self.used[i][s as usize] += 1; self.gcd[i] = t + tk(crate::spcfg::c().gcd_s, self.tps); }
}

#[derive(Clone, Copy)]
struct P { h: u64, e: u64, team: u64, x: i64, y: i64, hp: i64, mx: i64, alive: bool, ep: usize, lv: i64, cd: [usize; 4], ms: i64, ix: usize, tw: bool }
/// 안전 읽기(ReadProcessMemory · 커널 호출) — 사라졌을 수 있는 개체(포탑: 30틱마다만 다시 읽음)용
fn rw(a: usize) -> usize { crate::hooks::read_word(a).unwrap_or(0) }
/// 12-02 가볍게: 직접 읽기 — 이번 틱 게임 개체 표에서 얻은 챔피언 개체(probe::ENT, 매 틱 step 뒤 갱신)용
fn rf(a: usize) -> usize { if a < 0x10000 || a >= (1 << 47) { 0 } else { unsafe { crate::hooks::rd(a) } } }
fn re(tw: bool, a: usize) -> usize { if tw { rw(a) } else { rf(a) } }
fn load_dash() -> std::collections::HashMap<String, Vec<usize>> {
    let Some(p) = crate::hooks::mod_file("dash.txt") else { return Default::default() };
    let Ok(t) = std::fs::read_to_string(&p) else { return Default::default() };
    // 아주 단순한 형식: 줄마다 「챔피언 칸,칸」
    t.lines().filter_map(|l| { let mut w = l.split_whitespace(); let c = w.next()?.to_string(); let ks = w.next().unwrap_or("").split(',').filter_map(|x| x.parse().ok()).collect(); Some((c, ks)) }).collect()
}
/// 게임 함수 1b68e60(칸 +0x28 대상 종류, 시전자, 대상) — 그 칸을 그 대상에게 쓸 수 있나(명세 1082a90 「칸 유효」)
// 칸 = [시전자 번호][칸][대상 번호] → (30틱 창, 시전자 개체, 대상 개체, 결과)
thread_local! { static OKC: std::cell::RefCell<Vec<(usize, usize, usize, bool)>> = std::cell::RefCell::new(vec![(usize::MAX, 0, 0, false); 16 * 4 * 16]); }
fn slot_ok(a: &P, k: usize, b: &P) -> bool {
    // 12-02 가볍게: 같은 (시전자, 칸, 대상) 결과를 30틱 동안 기억(대상 종류 판정은 거의 안 바뀜) — 해시표 → 고정 배열(개체가 바뀌면 다시 판정)
    let w = crate::hooks::tick() / 30;
    if a.ix >= 16 || b.ix >= 16 { return slot_ok_raw(a, k, b); }
    let at = (a.ix * 4 + (k & 3)) * 16 + b.ix;
    if let Some(v) = OKC.with(|c| { let c = c.borrow(); let x = c[at]; if x.0 == w && x.1 == a.ep && x.2 == b.ep { Some(x.3) } else { None } }) { return v; }
    let v = slot_ok_raw(a, k, b);
    OKC.with(|c| { c.borrow_mut()[at] = (w, a.ep, b.ep, v); });
    v
}
fn slot_ok_raw(a: &P, k: usize, b: &P) -> bool {
    let base = crate::hooks::GAME_BASE.load(std::sync::atomic::Ordering::Relaxed);
    if base == 0 || a.ep == 0 || b.ep == 0 { return false; }
    let f: unsafe extern "win64" fn(usize, usize, usize) -> u8 = unsafe { std::mem::transmute(base + 0x1e89010) };
    unsafe { f(a.ep + 0x500 + k * 0x38 + 0x28, a.ep, b.ep) & 1 != 0 }
}
/// 막힘 지도로 그 좌표가 지나갈 수 있는 칸인가(칸 = min(좌표 ÷ 32000, 29)) — 지도 = LAB_MAP 파일(900자 0/1)
/// 12-01: 거리표 입구 f25c30 의 rcx(지도 구조체 +0x78)를 훅으로 잡아 세 경기에서 같음(벽 90칸)을 확인하고 파일로 둠. 월드에서 고정 포인터는 못 찾음
fn walkable(g: &[u8], x: i64, y: i64) -> bool {
    if g.len() != 900 { return true; }
    if x < 0 || y < 0 { return false; }
    let (cx, cy) = (((x / 32000) as usize).min(29), ((y / 32000) as usize).min(29));
    g[cy * 30 + cx] == 0
}
fn load_map() -> Vec<u8> { crate::hooks::mod_file("map.txt").and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.trim().bytes().map(|b| (b == b'1') as u8).collect()).filter(|v: &Vec<u8>| v.len() == 900).unwrap_or_default() }
/// 몸집 = +0x678 × (100 + radius_mult +0x468) / 100 (+0x468 == 0 이면 +0x678) — 명세 1045170
fn radius(tw: bool, ep: usize) -> i64 { let r0 = re(tw, ep + 0x708) as i64; let m = re(tw, ep + 0x4e0) as u32 as i32 as i64; if m == 0 { r0 } else { r0 * (100 + m) / 100 } }
/// 칸 k(0 평타 · 1 스킬1 · 2 스킬2 · 3 궁)로 대상에게 닿는 거리 — 명세 1045170/1088170 의 식에서 칸 함수 두 항(vt+0x228·vt+0x220)만 뺀 근사
/// = range(+0x10) + growth(+0x18)×(레벨−1) + 사거리 버프(+0x430) + 대상 몸집 + (대상 지정형(casting 0)이면) 시전자 몸집
fn slot_reach(a: &P, k: usize, b: &P) -> Option<i64> {
    if a.ep == 0 || b.ep == 0 { return None; }
    let base = a.ep + 0x500 + k * 0x38;
    let casting = re(a.tw, base + 0x30) as u32;
    if casting == u32::MAX || (k == 2 && a.lv < 3) || (k == 3 && a.lv < 5) { return None; }
    Some(re(a.tw, base + 0x10) as i64 + re(a.tw, base + 0x18) as i64 * (a.lv - 1) + re(a.tw, a.ep + 0x4a8) as i64 + radius(b.tw, b.ep) + if casting == 0 { radius(a.tw, a.ep) } else { 0 })
}
/// a 가 b 에게 「곧(1초 안) 쓸 수 있는」 칸으로 닿는 최대 거리 — 준비 기준 = 명세 ef5810/1057bf0(남은 쿨 ≤ TPS, 평타는 늘)
/// 디버그: reach 가 고른 칸 번호
fn reach_slot(a: &P, b: &P, tps: usize) -> i64 { (0..4).filter(|&k| (k == 0 || a.cd[k] <= tps) && slot_ok(a, k, b)).max_by_key(|&k| slot_reach(a, k, b).unwrap_or(-1)).map_or(-1, |k| k as i64) }
fn reach(a: &P, b: &P, tps: usize) -> i64 { (0..4).filter(|&k| (k == 0 || a.cd[k] <= tps) && slot_ok(a, k, b)).filter_map(|k| slot_reach(a, k, b)).max().unwrap_or(0) }
fn dist(a: &P, b: &P) -> i64 { (d2(a, b) as f64).sqrt() as i64 }
fn fl() -> i64 { un(crate::spcfg::c().flash_dist) } // 점멸 거리(기본 4.5칸)
fn ne(st: &[P], i: usize) -> Option<usize> { (0..st.len()).filter(|&j| st[j].team != st[i].team && st[j].alive).min_by_key(|&j| d2(&st[i], &st[j])) }
fn d2(a: &P, b: &P) -> i64 { let (dx, dy) = (a.x - b.x, a.y - b.y); dx * dx + dy * dy }

// ── 12-02 구간별 사이클 계측(LAB_PROF=1) — 0 선수 상태 · 2 포탑/기록/점화 · 3 정화 · 4 폭딜 · 5 잡으러 감 · 6 반피 점화 · 7 판단 신호 · 8 엔진 전체 · 9 ENT 갱신 · 10 게임 step · 11 틱 한 바퀴
pub static PROF: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
pub static PROF_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[inline] pub fn tsc() -> u64 { if PROF_ON.load(std::sync::atomic::Ordering::Relaxed) { unsafe { core::arch::x86_64::_rdtsc() } } else { 0 } }
#[inline] pub fn pf(k: usize, t0: u64) -> u64 { if t0 == 0 { return 0; } let t = tsc(); PROF[k].fetch_add(t.wrapping_sub(t0), std::sync::atomic::Ordering::Relaxed); t }

pub unsafe fn tick(eng: &mut Eng, sm: &Sim, ps: &[u64], t: usize, out: &mut String) {
    if !eng.on { return; }
    let mut t0 = tsc();
    let tps = eng.tps;
    let cf = crate::spcfg::c();
    let st: Vec<P> = ps.iter().enumerate().map(|(k, h)| {
        let e = sm.ent(*h); let (x, y) = if e != 0 { sm.pos(e).unwrap_or((0, 0)) } else { (0, 0) };
        let (hp, mx) = if e != 0 { sm.hp(e).unwrap_or((0, 1)) } else { (0, 1) };
        let ep = crate::hooks::ent(k);
        P { h: *h, e, team: eng.teams.get(k).copied().unwrap_or_else(|| sm.team_of(*h)), x: x as i64, y: y as i64, hp: hp as i64, mx: (mx as i64).max(1), alive: e != 0 && sm.alive(e) && hp > 0,
            ep, lv: if ep != 0 { (rf(ep + 0x648) as i64).clamp(1, 60) } else { 1 }, cd: sm.cds(*h).unwrap_or([0; 4]), ms: if ep != 0 { rf(ep + 0x6c0) as i64 } else { 0 }, ix: k, tw: false }
    }).collect();
    t0 = pf(0, t0);
    // 사거리 재현 대조: 같은 틱에 AI 가 1082a90 으로 낸 값과 내 식(쿨 무시 · 칸 있음만) — 12-02: LAB_SPELLDBG 일 때만
    if eng.dbg { for a in 0..st.len() { for b in 0..st.len() {
        if crate::hooks::AIREACH_T[a][b].load(std::sync::atomic::Ordering::Relaxed) + 1 != t { continue; }
        let ai = crate::hooks::AIREACH[a][b].load(std::sync::atomic::Ordering::Relaxed) as i64;
        let mine = (0..4).filter(|&k| slot_ok(&st[a], k, &st[b])).filter_map(|k| slot_reach(&st[a], k, &st[b])).max().unwrap_or(0);
        eng.rchk.0 += 1; if ai == mine { eng.rchk.1 += 1; } eng.rchk.2 += (ai - mine).abs() as u64;
        if eng.rchk.3.len() < 12 && ai != mine { eng.rchk.3.push((a, b, ai, mine)); }
    } } }
    let n = st.len();
    let st = &st[..];
    if t >= eng.tw_at { eng.tw_at = t + 30; eng.tw = sm.towers().into_iter().filter(|t| t.2).map(|(h, team, _)| { let ep = sm.ent_ptr(h); let (x, y) = sm.pos(h).unwrap_or((0, 0));
        // 12-02 가볍게: 지금 막 살아 있는 개체 표에서 받은 포인터라 직접 읽기(뒤의 flash_to 에서 다시 읽을 땐 그사이 부서졌을 수 있어 안전 읽기 유지)
        P { h, e: h, team, x: x as i64, y: y as i64, hp: 1, mx: 1, alive: true, ep, lv: if ep != 0 { (rf(ep + 0x648) as i64).clamp(1, 60) } else { 1 }, cd: [0; 4], ms: 0, ix: usize::MAX, tw: true } }).collect(); }
    for i in 0..n { eng.phist[i][t % 64] = (st[i].x, st[i].y); eng.ehist[i][t % 64] = if st[i].alive { st[i].hp + sm.pget(136, st[i].e) as i64 } else { 0 }; } // 12-09 HP+보호막(기술 피해 기억용)
    // 점멸 확인(12-01): 1틱·30틱 뒤 실제 위치
    let mut keepf = vec![];
    for (i, t0, fx, fy) in std::mem::take(&mut eng.fcheck) {
        let dt = t - t0;
        if dt == 1 || dt == 30 { let (x, y) = (st[i].x, st[i].y); let _ = writeln!(out, "{{\"t\":\"flashpos\",\"tick\":{t0},\"i\":{i},\"dt\":{dt},\"from\":[{fx},{fy}],\"pos\":[{x},{y}],\"alive\":{}}}", st[i].alive); }
        if dt < 30 { keepf.push((i, t0, fx, fy)); }
    }
    eng.fcheck = keepf;
    // 점화 지속 피해(1초마다 5번)
    let mut keep = vec![];
    for (src, tgt, amt, next, left) in std::mem::take(&mut eng.dots) {
        if t < next { keep.push((src, tgt, amt, next, left)); continue; }
        if sm.alive(tgt) { sm.sp_dmg_fixed(src, tgt, amt); }
        if left > 1 { keep.push((src, tgt, amt, t + tk(cf.ignite_interval_s, tps), left - 1)); }
    }
    eng.dots = keep;
    t0 = pf(2, t0);

    // 12-02: 시야 점검(10초 뒤 — 시작 틱엔 시야 계산 전이라 다 보임): 적끼리 보이는 쌍 수(기지에 있으면 0 가까이여야 함)
    if t == 10 * tps { let foe: usize = (0..n).map(|i| (0..n).filter(|&j| st[j].team != st[i].team && sm.vis(st[i].team, st[j].e)).count()).sum(); let _ = writeln!(out, "{{\"t\":\"vischeck10s\",\"enemy_visible_pairs\":{foe}}}"); }
    // 12-02 점멸 회피: 시전 개시 기록(이번 틱에 잡힌 것)
    for c in crate::hooks::take_casts() {
        // 12-10 채널 중 스킬 시전 기록(teleport.block_skills 켜면 0 이어야 함 · 게임 데모처럼 챔피언 이름을 모를 때도 판정용)
        if let Some(tp) = eng.tp.get(c.i).copied().flatten() { let _ = writeln!(out, "{{\"t\":\"tpcast\",\"tick\":{t},\"i\":{},\"k\":{},\"after\":{},\"block\":{}}}", c.i, c.k, t.saturating_sub(tp.start), crate::spcfg::c().tp_block_skills); }
        if let Some(mut th) = threat_of(&c, st) {
            // 12-09 알아챔(사용자): 상대 팀이 시전자를 지금 보면 시전 시작 틱에 알아챈다 · 안 보이면 나중에(투사체가 숨은 곳을 벗어나거나 시전자가 나올 때)
            eng.notice[0] += 1;
            if crate::spcfg::c().dodge_notice_s < 0.0 || sm.vis(th.team ^ 1, st[c.i].e) { th.seen = c.t; eng.notice[1] += 1; } // 음수 = 끔(12-02 방식: 시전 순간 알고 반응 지연 없음)
            eng.threats.push(th);
        }
        if eng.projlog { let _ = writeln!(out, "{{\"t\":\"skillcast\",\"tick\":{t},\"t0\":{},\"i\":{},\"k\":{},\"ct\":{},\"kind\":{},\"a\":{},\"b\":{},\"fire\":{},\"shape\":{:?},\"margin\":{},\"form\":{},\"got\":{},\"cpos\":[{},{}]}}",
            c.t, c.i, c.k, c.ct, c.kind, c.a as i64, c.b as i64, c.fire, c.shape, c.margin, c.form, c.got_shape, st.get(c.i).map_or(0, |p| p.x), st.get(c.i).map_or(0, |p| p.y)); } // 조사 전용(LAB_PROJLOG — 게임 모드에선 안 씀: 1회 13MB)
    }
    // 12-02 점멸 회피 조사(LAB_PROJLOG=1): 투사체 위치를 매 틱 · 새 투사체면 시전자 쿨 배열도(어느 칸이 막 돌기 시작했나 = 어느 기술인가)
    if eng.projlog {
        let pj = sm.proj_list();
        if !pj.is_empty() {
            let mut s2 = String::new();
            for (h, x, y, c, tm, end) in &pj {
                let who = (0..n).find(|&k| st[k].e == *c);
                let new = eng.proj_seen.insert(*h);
                let extra = if new { who.map(|k| format!(",\"cd\":{:?},\"cpos\":[{},{}]", st[k].cd, st[k].x, st[k].y)).unwrap_or_default() } else { String::new() };
                let cv = who.map_or(-1, |k| sm.vis(1 - st[k].team.min(1), st[k].e) as i64); // 12-09: 시전자가 상대 팀에 보이나 · 투사체 핸들 그대로 시야 함수에 넣으면?
                s2 += &format!("{{\"h\":{h},\"x\":{x},\"y\":{y},\"c\":{},\"tm\":{tm},\"end\":{end},\"cv\":{cv},\"pv\":[{},{}]{extra}}},", who.map_or(-1, |k| k as i64), sm.vis(0, *h) as u8, sm.vis(1, *h) as u8);
            }
            s2.pop();
            let _ = writeln!(out, "{{\"t\":\"proj\",\"tick\":{t},\"p\":[{s2}],\"pl\":[{}]}}", (0..n).map(|k| format!("[{},{},{}]", st[k].x, st[k].y, st[k].alive as u8)).collect::<Vec<_>>().join(","));
        }
    }
    // 12-02: CC 잠금 — 주문이 하나라도 쿨이 돈 선수만 CC 를 읽는다(가볍게)
    for i in 0..n {
        eng.lock[i] = 0;
        if !st[i].alive || t < eng.gcd[i] || !eng.slots[i].iter().any(|(_, r)| t >= *r) { continue; }
        for (k, _) in sm.sp_cc(st[i].e) { eng.lock[i] |= match k { 0 | 6 => 1 | 4, 1 | 7 | 8 | 9 => 1, 5 => 2, _ => 0 }; }
    }
    // 12-02 점멸 회피: 맞기 react_s 전에 위험 구역 안이면 안전한 자리로 점멸(없으면 그냥 맞음)
    eng.threats.retain(|th| t <= th.until + 8); // 12-09: 맞은 뒤 피해 기억(6틱)까지 남김 — 회피·방어막은 h > t 만 보니 영향 없음
    // 12-09 숨은 시전 알아채기: 날아가는 것(속도>0)은 시전 지점에서 hidden_reveal 칸 날아간 틱(투사체 핸들은 시야 함수에 못 넣음 — 계산기 실측 12-09) · 시전자가 보이게 되면 그 틱
    //   날아오는 게 없는 숨은 기술(즉발·지연 범위)은 맞는 순간까지 못 알아챔
    let rv = un(cf.dodge_reveal);
    for th in eng.threats.iter_mut().filter(|th| th.seen == usize::MAX) {
        if th.speed > 0 && t >= th.launch + (rv / th.speed) as usize { th.seen = t; eng.notice[2] += 1; }
        else if st.get(th.caster).map_or(false, |p| p.alive && sm.vis(th.team ^ 1, p.e)) { th.seen = t; eng.notice[3] += 1; }
    }
    if cf.dodge_on && !eng.threats.is_empty() { for i in 0..n { dodge(eng, sm, st, i, t, out); } }
    // 12-09(유저) 기술 피해 기억: 맞은 틱(2틱 전)에 그 구역 안에 있던 상대 챔피언이 그 사이 잃은 HP = 이 시전자·이 칸 기술의 피해(경기 중 최고치)
    //   선수가 「저 기술은 아프다」를 겪어서 아는 것 — 처음 보는 기술은 모름
    //   2차(12-09 첫 시험: 같은 궁에 두 번 방어막을 썼는데 한 번도 기억 안 됨) — 방어막이 막으면 HP 가 안 줄고 실제 피해 틱이 예상과 몇 틱 어긋남
    //   → HP+보호막을 맞기 1틱 전 ~ 맞은 뒤 6틱 사이 감소로 · 그 사이 방어막을 쓴 선수는 제외(보호막이 늘어 감소가 작게 잡힘)
    //   3차(12-09 디버그 skhit: 소총수 궁 실제 피해가 예상 틱보다 4~6틱 일찍 — 741·1126) → 창 = 맞기 LB 틱 전 ~ LW 틱 뒤
    const LW: usize = 6; const LB: usize = 10;
    if t > LW + LB + 1 { for th in eng.threats.iter() { for j in 0..n {
        if st[j].team == th.team || !st[j].alive || eng.br_last[j] + LW + LB + 1 >= t && eng.br_last[j] != 0 { continue; }
        let (px, py) = eng.phist[j][(t - LW) % 64];
        if threat_hit(th, px, py, 0) != Some(t - LW) { continue; }
        let before = eng.ehist[j][(t - LW - LB) % 64]; let drop = before - eng.ehist[j][t % 64];
        if eng.dbg { let _ = writeln!(out, "{{\"t\":\"skhit\",\"tick\":{t},\"c\":{},\"k\":{},\"j\":{j},\"hit\":{},\"e\":[{}]}}", th.caster, th.k, t - LW, (0..=LW + LB).map(|d| eng.ehist[j][(t - LW - LB + d) % 64].to_string()).collect::<Vec<_>>().join(",")); }
        if before > 0 && drop > 0 { let e = eng.skdmg.entry((th.caster, th.k)).or_insert(0); if drop > *e { *e = drop; } eng.br_stat[3] += 1; }
    } } }
    if cf.br_on && !eng.threats.is_empty() { for i in 0..n { barrier_react(eng, sm, st, i, t, out); } }
    // 정화: 매 틱 — 오래 묶이는 CC(기절·속박·도발·공포·매혹·공격/기술 봉인)가 0.4초 이상 남고, 적 챔피언이 6칸 안에 있거나 HP 50% 미만
    for i in 0..n {
        // 12-09(유저 「지금 완전 바로 풀거든? 0.1초 걸리게」): 판단한 틱 + delay_s 에 CC 를 푼다(쿨은 판단 때 돈다 · 그 사이 죽으면 안 풂)
        if eng.cl_pend[i] != 0 && t >= eng.cl_pend[i] + tk(cf.cleanse_delay_s, tps) { let t1 = eng.cl_pend[i]; eng.cl_pend[i] = 0; if st[i].alive { cleanse_now(sm, st, i, t, out, t1, eng.tps); } }
        if !st[i].alive { continue; }
        if !eng.dbg && !eng.ready(i, Sp::Cleanse, t) { continue; } // 12-02 가볍게
        let cc = sm.sp_cc(st[i].e);
        if eng.dbg { for (k, left) in &cc { let c = &mut eng.ccseen[(*k as usize).min(15)]; c.0 += 1; c.1 = c.1.max(*left as usize); } }
        if !eng.ready(i, Sp::Cleanse, t) { continue; }
        let hard = cc.iter().any(|(k, left)| matches!(k, 1 | 2 | 3 | 4 | 5 | 7 | 8 | 9) && *left as usize >= tk(cf.cleanse_min_cc_s, tps));
        let near = near(st, i, cf.cleanse_enemy_range);
        if hard && (near || st[i].hp * 100 < st[i].mx * cf.cleanse_hp_below) {
            let d = tk(cf.cleanse_delay_s, tps); eng.spend(i, Sp::Cleanse, t);
            if d == 0 { cleanse_now(sm, st, i, t, out, t, tps); } else { eng.cl_pend[i] = t.max(1); } // 판단한 틱
        }
    }

    t0 = pf(3, t0);
    // 폭딜: 1초 안에 최대 HP 25% 이상 잃고 HP 35% 미만, 적 챔피언 6칸 안 → 방어막·회복(나 또는 근처 아군) + 탈진
    for i in 0..n {
        let r = &mut eng.hist[i]; let k = t % 64;
        if !st[i].alive { *r = [0; 64]; continue; }
        r[k] = st[i].hp;
        // 12-02 가볍게: HP 45% 미만일 때만 1초 최고치를 훑는다(조건 순서만 바꿈 — 결과 같음)
        if st[i].hp * 100 >= st[i].mx * cf.burst_hp_below { continue; }
        let w = tk(cf.burst_window_s, tps).clamp(1, 64);
        let peak = (0..w).map(|d| r[(t + 64 - d) % 64]).max().unwrap_or(0);
        let drop = peak - st[i].hp;
        if drop * 100 >= st[i].mx * cf.burst_drop_pct && near(st, i, cf.burst_enemy_range) {
            save(eng, sm, st, i, 0, t, out, "burst", st[i].hp * 100 < st[i].mx * cf.burst_move_hp_below); // 12-01 완화: 폭딜 뒤 점멸 HP 25% → 35%
            exhaust_for(eng, sm, st, i, t, out, "burst");
        }
    }

    t0 = pf(4, t0);
    // 잡으러 간 적(5초 기억)의 HP 가 50% 이하로 떨어지고 6칸 안이면 점화
    for i in 0..n {
        if !cf.commit_on { break; }
        let (j, until) = eng.commit[i];
        if t > until || j >= n || !st[i].alive || !st[j].alive { continue; }
        let dd = d2(&st[i], &st[j]);
        if eng.ready(i, Sp::Ignite, t) && dd <= sq(un(cf.commit_ignite_range)) && st[j].hp * 100 <= st[j].mx * cf.commit_ignite_hp { ignite(eng, sm, st, i, j, t, out, "kill_commit"); } // 12-01 완화: 60% → 75%
        else if eng.ready(i, Sp::Flash, t) && st[j].hp * 100 <= st[j].mx * cf.commit_flash_tgt_hp && st[i].hp * 100 >= st[i].mx * cf.commit_flash_my_hp && flash_in_ok(st, i, j, tps) && !eng.dash_reaches(st, i, j, tps) && eng.approaching(st, i, j, t) { flash_to(eng, sm, st, i, j, t, out, "kill_commit"); }
        else if eng.ready(i, Sp::Ghost, t) && dd >= sq(un(cf.commit_ghost_min_dist)) && st[j].hp * 100 <= st[j].mx * cf.commit_ghost_tgt_hp { ghost(eng, sm, st, i, j, t, out, "kill_commit"); }
        // 서폿 탈진: 아군이 잡으러 간 적(60% 이하, 탈진 보유자에게서 6칸 안)
        if st[j].hp * 100 <= st[j].mx * cf.commit_exhaust_tgt_hp && sm.vis(st[i].team, st[j].e) { if let Some(c) = (0..n).find(|&c| st[c].team == st[i].team && st[c].alive && eng.ready(c, Sp::Exhaust, t) && d2(&st[c], &st[j]) <= sq(un(cf.commit_exhaust_range))) {
            let b = exhaust_buff(tps); sm.sp_buff(st[j].e, &b);
            eng.spend(c, Sp::Exhaust, t); logs(out, sm, st, t, c, Sp::Exhaust, j, "kill_commit");
        } }
    }

    t0 = pf(5, t0);
    // 점화(12-01 완화): 6칸 안에 HP 50% 이하 적 챔피언이 있으면 그중 HP 비율이 가장 낮은 적에게 — 교전 중 반피 아래 적에게 거는 롤 방식
    for i in 0..n {
        if !cf.lowhp_ignite_on || !st[i].alive || !eng.ready(i, Sp::Ignite, t) { continue; }
        if let Some(j) = (0..n).filter(|&j| st[j].team != st[i].team && st[j].alive && st[j].hp * 100 <= st[j].mx * cf.lowhp_ignite_hp && d2(&st[i], &st[j]) <= sq(un(cf.lowhp_ignite_range))).min_by_key(|&j| st[j].hp * 1000 / st[j].mx) {
            ignite(eng, sm, st, i, j, t, out, "low_hp");
        }
    }

    t0 = pf(6, t0);
    // 12-09 텔레포트 채널(06 §1-2): 제자리 고정(이속 버프 하한 40% 라 매 틱 좌표 복원) · CC·사망·대상 사망이면 취소 · 끝나면 착지 재검사 뒤 이동
    for i in 0..n {
        if eng.home[i] == (0, 0) && st[i].alive { eng.home[i] = (st[i].x, st[i].y); }
        if st[i].alive && (sq(st[i].x - eng.home[i].0) + sq(st[i].y - eng.home[i].1)) > sq(25 * U) { eng.field[i] = (st[i].x, st[i].y); }
        if eng.tp[i].is_some() { tp_step(eng, sm, st, i, t, out); }
        // 12-09 계획 A: 텔레포트로 합류할 수 있는 선수면 「채널 뒤 도착 틱」을 알려 둔다(게임 합류 이득이 걸어서 못 갈 때 이 값으로 시뮬)
        let can = cf.tp_join_on && cf.tp_join_sim && st[i].alive && eng.tp[i].is_none() && t >= tk(cf.tp_join_min_game_s, eng.tps) && eng.ready(i, Sp::Teleport, t);
        if i < 16 { crate::hooks::TPSUB[i].store(if can { tk(cf.tp_channel_s, eng.tps).max(1) } else { 0 }, std::sync::atomic::Ordering::Relaxed); }
        // 12-10(유저 「텔포로 오는 아군도 그 자리 아군 전력에 넣자」): 채널 중이면 남은 틱 + 착지점을 탐침에 알린다 → 게임 합류 이득(다른 아군의 평가)이
        //   이 선수를 「참가 아군 · 남은 채널 틱 뒤 도착」으로 센다(teleport.count_incoming_for_allies · RE 2026-12-10_합류이득-참가아군-텔포주입)
        if i < 16 {
            let v = match eng.tp[i] { Some(tp) if (cf.tp_incoming || cf.tp_keep_fight) && st[i].alive && t < tp.end => { let (lx, ly) = tp_dest(eng, sm, st, i, &tp); (tp.end - t, lx.max(0) as usize, ly.max(0) as usize) } _ => (0, 0, 0) };
            crate::hooks::TPIN[i].store(v.0, std::sync::atomic::Ordering::Relaxed); crate::hooks::TPINX[i].store(v.1, std::sync::atomic::Ordering::Relaxed); crate::hooks::TPINY[i].store(v.2, std::sync::atomic::Ordering::Relaxed);
        }
    }
    tp_watch(eng, st, t, out);
    // 12-09 끝내기 텔레포트(유저): 적 넥서스 앞 우리 미니언·아군 옆으로 텔레포트하면 끝낼 수 있나 — 후보와 목적지를 탐침에 알린다(15틱마다 개체 표 한 바퀴)
    if cf.tp_finish_on { fin_candidates(eng, sm, st, t); }
    obj_watch(eng, sm, st, t, out); // 12-09 오브젝트 싸움 감시 + (obj_join.on) 멀리 있는 우리 편 합류 텔레포트
    // 판단 신호
    let mut jsim: Vec<Option<[i64; 4]>> = vec![None; n]; // 계획 A: 이번 틱 게임 시뮬 결과 [d_나포함−d_아군만, 증분판정|절대판정<<8|a8<<16, f?x/2:0, 교전 대상]
    for (rva, i, _t0, v) in crate::hooks::take_sig() {
        if i >= n || !st[i].alive { continue; }
        match rva {
            0x12217b1 => { jsim[i] = Some(v); }
            // 탈출 중 맞을 피해 합(v0) ≥ HP(v1): 이대로 걸어 나가면 죽는다고 AI 가 본 순간 → 버틸 만큼만 막을 수 있으면 방어막·회복, 아니면 점멸·유체화
            0xf79e40 => {
                let (sum, hp, mx) = (v[0], v[1].max(1), v[2].max(1));
                if !cf.lethal_on { continue; }
                if hp * 100 >= mx * cf.lethal_min_hp { save(eng, sm, st, i, sum - hp, t, out, "escape_lethal", true); }
                exhaust_for(eng, sm, st, i, t, out, "ally_escape_lethal");
            }
            // 그냥 도망(RunAway): HP 35% 미만이고 적이 3.5칸 안이면 점멸, 아니면 유체화
            0xfbd7f0 => {
                if !cf.runaway_on { continue; }
                let close = near(st, i, cf.runaway_enemy_range);
                if st[i].hp * 100 < st[i].mx * cf.runaway_hp_below && close && eng.ready(i, Sp::Flash, t) && flash(eng, sm, st, i, t, false, out) {}
                else if eng.ready(i, Sp::Ghost, t) && close { ghost(eng, sm, st, i, i, t, out, "runaway"); }
            }
            // 도망치는 적(v1)을 못 따라잡음: 점화(대상 HP 35% 이하) → 유체화(40% 미만) → 점멸(15% 미만)
            0x1052070 => {
                if !cf.chase_on { continue; }
                let j = v[1]; if j < 0 || j as usize >= n { continue; } let j = j as usize; if !st[j].alive { continue; }
                let dist2 = d2(&st[i], &st[j]);
                if eng.ready(i, Sp::Ignite, t) && dist2 <= sq(un(cf.chase_ignite_range)) && st[j].hp * 100 <= st[j].mx * cf.chase_ignite_hp {
                    ignite(eng, sm, st, i, j, t, out, "chase_finish");
                } else if eng.ready(i, Sp::Ghost, t) && st[j].hp * 100 < st[j].mx * cf.chase_ghost_tgt_hp && st[i].hp * 100 >= st[i].mx * cf.chase_ghost_my_hp {
                    ghost(eng, sm, st, i, j, t, out, "chase");
                } else if eng.ready(i, Sp::Flash, t) && st[j].hp * 100 < st[j].mx * cf.chase_flash_tgt_hp && st[i].hp * 100 >= st[i].mx * cf.chase_flash_my_hp && flash_in_ok(st, i, j, tps) && !eng.dash_reaches(st, i, j, tps) && eng.approaching(st, i, j, t) {
                    flash_to(eng, sm, st, i, j, t, out, "chase");
                }
            }
            // AI 가 「지금 싸움을 걸면 잡을 만한 적」(v1 = 대상 id)으로 골랐을 때: 대상 HP 50% 이하·6칸 안이면 점화(싸움 확정 시점)
            0x121f070 => {
                // 12-01(사용자): 잡을 만한 적은 적 챔피언만. AI 가 챔피언이 아닌 대상을 새로 고르면 그 전 기억을 지운다(낡은 기억으로 점멸한 10607틱 사례)
                let id = v[1]; let Some(j) = (0..n).find(|&j| st[j].e != 0 && (st[j].e as i64 - 1 == id)) else { eng.unmapped += 1; eng.commit[i] = (usize::MAX, 0); continue };
                if st[j].team == st[i].team || !st[j].alive { eng.commit[i] = (usize::MAX, 0); continue; }
                if !cf.commit_on { continue; }
                eng.commit[i] = (j, t + tk(cf.commit_memory_s, eng.tps)); // 이 적을 잡으러 간다 — 1.5초 동안 기억(~~5초~~ 12-01)
            }
            // 12-09 합류 이득(0x12217b0 · 06 §2-1·§3 #3): v = [−1 = 평가 포기, 내 도착틱, horizon 틱, 교전 대상 적]
            0x1051290 => {
                let (r0, arr, hz, j) = (v[0], v[1], v[2].max(1), v[3]);
                if j < 0 || j as usize >= n || eng.tp[i].is_some() { continue; } let j = j as usize;
                if !st[j].alive || st[j].team == st[i].team { continue; }
                let far = r0 == -1 && arr > hz;
                if far { eng.tp_stat[6] += 1; }
                // 12-09(유저 「오브젝트 합류 때도 쓰나?」) 점검: 교전 대상 근처 우리 편 중 오브젝트 플랜(Epic 11 · Serpen 12)이 있나 — [평가 오브젝트, 시작 오브젝트, 평가 그 밖, 시작 그 밖, 나도 오브젝트 플랜, 내 HP·적 근처 등으로 탈락(오브젝트)]
                let obj = far && (0..n).any(|a| a != i && st[a].team == st[i].team && st[a].alive && is_obj(eng.ptag[a]) && d2(&st[a], &st[j]) <= sq(un(cf.tp_ally_near)));
                if far { eng.obj_stat[if obj { 0 } else { 2 }] += 1; if obj && is_obj(eng.ptag[i]) { eng.obj_stat[4] += 1; } }
                let ep = if far { obj_ep_at(eng, st[i].team, st[j].x, st[j].y, t) } else { None }; if let Some(k) = ep { eng.obj_ep[k].eval = true; eng.obj_stat[5] += 1; }
                if far && cf.tp_join_on && t >= tk(cf.tp_join_min_game_s, eng.tps) && eng.ready(i, Sp::Teleport, t) /* 12-09: 경기 시작 N초 전에는 합류 텔레포트 안 함(0 = 제한 없음) */ { let go = tp_join(eng, sm, st, i, j, t, arr, hz, jsim[i], out); if go { eng.obj_stat[if obj { 1 } else { 3 }] += 1; if let Some(k) = ep { eng.obj_ep[k].tp = true; } }; if go { continue; } eng.tp_stat[7] += 1; }
                if !cf.ghost_join_on || !eng.ready(i, Sp::Ghost, t) { continue; }
                let g = cf.ghost_ms_pct.max(0);
                if far { if cf.ghost_far_on && arr * 100 / (100 + g) <= hz { eng.gh_stat[1] += 1; ghost(eng, sm, st, i, j, t, out, "join_far"); } }
                else if r0 != -1 && arr >= tk(cf.ghost_join_min_s, tps) as i64 { eng.gh_stat[0] += 1; ghost(eng, sm, st, i, j, t, out, "join_late"); }
            }
            // 12-09 끝내기 텔레포트: 넥서스 마무리 시뮬 「나 포함」 v = [넥서스 파괴 틱, 우리 전멸 틱, 나 없이 파괴 틱, 나 없이 전멸 틱](−1 = 못 깸)
            0x11678a1 => { if eng.tp[i].is_none() { tp_finish(eng, sm, st, i, t, v, out); } }
            0x11678a2 | 0x11678a3 | 0x11678a4 => { let _ = writeln!(out, "{{\"t\":\"finraw\",\"k\":\"{}\",\"tick\":{t},\"i\":{i},\"v\":[{},{},{},{}]}}", match rva { 0x11678a2 => "with", 0x11678a3 => "game", _ => "flag_v" }, v[0], v[1], v[2], v[3]); }
            // 12-09 큰 플랜 전환(0xfca570 · 06 §2-2·§2-3·§3 #4): v = [옛 태그, 새 태그]
            0xfa8780 => {
                let (old, new) = (v[0], v[1]);
                eng.ptag[i] = new; // 12-09 오브젝트 합류 점검용 현재 큰 플랜
                if eng.tp[i].is_some() { continue; }
                if new == cf.tag_defense { defense(eng, sm, st, i, t, out); }
                else if new == cf.tag_line && cf.tp_lane_on { lane_return(eng, sm, st, i, old, t, out); }
            }
            _ => {}
        }
    }
    pf(7, t0);
}

/// 정화 실제 적용(12-09 지연 분리): CC 풀기 + 강인함 버프 · 기록 "decided" = 쓰기로 한 틱
unsafe fn cleanse_now(sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String, t_dec: usize, tps: usize) {
    let cf = crate::spcfg::c();
    sm.sp_clearcc(st[i].e);
    let mut b = BuffV1::timed("summoner_cleanse", tk(cf.cleanse_s, tps)); b.toughness = cf.cleanse_toughness.max(0) as usize; sm.sp_buff(st[i].e, &b);
    logs(out, sm, st, t, i, Sp::Cleanse, i, "hard_cc");
    if out.ends_with("}\n") { out.truncate(out.len() - 2); let _ = writeln!(out, ",\"decided\":{t_dec}}}"); }
}
/// 12-09(유저) 상대 시전 반응 방어막: 점멸 회피와 같은 알아챔 규칙(알아챈 틱 + notice_react_s 뒤부터) · react_s 안에 맞는 기술 ·
///   예상 피해(이번 경기 그 시전자·그 칸 기술의 실제 피해 최고치)가 지금 HP 의 est_dmg_pct_of_hp% 이상(또는 HP 이상) — 모르면 궁이거나 내 HP unknown_hp_below_pct% 미만
///   점멸 회피가 같은 틱에 먼저 돈다(피했으면 gcd 로 이번 틱 방어막 안 씀)
unsafe fn barrier_react(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String) {
    let (tps, cf) = (eng.tps, crate::spcfg::c());
    if !st[i].alive || !eng.ready(i, Sp::Barrier, t) { return; }
    let react = tk(cf.br_react_s, tps).max(1); let m = un(cf.dodge_margin); let hp = st[i].hp;
    let pick = eng.threats.iter().filter(|th| th.team != st[i].team && th.seen != usize::MAX && t >= th.seen + nt_of(eng, i, th))
        .filter_map(|th| threat_hit(th, st[i].x, st[i].y, m).filter(|&h| h > t && h - t <= react).map(|h| (h, th)))
        .filter_map(|(h, th)| { let est = eng.skdmg.get(&(th.caster, th.k)).copied();
            let go = match est { Some(d) => d * 100 >= hp * cf.br_dmg_pct || d >= hp, None => (cf.br_ult_always && th.k == 3) || hp * 100 < st[i].mx * cf.br_hp_below };
            if go { Some((h, th.clone(), est)) } else { None } })
        .min_by_key(|x| x.0);
    let Some((h, th, est)) = pick else { return };
    sm.sp_shield(st[i].e, (st[i].mx * cf.barrier_pct / 100).max(0) as usize, tk(cf.barrier_s, tps)); eng.spend(i, Sp::Barrier, t);
    eng.br_stat[0] += 1; eng.br_stat[if est.is_some() { 1 } else { 2 }] += 1;
    let _ = writeln!(out, "{{\"t\":\"spell\",\"tick\":{t},\"i\":{i},\"s\":\"Barrier\",\"tgt\":{i},\"why\":\"react\",\"hp0\":{hp},\"est\":{},\"th\":{{\"k\":{},\"form\":{},\"hit\":{h},\"r\":{},\"t0\":{},\"seen\":{},\"c\":{},\"nt\":{}}}}}", est.unwrap_or(-1), th.k, th.form, th.r, th.t0, th.seen, th.caster, nt_of(eng, i, &th));
}
fn near(st: &[P], i: usize, units: f64) -> bool { let r = un(units); ne(st, i).map_or(false, |j| d2(&st[i], &st[j]) <= r * r) }
unsafe fn logs(out: &mut String, sm: &Sim, st: &[P], t: usize, i: usize, s: Sp, tgt: usize, why: &str) {
    let e = st[tgt].e; let (hp, _) = sm.hp(e).unwrap_or((0, 0));
    let _ = writeln!(out, "{{\"t\":\"spell\",\"tick\":{t},\"i\":{i},\"s\":\"{s:?}\",\"tgt\":{tgt},\"why\":\"{why}\",\"hp0\":{},\"hp1\":{hp},\"sh\":{},\"buffs\":{}}}", st[tgt].hp, sm.pget(136, e), sm.buffs(e));
}
/// 살리기: gap = 더 버텨야 할 HP(0 = 모름·폭딜). 방어막(나) → 회복(나) → 회복(8칸 안 아군이 대신) → [move 면] 점멸(적 5칸 안) → 유체화
unsafe fn save(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, gap: i64, t: usize, out: &mut String, why: &str, mv: bool) {
    let (tps, mx, n) = (eng.tps, st[i].mx, st.len()); let cf = crate::spcfg::c();
    if eng.ready(i, Sp::Barrier, t) && gap <= mx * cf.barrier_pct / 100 {
        sm.sp_shield(st[i].e, (mx * cf.barrier_pct / 100).max(0) as usize, tk(cf.barrier_s, tps)); eng.spend(i, Sp::Barrier, t); logs(out, sm, st, t, i, Sp::Barrier, i, why); return;
    }
    let healer = if eng.ready(i, Sp::Heal, t) { Some(i) } else { (0..n).find(|&c| c != i && st[c].team == st[i].team && st[c].alive && eng.ready(c, Sp::Heal, t) && d2(&st[c], &st[i]) <= sq(un(cf.heal_ally_range))) };
    if let Some(c) = healer { if gap <= mx * cf.heal_pct / 100 {
        // 회복: 쓴 사람과 대상(나 또는 가장 다친 근처 아군) 각자 최대 HP 15% + 이속 30% 1초
        let tgt = if c == i { (0..n).filter(|&j| j != c && st[j].team == st[c].team && st[j].alive && d2(&st[c], &st[j]) <= sq(un(cf.heal_ally_range))).min_by_key(|&j| st[j].hp * 1000 / st[j].mx) } else { Some(i) };
        for x in std::iter::once(c).chain(tgt) {
            sm.sp_heal(st[c].e, st[x].e, (st[x].mx * cf.heal_pct / 100).max(0) as usize);
            let mut b = BuffV1::timed("summoner_heal_ms", tk(cf.heal_ms_s, tps)); b.move_speed_mult = cf.heal_ms_pct as i32; sm.sp_buff(st[x].e, &b);
        }
        eng.spend(c, Sp::Heal, t); logs(out, sm, st, t, c, Sp::Heal, i, why);
        // 12-02: 실제로 회복받은 선수(쓴 사람 + 아군 한 명)를 "to" 로 — 내가 쓴 경우 같이 받은 아군이 기록에 없어 앱이 이펙트를 못 그렸다
        if out.ends_with("}\n") { out.truncate(out.len() - 2); let _ = writeln!(out, ",\"to\":[{}]}}", std::iter::once(c).chain(tgt).map(|x| x.to_string()).collect::<Vec<_>>().join(",")); }
        return;
    } }
    if !mv { return; }
    if eng.ready(i, Sp::Flash, t) && near(st, i, cf.save_flash_enemy_range) && flash(eng, sm, st, i, t, false, out) { return; }
    if eng.ready(i, Sp::Ghost, t) { ghost(eng, sm, st, i, i, t, out, why); }
}
/// 탈진: 8칸 안 같은 팀 탈진 보유자가, 이 아군에게 가장 가까운 적(5칸 안)에게 — 둔화 30% · 주는 피해 35% 감소 3초
unsafe fn exhaust_for(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String, why: &str) {
    let n = st.len();
    let cf = crate::spcfg::c();
    let Some(e) = ne(st, i).filter(|&j| d2(&st[i], &st[j]) <= sq(un(cf.exhaust_enemy_near_ally)) && sm.vis(st[i].team, st[j].e)) else { return }; // 12-02: 보이는 적만
    let Some(c) = (0..n).find(|&c| st[c].team == st[i].team && st[c].alive && eng.ready(c, Sp::Exhaust, t) && d2(&st[c], &st[e]) <= sq(un(cf.exhaust_caster_range))) else { return };
    let b = exhaust_buff(eng.tps); sm.sp_buff(st[e].e, &b);
    eng.spend(c, Sp::Exhaust, t); logs(out, sm, st, t, c, Sp::Exhaust, e, why);
}
/// 점화: 치유 감소 40% 5초 + 고정 피해(대상 최대 HP 12%)를 1초마다 5번
unsafe fn ignite(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, j: usize, t: usize, out: &mut String, why: &str) {
    if !sm.vis(st[i].team, st[j].e) { eng.vis_skip += 1; return; } // 12-02 1호기: 부쉬에 숨은 적에게 점화(00:41 Looper→Aspect) → 우리 팀이 지금 보는 적에게만
    let tps = eng.tps; let cf = crate::spcfg::c(); let ign = st[j].mx * cf.ignite_total_pct / 100;
    let mut b = BuffV1::timed("summoner_ignite", tk(cf.ignite_debuff_s, tps)); b.heal_reduce = cf.ignite_heal_reduce.max(0) as usize; sm.sp_buff(st[j].e, &b);
    eng.dots.push((st[i].e, st[j].e, (ign / cf.ignite_pulses).max(1) as usize, t, cf.ignite_pulses as usize)); eng.spend(i, Sp::Ignite, t); logs(out, sm, st, t, i, Sp::Ignite, j, why);
}
/// 탈진 버프(설정값): 이속·공격력·주문력 감소
fn exhaust_buff(tps: usize) -> BuffV1 { let c = crate::spcfg::c(); let mut b = BuffV1::timed("summoner_exhaust", tk(c.exhaust_s, tps)); b.move_speed_mult = -(c.exhaust_slow_pct as i32); b.attack_mult = -(c.exhaust_atk_pct as i32); b.magic_power_mult = -(c.exhaust_ap_pct as i32); b }
/// 유체화: 이속 +N% (기본 35% 6초)
unsafe fn ghost(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, tgt: usize, t: usize, out: &mut String, why: &str) {
    if (why == "kill_commit" || why == "chase") && tgt < st.len() && st[tgt].team != st[i].team && !sm.vis(st[i].team, st[tgt].e) { eng.vis_skip += 1; return; } // 12-02: 안 보이는 적을 쫓으며 유체화 안 함
    let cf = crate::spcfg::c(); let mut b = BuffV1::timed("summoner_ghost", tk(cf.ghost_s, eng.tps)); b.move_speed_mult = cf.ghost_ms_pct as i32; sm.sp_buff(st[i].e, &b); eng.spend(i, Sp::Ghost, t); logs(out, sm, st, t, i, Sp::Ghost, tgt, why);
}

// ── 12-02 점멸 회피(사용자 설계: 시전된 순간 궤도·범위가 정해짐 → 맞을 것 같으면 점멸로 피함 · 피할 자리가 더 위험하면 그냥 맞음) ──
// 근거 = 0.7.4 RE(REPORT tfm2_summoner_spells\RE\2026-12-02_점멸회피-시전개시-기술모양.md) · 계산기 실측: 투사체는 t0+fire 보다 2틱 뒤에 나타남 · 모양 속도 단위 = 좌표/틱
/// 위험 구역: form 2 = 시전자에서 뻗는 선(시작 c · 방향 u · 길이 len · 반폭 r · launch 틱부터 speed 로 진행 · speed 0 = launch+delay 에 한꺼번에) · form 0/1 = 원(중심 c · 반경 r · hit 틱)
#[derive(Clone, Debug)]
struct Threat { t0: usize, seen: usize, team: u64, caster: usize, k: usize, form: u8, cx: i64, cy: i64, ux: f64, uy: f64, len: i64, r: i64, launch: usize, delay: usize, speed: i64, hit: usize, until: usize }
fn threat_of(c: &crate::hooks::Cast, st: &[P]) -> Option<Threat> {
    if !c.got_shape || !matches!(c.form, 0 | 1 | 2) || c.shape[2] == 0 { return None; } // 모양 없음(지정·근접 등) = 못 피함
    let p = st.get(c.i)?; let (cx, cy) = (p.x, p.y);
    // 겨눈 곳: 대상(그 개체의 지금 위치) · 방향(cx+d) · 위치(a,b)
    let (tx, ty) = match c.kind {
        0 => { let j = st.iter().position(|q| q.e == c.a + 1)?; (st[j].x, st[j].y) }
        1 => (cx + c.a as i64, cy + c.b as i64),
        2 => (c.a as i64, c.b as i64),
        _ => return None,
    };
    let (dx, dy) = ((tx - cx) as f64, (ty - cy) as f64); let dl = dx.hypot(dy).max(1.0);
    let (ux, uy) = (dx / dl, dy / dl);
    let launch = c.t + c.fire + 2; let delay = c.shape[0] as usize; let speed = c.shape[1] as i64; let r = c.shape[2] as i64;
    let range = (c.range as i64).max(U);
    match c.form {
        2 => { let len = if c.kind == 1 { range } else { (dl as i64).max(range) }; let fly = if speed > 0 { (len / speed) as usize } else { 0 };
               Some(Threat { t0: c.t, seen: usize::MAX, team: p.team, caster: c.i, k: c.k, form: 2, cx, cy, ux, uy, len, r, launch, delay, speed, hit: launch + delay, until: launch + delay + fly + 2 }) }
        1 => { let d = (dl as i64).min(range); let (ex, ey) = (cx + (ux * d as f64) as i64, cy + (uy * d as f64) as i64); let fly = if speed > 0 { (d / speed) as usize } else { 0 };
               let hit = launch + delay + fly; Some(Threat { t0: c.t, seen: usize::MAX, team: p.team, caster: c.i, k: c.k, form: 1, cx: ex, cy: ey, ux, uy, len: 0, r, launch, delay, speed, hit, until: hit + 2 }) }
        _ => { let hit = launch + delay; Some(Threat { t0: c.t, seen: usize::MAX, team: p.team, caster: c.i, k: c.k, form: 0, cx, cy, ux, uy, len: 0, r, launch, delay, speed, hit, until: hit + 2 }) }
    }
}
/// (x, y) 가 이 구역에 맞는 틱(안 맞으면 None)
fn threat_hit(th: &Threat, x: i64, y: i64, margin: i64) -> Option<usize> {
    let (vx, vy) = ((x - th.cx) as f64, (y - th.cy) as f64);
    if th.form == 2 {
        let along = vx * th.ux + vy * th.uy; let perp = (vx * th.uy - vy * th.ux).abs();
        if along < -(th.r as f64) || along > (th.len + th.r) as f64 || perp > (th.r + margin) as f64 { return None; }
        Some(th.hit + if th.speed > 0 { (along.max(0.0) as i64 / th.speed) as usize } else { 0 })
    } else if vx.hypot(vy) <= (th.r + margin) as f64 { Some(th.hit) } else { None }
}
unsafe fn dodge(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String) {
    let (n, tps) = (st.len(), eng.tps); let cf = crate::spcfg::c();
    if !st[i].alive || !eng.ready(i, Sp::Flash, t) { return; }
    let hp = st[i].hp * 100 / st[i].mx.max(1);
    if hp < cf.dodge_min_hp { return; }
    let m = un(cf.dodge_margin);
    let react = tk(cf.dodge_react_s, tps).max(1);
    // 지금 자리에서 곧(react 안) 맞는 구역 — HP 조건: hp_below 미만이거나 궁(ult_always)
    let cand: Vec<(usize, Threat)> = eng.threats.iter().filter(|th| th.team != st[i].team).filter_map(|th| threat_hit(th, st[i].x, st[i].y, m).filter(|&h| h > t && h - t <= react).map(|h| (h, th))).filter(|(_, th)| hp < cf.dodge_hp_below || (cf.dodge_ult_always && th.k == 3)).map(|(h, th)| (h, th.clone())).collect();
    // 12-09 반응 시간(사용자): 알아챈 틱부터 notice_react_s 가 지나야 피한다 — 숨어서 쏜 것·너무 가까운 것은 못 피함
    let nts: Vec<usize> = cand.iter().map(|(_, th)| nt_of(eng, i, th)).collect(); // 12-09 위협마다 내 반응 시간(회피·집중력·흔들림)
    for (ci, (h, th)) in cand.iter().enumerate().filter(|(ci, (h, th))| th.seen == usize::MAX || th.seen + nts[*ci] >= *h) { let nt = nts[ci]; // 맞기 전에 반응 못 함 = 못 피함(한 번만 셈)
        if eng.notice_late.insert((th.launch, th.caster, i)) { let close = th.seen < th.launch; eng.notice[if close { 5 } else { 4 }] += 1;
            let _ = writeln!(out, "{{\"t\":\"dmiss\",\"tick\":{t},\"i\":{i},\"caster\":{},\"k\":{},\"t0\":{},\"seen\":{},\"hit\":{h},\"nt\":{nt},\"why\":\"{}\",\"cpos\":[{},{}],\"vpos\":[{},{}],\"form\":{},\"speed\":{}}}", th.caster, th.k, th.t0, if th.seen == usize::MAX { -1 } else { th.seen as i64 }, if close { "close" } else { "hidden" }, st[th.caster].x, st[th.caster].y, st[i].x, st[i].y, th.form, th.speed); } // 12-09 장면 찾기용
    }
    let Some((th, nt)) = cand.into_iter().zip(nts.iter().copied()).filter(|((_, th), nt)| th.seen != usize::MAX && t >= th.seen + *nt).min_by_key(|x| (x.0).0).map(|((_, th), nt)| (th, nt)) else { return };
    // 착지 후보: 16방향 × (점멸 거리 · 그 2/3) — 버림: 벽 · 적 포탑 사거리 · 곧 맞는 다른 구역 · 닿는 적이 지금보다 많고 max_after 초과
    let scan = sq(un(cf.dodge_scan));
    let foes: Vec<usize> = (0..n).filter(|&j| st[j].team != st[i].team && st[j].alive && d2(&st[i], &st[j]) <= scan).collect();
    let thr: Vec<i64> = (0..n).map(|j| if st[j].team != st[i].team && st[j].alive { reach(&st[j], &st[i], tps) } else { 0 }).collect();
    let before = foes.iter().filter(|&&f| dist(&st[i], &st[f]) <= thr[f]).count();
    // 12-02 2차(사용자 — 피한 뒤 다시 걸어 돌아감 20%): 가던 쪽으로 피한다 = 최근 heading_window_s 동안의 이동 방향과 착지 방향이 같을수록 점수(멈춰 있었으면 0)
    let hw = tk(cf.dodge_heading_s, tps).clamp(1, 63); let hp0 = eng.phist[i][(t + 64 - hw) % 64];
    let (hx, hy) = if hp0 == (0, 0) { (0.0, 0.0) } else { ((st[i].x - hp0.0) as f64, (st[i].y - hp0.1) as f64) };
    let hl = hx.hypot(hy); let (hx, hy) = if hl < U as f64 * 0.3 { (0.0, 0.0) } else { (hx / hl, hy / hl) };
    // 서 있었으면(공격 중 등) 가던 쪽이 없다 → 가장 가까운 적과의 거리를 지금과 비슷하게 유지하는 자리(keep_distance × 칸 차이만큼 감점)
    let near = foes.iter().copied().min_by_key(|&f| d2(&st[i], &st[f])); let moving = hx != 0.0 || hy != 0.0;
    let mut best: Option<(f64, i64, i64)> = None;
    for a in 0..16 { for frac in [1.0f64, 0.66] {
        let an = a as f64 * std::f64::consts::PI / 8.0; let r = fl() as f64 * frac;
        let (nx, ny) = ((st[i].x as f64 + an.cos() * r) as i64, (st[i].y as f64 + an.sin() * r) as i64);
        if nx < U || ny < U || nx > 960000 - U || ny > 960000 - U || !walkable(&eng.gmap, nx, ny) { continue; }
        let land = P { x: nx, y: ny, ..st[i] };
        if eng.tw.iter().any(|w| w.team != st[i].team && dist(&land, w) <= slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin)) { continue; }
        if eng.threats.iter().any(|o| o.team != st[i].team && threat_hit(o, nx, ny, m).map_or(false, |h| h > t && h <= t + tps)) { continue; }
        let after = foes.iter().filter(|&&f| dist(&land, &st[f]) <= thr[f]).count();
        if after > before && after as i64 > cf.dodge_max_after { continue; }
        let allies = (0..n).filter(|&q| q != i && st[q].team == st[i].team && st[q].alive && d2(&st[q], &land) <= sq(6 * U)).count();
        let sc = -10.0 * after as f64 + 3.0 * allies as f64 - 0.3 * r / U as f64 + cf.dodge_w_heading * (an.cos() * hx + an.sin() * hy)
            - if moving { 0.0 } else { near.map_or(0.0, |f| cf.dodge_w_keep * (dist(&land, &st[f]) - dist(&st[i], &st[f])).abs() as f64 / U as f64) };
        if best.map_or(true, |b| sc > b.0) { best = Some((sc, nx, ny)); }
    } }
    let Some((sc, nx, ny)) = best else { eng.dodge_nospot += 1; return };
    let ok = sm.sp_pos(st[i].e, nx as u64, ny as u64);
    let at = sm.pos(st[i].e).unwrap_or((0, 0));
    eng.spend(i, Sp::Flash, t); eng.fcheck.push((i, t, st[i].x, st[i].y)); eng.dodge_n += 1;
    let _ = writeln!(out, "{{\"t\":\"spell\",\"tick\":{t},\"i\":{i},\"s\":\"Flash\",\"tgt\":{},\"why\":\"dodge\",\"ok\":{ok},\"hd\":{hl:.0},\"th\":{{\"k\":{},\"form\":{},\"hit\":{},\"r\":{},\"t0\":{},\"seen\":{},\"c\":{},\"nt\":{nt}}},\"score\":{sc:.1},\"from\":[{},{}],\"to\":[{nx},{ny}],\"at\":[{},{}]}}", th.caster, th.k, th.form, th.hit, th.r, th.t0, th.seen, th.caster, st[i].x, st[i].y, at.0, at.1);
}

/// 점멸(도망): 지금 어떤 적의 사거리 안이고, 착지점이 모든 적의 「곧 쓸 칸 사거리」 밖일 때만(상대 점멸은 안 셈 · 12-01). 착지 후보 = 아군 쪽(RiftSpell 방식) · 적 반대쪽. 못 벗어나면 안 씀(false)
unsafe fn flash(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, _off: bool, out: &mut String) -> bool {
    let (n, tps) = (st.len(), eng.tps); let cf = crate::spcfg::c(); let scan = sq(un(cf.esc_scan_range));
    let foes: Vec<usize> = (0..n).filter(|&j| st[j].team != st[i].team && st[j].alive && d2(&st[i], &st[j]) <= scan).collect();
    let Some(&j) = foes.iter().min_by_key(|&&j| d2(&st[i], &st[j])) else { return false };
    // 12-01: 상대 점멸 4.5칸은 더하지 않는다(사용자 — 상대가 따라올지 모르니 롤처럼 일단 빠진다). 상대가 지금 곧 쓸 칸 사거리 밖이면 된다
    let thr: Vec<i64> = (0..n).map(|j| {
        let base = reach(&st[j], &st[i], tps);
        let dash = eng.dash_ready(st, j, tps).iter().filter_map(|&k| slot_reach(&st[j], k, &st[i])).max().unwrap_or(0);
        if dash > 0 { base.max(dash + slot_reach(&st[j], 0, &st[i]).unwrap_or(0)) } else { base }
    }).collect();
    let threat = |j: usize| thr[j];
    if !foes.iter().any(|&f| dist(&st[i], &st[f]) <= reach(&st[f], &st[i], tps)) { return false; } // 아직 아무도 못 닿음 — 아낀다
    // 12-02(1호기 05:25 zekken — 도망 점멸 뒤 0.5초에 70% 되돌아감): AI 가 지금 그 적 쪽으로 걸어가는 중(싸우려는 중)이면 도망 점멸 안 함 = 진입 점멸 approaching 의 거울
    if cf.esc_skip_approaching && eng.approaching(st, i, j, t) { eng.esc_fight_skip += 1; return false; }
    let before = foes.iter().filter(|&&f| dist(&st[i], &st[f]) <= thr[f]).count();
    let ally = (0..n).filter(|&a| a != i && st[a].team == st[i].team && st[a].alive && d2(&st[i], &st[a]) <= scan && d2(&st[a], &st[j]) > d2(&st[i], &st[j])).min_by_key(|&a| d2(&st[i], &st[a]));
    let mut cands = vec![];
    if let Some(a) = ally { cands.push(((st[a].x - st[i].x) as f64, (st[a].y - st[i].y) as f64, "ally")); }
    cands.push(((st[i].x - st[j].x) as f64, (st[i].y - st[j].y) as f64, "away"));
    for (dx, dy, how) in cands {
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        let mut pick = None; let mut walled = false;
        let mut r = fl();
        while r >= U {
            let nx = (st[i].x as f64 + dx / l * r as f64).clamp(U as f64, 960000.0 - U as f64) as i64;
            let ny = (st[i].y as f64 + dy / l * r as f64).clamp(U as f64, 960000.0 - U as f64) as i64;
            if !walkable(&eng.gmap, nx, ny) { walled = true; r -= U / 2; continue; }
            let land = P { x: nx, y: ny, ..*&st[i] };
            // 12-02(1호기 01:39 bubble — 적 포탑 아래로 도망 점멸): 적 포탑 사거리(+여유) 안이면 그 방향은 버림
            if eng.tw.iter().any(|w| w.team != st[i].team && dist(&land, w) <= slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin)) { eng.tower_skip += 1; break; }
            // 12-01 완화: 「모든 적 사거리 밖」 → 「가장 가까운 적(j)의 사거리 밖 ∧ 닿는 적 한 명 이하」
            // 12-02 완화(사용자): 또는 점멸 뒤 나에게 닿는 적 수가 지금보다 줄면
            let after = foes.iter().filter(|&&f| dist(&land, &st[f]) <= threat(f)).count();
            if (dist(&land, &st[j]) > threat(j) && after as i64 <= cf.esc_max_reach_after) || after < before { pick = Some((nx, ny)); }
            break; // 첫 빈 칸에서 판정 — 위협 밖이 아니면 다음 방향
        }
        if walled { if pick.is_some() { eng.wall_fix += 1; } else { eng.wall_fail += 1; } }
        if let Some((nx, ny)) = pick {
            let ok = sm.sp_pos(st[i].e, nx as u64, ny as u64);
            let at = sm.pos(st[i].e).unwrap_or((0, 0));
            eng.spend(i, Sp::Flash, t); eng.fcheck.push((i, t, st[i].x, st[i].y));
            let _ = writeln!(out, "{{\"t\":\"spell\",\"tick\":{t},\"i\":{i},\"s\":\"Flash\",\"tgt\":{j},\"why\":\"escape_{how}\",\"ok\":{ok},\"d\":{},\"R\":{},\"from\":[{},{}],\"to\":[{nx},{ny}],\"at\":[{},{}]}}", dist(&st[i], &st[j]), threat(j), st[i].x, st[i].y, at.0, at.1);
            return true;
        }
    }
    eng.flash_skip += 1;
    false
}
/// 진입 점멸 가능: 지금 거리 d > 내 사거리 R(곧 쓸 칸) ∧ d − 4.5칸 ≤ R
/// 진입 점멸 조건: 지금 안 닿고(d > R) ∧ 모자란 거리가 2칸 이상(그보다 가까우면 걸어가도 금방이라 안 씀 · 12-01) ∧ 점멸하면 닿을 수 있음(d − 4.5칸 ≤ R)
// 12-02 완화(사용자): 점멸 뒤 2칸까지 더 걸어서 닿아도 된다(d − 4.5칸 ≤ R + 2칸)
fn walk() -> i64 { un(crate::spcfg::c().in_walk) } // 점멸 뒤 더 걸어서 닿아도 되는 거리(기본 2칸)
fn flash_in_ok(st: &[P], i: usize, j: usize, tps: usize) -> bool { let (d, r) = (dist(&st[i], &st[j]), reach(&st[i], &st[j], tps)); r > 0 && d > r && d - r >= un(crate::spcfg::c().in_min_gap) && d - fl() <= r + walk() }
impl Eng {
    /// 진입 점멸 전: 내가 지금 그 대상 쪽으로 걸어가고 있나(12-02 1호기 03:27 소총수 — 「잡으러 감」 기억(5초)만 남고 AI 는 이미 물러서는 중이라
    ///   점멸 0.5초 뒤 되돌아간 게 잡으러 점멸의 39%) → 최근 approach_window_s 동안 내 이동을 대상 방향으로 잰 거리가 approach_min 칸 이상일 때만.
    fn approaching(&self, st: &[P], i: usize, j: usize, t: usize) -> bool {
        let cf = crate::spcfg::c();
        if !cf.in_need_approach { return true; }
        let w = tk(cf.in_approach_window_s, self.tps).clamp(1, 63);
        let p = self.phist[i][(t + 64 - w) % 64];
        if p == (0, 0) { return false; }
        let (mx, my) = ((st[i].x - p.0) as f64, (st[i].y - p.1) as f64);
        let (dx, dy) = ((st[j].x - st[i].x) as f64, (st[j].y - st[i].y) as f64);
        let dl = dx.hypot(dy).max(1.0);
        (mx * dx + my * dy) / dl >= un(cf.in_approach_min) as f64
    }
    /// 곧 쓸 돌진기로 대상에게 닿나(그러면 AI 가 돌진으로 들어가니 점멸을 아낀다)
    fn dash_reaches(&self, st: &[P], i: usize, j: usize, tps: usize) -> bool { let d = dist(&st[i], &st[j]); self.dash_ready(st, i, tps).iter().any(|&k| slot_ok(&st[i], k, &st[j]) && slot_reach(&st[i], k, &st[j]).map_or(false, |r| r >= d)) }
    /// 선수 j 의 돌진·이동기 칸 중 곧(1초 안) 쓸 수 있는 것
    fn dash_ready(&self, st: &[P], j: usize, tps: usize) -> Vec<usize> {
        self.champs.get(j).and_then(|c| self.dash.get(c)).map_or(vec![], |ks| ks.iter().copied().filter(|&k| k < 4 && (k == 0 || st[j].cd[k] <= tps)).collect())
    }
}
/// 점멸(진입) 착지 고르기(12-01) — AI 위치 평가(11ad540)와 같은 재료로 매긴 점수:
///   후보 = 대상 둘레 12방향 × (곧 쓸 칸 사거리 R 의 50% · 85%) — 대상 앞뿐 아니라 옆·뒤(더 깊이)까지
///   제외 = 나에게서 2칸 미만 또는 4.5칸 초과 · 막힌 칸 · 적 포탑 사거리(+1칸) 안 · 대상 말고 적 둘 이상이 닿는 자리(적 한가운데)
///   점수 = 대상이 도망칠 쪽(가장 가까운 대상 팀 포탑)을 막는 정도 ×30 + 6칸 안 아군 수 ×10 − 그 자리에 닿는 다른 적 수 ×25 − 이동 칸 수
unsafe fn flash_to(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, j: usize, t: usize, out: &mut String, why: &str) {
    if !sm.vis(st[i].team, st[j].e) { eng.vis_skip += 1; return; } // 12-02: 안 보이는 적에게 진입 점멸 안 함
    let n = st.len(); let cf = crate::spcfg::c();
    let (d, r) = (dist(&st[i], &st[j]), reach(&st[i], &st[j], eng.tps));
    if r <= 0 { return; }
    let esc = eng.tw.iter().filter(|w| w.team == st[j].team).min_by_key(|w| d2(w, &st[j])).map(|w| (w.x, w.y));
    // 이속(12-01): 대상 이속(+0x638) > 내 이속 ∧ 0.5초 전보다 멀어졌으면 「도망치는 더 빠른 적」 → 점멸 직후 평타(칸 0)가 닿는 자리만 허용
    let back = (t + 64 - (eng.tps / 2).min(63)) % 64;
    let (pi, pj) = (eng.phist[i][back], eng.phist[j][back]);
    let d_prev = (((pi.0 - pj.0) as f64).hypot((pi.1 - pj.1) as f64)) as i64;
    let fleeing_faster = st[j].ms > st[i].ms && pi != (0, 0) && pj != (0, 0) && d > d_prev;
    let atk = slot_reach(&st[i], 0, &st[j]).unwrap_or(0);
    // 더 빠르게 도망치는 적은 평타 한 번으로는 못 잡는다 — 대상 HP 20% 이하(마무리)일 때만(12-01, 10607틱 도박사→봉술사 사례)
    if fleeing_faster && st[j].hp * 100 > st[j].mx * cf.in_flee_hp { eng.flee_skip += 1; return; } // 12-01 완화: 20% → 35%
    let mut best: Option<(f64, i64, i64)> = None; let mut walled = false;
    // 12-02 가볍게: 적마다 나에게 닿는 거리를 한 번만(착지 72곳에 같은 값) — 칸 대상 판정은 내 위치와 무관
    let ethr: Vec<i64> = (0..n).map(|e| if st[e].team != st[i].team && st[e].alive { reach(&st[e], &st[i], eng.tps) } else { 0 }).collect();
    let towr: Vec<(i64, i64, i64)> = eng.tw.iter().filter(|w| w.team != st[i].team).map(|w| (w.x, w.y, slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin))).collect();
    for k in 0..12 {
        let a = k as f64 * std::f64::consts::PI / 6.0;
        for rr in [r as f64 * 0.5, r as f64 * 0.85, atk as f64 * 0.5, atk as f64 * 0.85, (r + U.min(walk())) as f64, (r + walk()) as f64] { // 12-02: 사거리 +1칸·+2칸(걸어서 닿는 자리)도 — 단 walk_after 를 넘지 않게(0 이면 사거리 안 자리만)
            if fleeing_faster && rr > atk as f64 { continue; } // 평타가 닿는 자리만
            let (cx, cy) = ((st[j].x as f64 + a.cos() * rr) as i64, (st[j].y as f64 + a.sin() * rr) as i64);
            if cx < U || cy < U || cx > 960000 - U || cy > 960000 - U { continue; }
            let land = P { x: cx, y: cy, ..st[i] };
            let mv = dist(&st[i], &land);
            if mv < un(cf.in_min_move) || mv > fl() { continue; }
            if !walkable(&eng.gmap, cx, cy) { walled = true; continue; }
            if towr.iter().any(|&(wx, wy, wr)| (((cx - wx) as f64).hypot((cy - wy) as f64) as i64) <= wr) { continue; }
            let threats = (0..n).filter(|&e| e != j && st[e].team != st[i].team && st[e].alive && dist(&st[e], &land) <= ethr[e]).count();
            if threats as i64 >= cf.in_max_threats { continue; }
            let block = esc.map_or(0.0, |(ex, ey)| { let (ax, ay, bx, by) = ((cx - st[j].x) as f64, (cy - st[j].y) as f64, (ex - st[j].x) as f64, (ey - st[j].y) as f64); (ax * bx + ay * by) / ((ax.hypot(ay) * bx.hypot(by)).max(1.0)) });
            let allies = (0..n).filter(|&q| q != i && st[q].team == st[i].team && st[q].alive && d2(&st[q], &land) <= sq(un(cf.in_ally_radius))).count();
            let sc = cf.w_block * block + cf.w_ally * allies as f64 - cf.w_threat * threats as f64 - cf.w_move * mv as f64 / U as f64;
            if best.map_or(true, |b| sc > b.0) { best = Some((sc, cx, cy)); }
        }
    }
    let Some((sc, nx, ny)) = best else { if walled { eng.wall_fail += 1; } if fleeing_faster { eng.flee_skip += 1; } eng.flash_skip += 1; return; };
    let ok = sm.sp_pos(st[i].e, nx as u64, ny as u64);
    let at = sm.pos(st[i].e).unwrap_or((0, 0));
    eng.spend(i, Sp::Flash, t); eng.fcheck.push((i, t, st[i].x, st[i].y));
    let _ = writeln!(out, "{{\"t\":\"spell\",\"tick\":{t},\"i\":{i},\"s\":\"Flash\",\"tgt\":{j},\"why\":\"{why}\",\"ok\":{ok},\"d\":{d},\"R\":{r},\"score\":{sc:.1},\"ms\":[{},{}],\"flee\":{fleeing_faster},\"k\":{},\"lv\":{},\"cd\":{:?},\"from\":[{},{}],\"to\":[{nx},{ny}],\"at\":[{},{}]}}", st[i].ms, st[j].ms, reach_slot(&st[i], &st[j], eng.tps), st[i].lv, st[i].cd, st[i].x, st[i].y, at.0, at.1);
}

// ── 12-09 텔레포트(안드로이드 궁 원형 · REPORT tfm2_summoner_spells\06_텔레포트설계_주문점검_0.8.0b.md §1~2) ──
/// 12-10 와드 한 개(팀 0/1 · 지도 좌표 = 칸 가운데 · 사라지는 틱 · 모르면 usize::MAX)
#[derive(Clone, Copy, Debug)]
pub struct WardPt { pub team: u64, pub x: i64, pub y: i64, pub until: usize }
/// 12-10 착지 뒤 지켜보기: 착지 뒤 5초 동안 내 주변 8칸 안 적 챔피언이 잃은 HP·죽은 수 · 내가 잃은 HP(싸움이 실제로 났나)
pub struct TpWatch { i: usize, t0: usize, why: &'static str, ward: bool, foes0: i64, allies0: i64, ally: usize, foe: usize, at_land: [i64; 5], prev: Vec<(bool, i64, i64, i64)>, edmg: i64, kills: i64, mydmg: i64, near: i64 }
#[derive(Clone, Copy, Debug)]
pub struct Tp { start: usize, end: usize, fx: i64, fy: i64, ally: usize, px: i64, py: i64, mh: u64, why: &'static str, ward: bool, hp: i64, foe: usize } // hp = 지난 틱 HP(12-10 맞으면 취소) · mh = 목적지 우리 미니언 개체(0 = 없음 · 12-09 유저)
/// 보이는 적만 센다(형평성 — 시야 밖 적의 실제 위치를 쓰지 않음)
unsafe fn vis_foes(sm: &Sim, st: &[P], i: usize, x: i64, y: i64, r: i64) -> usize { (0..st.len()).filter(|&j| st[j].team != st[i].team && st[j].alive && sm.vis(st[i].team, st[j].e) && sq(st[j].x - x) + sq(st[j].y - y) <= r * r).count() }
fn allies_at(st: &[P], i: usize, x: i64, y: i64, r: i64) -> usize { (0..st.len()).filter(|&j| j != i && st[j].team == st[i].team && st[j].alive && sq(st[j].x - x) + sq(st[j].y - y) <= r * r).count() }
unsafe fn tp_begin(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, ally: usize, px: i64, py: i64, mh: u64, why: &'static str, out: &mut String, extra: String) {
    let cf = crate::spcfg::c(); let ch = tk(cf.tp_channel_s, eng.tps).max(1);
    eng.spend(i, Sp::Teleport, t);
    eng.tp[i] = Some(Tp { start: t, end: t + ch, fx: st[i].x, fy: st[i].y, ally, px, py, mh, why, ward: false, hp: st[i].hp, foe: usize::MAX });
    if i < 16 { crate::hooks::TPSEEN[i].store(0, std::sync::atomic::Ordering::Relaxed); crate::hooks::TPINJ[i].store(0, std::sync::atomic::Ordering::Relaxed); crate::hooks::TPKEEP[i].store(0, std::sync::atomic::Ordering::Relaxed); } // 12-10 이 채널 동안 다른 아군 평가에 들어간 횟수(탐침이 센다)
    let mut b = BuffV1::timed("summoner_teleport_channel", ch); b.move_speed_mult = -(cf.tp_slow_pct as i32); sm.sp_buff(st[i].e, &b);
    if cf.tp_block_skills { sm.sp_block_skill(st[i].e, TP_BLOCK_TICKS); } // 12-10 채널 시작 틱부터 스킬 금지(tp_step 이 매 틱 다시 건다)
    if cf.tp_block_attacks { sm.sp_block_attack(st[i].e, TP_BLOCK_TICKS); } // 12-10(유저 「텔레포트 중에 미니언을 평타로 계속 때린다」): 평타도 금지
    eng.tp_stat[0] += 1;
    let tgt = if ally < st.len() { ally } else { i };
    logs(out, sm, st, t, i, Sp::Teleport, tgt, why);
    let _ = writeln!(out, "{{\"t\":\"tp\",\"ph\":\"start\",\"tick\":{t},\"i\":{i},\"why\":\"{why}\",\"ally\":{},\"from\":[{},{}],\"pt\":[{px},{py}],\"minion\":{}{extra}}}", if ally < st.len() { ally as i64 } else { -1 }, st[i].x, st[i].y, if mh != 0 { mh as i64 - 1 } else { -1 });
}
/// 채널 중 스킬 금지 CC 길이(틱): 짧게 — 정화는 0.4초 넘게 남은 CC 에만 반응하고, 끝나면 몇 틱 안에 풀려야 한다
const TP_BLOCK_TICKS: u64 = 3;
unsafe fn tp_cancel(eng: &mut Eng, i: usize, t: usize, k: usize, why: &str, out: &mut String) {
    let Some(tp) = eng.tp[i].take() else { return };
    eng.tp_stat[k] += 1;
    let _ = writeln!(out, "{{\"t\":\"tp\",\"ph\":\"cancel\",\"tick\":{t},\"i\":{i},\"why\":\"{}\",\"reason\":\"{why}\",\"after\":{},\"seen\":{},\"inj\":{},\"keep\":{}}}", tp.why, t - tp.start, if i < 16 { crate::hooks::TPSEEN[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 }, if i < 16 { crate::hooks::TPINJ[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 }, if i < 16 { crate::hooks::TPKEEP[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 });
}
unsafe fn tp_step(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String) {
    let Some(tp) = eng.tp[i] else { return };
    let cf = crate::spcfg::c();
    if !st[i].alive { tp_cancel(eng, i, t, 3, "dead", out); return; }
    if tp.ally < st.len() && !tp.ward && !st[tp.ally].alive { tp_cancel(eng, i, t, 3, "ally_dead", out); return; }
    // 12-10 와드 목적지: 그 와드가 사라지면(수명 끝·한도 초과) 끊긴다(미니언 목적지와 같은 규칙)
    if tp.ward && !eng.wards.iter().any(|w| w.team == st[i].team && w.x == tp.px && w.y == tp.py) { eng.ward_stat[1] += 1; tp_cancel(eng, i, t, 3, "ward_gone", out); return; }
    // 목적지 미니언이 죽으면 끊긴다(아군 챔피언과 같은 규칙)
    let mpos = if tp.mh != 0 { match (sm.ent_bool(104, tp.mh), sm.pos(tp.mh)) { (true, Some((x, y))) => Some((x as i64, y as i64)), _ => { tp_cancel(eng, i, t, 3, "minion_dead", out); return; } } } else { None };
    // 기절·에어본·밀려남·도발·공포·매혹(주문 잠금과 같은 종류)이면 끊긴다
    if sm.sp_cc(st[i].e).iter().any(|(k, _)| matches!(k, 0 | 1 | 6 | 7 | 8 | 9)) { tp_cancel(eng, i, t, 2, "cc", out); return; }
    // 12-10(유저 「텔레포트 중에 공격 받으면 텔레포트 실패」): 채널 중 HP 가 지난 틱보다 줄면 끊긴다(챔피언·미니언·포탑·도트 모두 · 보호막이 다 막은 피해는 HP 가 안 줄어 안 끊김)
    if cf.tp_cancel_on_hit && st[i].hp < tp.hp { tp_cancel(eng, i, t, 2, "hit", out); return; }
    if let Some(p) = eng.tp[i].as_mut() { p.hp = st[i].hp; }
    if t < tp.end {
        // 12-10(외부 제보 「채널 중 파이터·봉 챔피언이 이동기를 써서 텔레포트가 끊긴다」): 자기 돌진(ForceMove)이 위 CC 검사에 걸려 취소됐다 → 채널 동안 스킬 금지
        if cf.tp_block_skills { sm.sp_block_skill(st[i].e, TP_BLOCK_TICKS); }
        if cf.tp_block_attacks { sm.sp_block_attack(st[i].e, TP_BLOCK_TICKS); }
        if st[i].x != tp.fx || st[i].y != tp.fy { sm.sp_pos(st[i].e, tp.fx as u64, tp.fy as u64); } // 12-09(유저): 매 틱 고정(~~1/4칸 넘으면~~ → 떨림)
        return;
    }
    // 착지: 대상(아군 또는 고정점)에서 우리 기지 쪽으로 land_back 칸
    let (lx, ly) = if tp.ward { (tp.px, tp.py) } else {
        let (tx, ty) = if let Some(m) = mpos { m } else if tp.ally < st.len() { (st[tp.ally].x, st[tp.ally].y) } else { (tp.px, tp.py) };
        land_pt(eng, i, tx, ty)
    };
    let scan = un(cf.tp_land_scan);
    let foes = vis_foes(sm, st, i, lx, ly, scan) as i64; let allies = allies_at(st, i, lx, ly, scan) as i64 + 1;
    let land = P { x: lx, y: ly, ..st[i] };
    let in_tower = eng.tw.iter().any(|w| w.team != st[i].team && dist(&land, w) <= slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin));
    if foes >= allies + cf.tp_land_enemy_plus || in_tower { let r = if in_tower { "land_tower" } else { "land_outnumbered" }; tp_cancel(eng, i, t, 4, r, out); return; }
    eng.tp[i] = None;
    let ok = sm.sp_pos(st[i].e, lx as u64, ly as u64);
    // 12-10(유저 「옮기자마자 궁을 썼는데 화면엔 아직 안 갔고 궁 시전 동작이 끝나니까 위치가 옮겨졌다」): 동작(평타·스킬) 중엔 화면이 옛 자리에 그린다(점멸·CC 때와 같음)
    //   → 착지 직후 land_lock_ticks 틱만 스킬·평타 금지(그 사이 몸이 착지점에 그려진다 · ~~0.3초~~ → 유저 「아무것도 못하게 하는 건 좀 그렇다 · 1~2틱만」 기본 2틱)
    let lk = cf.tp_land_lock_ticks.max(0) as u64; if lk > 0 { sm.sp_block_skill(st[i].e, lk); sm.sp_block_attack(st[i].e, lk); }
    let at = sm.pos(st[i].e).unwrap_or((0, 0));
    eng.tp_stat[1] += 1; if tp.ward { eng.ward_stat[2] += 1; } eng.fcheck.push((i, t, st[i].x, st[i].y));
    // 12-10 진단: 착지 때 [목표 아군 거리(0.1칸) · 그 아군 큰 플랜 · 노린 적 거리 · 그 적 큰 플랜 · 그 적 살아 있음] — 누가 떠났나
    let dd = |k: usize| if k < st.len() { ((sq(st[k].x - lx) + sq(st[k].y - ly)) as f64).sqrt() as i64 * 10 / U } else { -1 };
    let tg = |k: usize| if k < st.len() { eng.ptag[k] } else { -9 };
    let at_land = [dd(tp.ally), tg(tp.ally), dd(tp.foe), tg(tp.foe), if tp.foe < st.len() { st[tp.foe].alive as i64 } else { -1 }];
    eng.tpw.push(TpWatch { i, t0: t, why: tp.why, ward: tp.ward, foes0: foes, allies0: allies, ally: tp.ally, foe: tp.foe, at_land, prev: st.iter().map(|p| (p.alive, p.hp, p.x, p.y)).collect(), edmg: 0, kills: 0, mydmg: 0, near: 0 });
    let _ = writeln!(out, "{{\"t\":\"tp\",\"ph\":\"land\",\"tick\":{t},\"i\":{i},\"why\":\"{}\",\"ok\":{ok},\"ward\":{},\"from\":[{},{}],\"to\":[{lx},{ly}],\"at\":[{},{}],\"foes\":{foes},\"allies\":{allies},\"dist\":{},\"seen\":{},\"inj\":{},\"keep\":{}}}", tp.why, tp.ward, st[i].x, st[i].y, at.0, at.1, ((sq(lx - st[i].x) + sq(ly - st[i].y)) as f64).sqrt() as i64, if i < 16 { crate::hooks::TPSEEN[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 }, if i < 16 { crate::hooks::TPINJ[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 }, if i < 16 { crate::hooks::TPKEEP[i].load(std::sync::atomic::Ordering::Relaxed) } else { 0 });
}
/// 12-10 착지 뒤 지켜보기 — 매 틱: 내 주변 8칸 안 적 챔피언의 HP 감소·사망을 더한다 · 5초 뒤 {"t":"tpafter"} 한 줄
fn tp_watch(eng: &mut Eng, st: &[P], t: usize, out: &mut String) {
    let r2 = sq(8 * U); let win = 5 * eng.tps;
    let mut keep = vec![];
    for mut w in std::mem::take(&mut eng.tpw) {
        let i = w.i; let me = &st[i];
        let mut near = 0;
        for j in 0..st.len() {
            if st[j].team == me.team { continue; }
            let (pa, ph, px, py) = w.prev[j];
            let close = sq(st[j].x - me.x) + sq(st[j].y - me.y) <= r2;
            if close && st[j].alive { near += 1; }
            // 죽으면 좌표가 바뀔 수 있어 처치는 지난 틱 좌표로 본다
            if pa && !st[j].alive && sq(px - me.x) + sq(py - me.y) <= r2 { w.kills += 1; w.edmg += ph.max(0); }
            else if pa && close { w.edmg += (ph - st[j].hp).max(0); }
        }
        let (mpa, mph, _, _) = w.prev[i]; if mpa && me.alive { w.mydmg += (mph - me.hp).max(0); }
        w.near = w.near.max(near);
        w.prev = st.iter().map(|p| (p.alive, p.hp, p.x, p.y)).collect();
        if t >= w.t0 + win || !me.alive {
            let _ = writeln!(out, "{{\"t\":\"tpafter\",\"tick\":{t},\"i\":{i},\"why\":\"{}\",\"ward\":{},\"foes0\":{},\"allies0\":{},\"near_max\":{},\"edmg\":{},\"kills\":{},\"mydmg\":{},\"died\":{},\"land\":{:?},\"end_tag\":[{},{}]}}", w.why, w.ward, w.foes0, w.allies0, w.near, w.edmg, w.kills, w.mydmg, !me.alive, w.at_land, if w.ally < st.len() { eng.ptag[w.ally] } else { -9 }, if w.foe < st.len() { eng.ptag[w.foe] } else { -9 });
        } else { keep.push(w); }
    }
    eng.tpw = keep;
}
/// 12-10 채널 중 착지 예정점(tp_step 착지와 같은 규칙 · 미니언 목적지는 지금 미니언 자리 기준)
unsafe fn tp_dest(eng: &Eng, sm: &Sim, st: &[P], i: usize, tp: &Tp) -> (i64, i64) {
    if tp.ward { return (tp.px, tp.py); }
    let (tx, ty) = if tp.mh != 0 { sm.pos(tp.mh).map_or((tp.px, tp.py), |(x, y)| (x as i64, y as i64)) } else if tp.ally < st.len() { (st[tp.ally].x, st[tp.ally].y) } else { (tp.px, tp.py) };
    land_pt(eng, i, tx, ty)
}
/// 착지점: 대상(아군·미니언·고정점)에서 우리 기지 쪽으로 land_back 칸(못 걷는 곳이면 대상 자리)
fn land_pt(eng: &Eng, i: usize, tx: i64, ty: i64) -> (i64, i64) {
    let (hx, hy) = eng.home[i]; let (dx, dy) = ((hx - tx) as f64, (hy - ty) as f64); let l = dx.hypot(dy); let b = un(crate::spcfg::c().tp_land_back) as f64;
    let (lx, ly) = if l > b { (tx + (dx / l * b) as i64, ty + (dy / l * b) as i64) } else { (tx, ty) };
    if walkable(&eng.gmap, lx, ly) { (lx, ly) } else { (tx, ty) }
}
/// 12-10 와드 텔레포트(유저 「싸움 합류 때 · 아군 착지점과 와드 중 싸움에 더 가까운 쪽」): 싸움 자리(cx, cy)에서 near 안 우리 팀 와드 중
///   채널 동안 남아 있고 · 걸을 수 있는 칸이고 · 지금 착지 검사(보이는 적 ≥ 우리 + cancel_if_enemies_exceed_allies_by · 적 포탑 사거리)를 통과하며 ·
///   아군 a 의 착지점보다 싸움 자리에 더 가까운 것 중 가장 가까운 와드. 없으면 None(= 지금처럼 아군 옆)
unsafe fn ward_pick(eng: &Eng, sm: &Sim, st: &[P], i: usize, a: usize, cx: i64, cy: i64, near: i64, t: usize) -> Option<(i64, i64)> {
    let cf = crate::spcfg::c();
    if !cf.tp_ward_on || eng.wards.is_empty() { return None; }
    let ch = tk(cf.tp_channel_s, eng.tps).max(1);
    let (ax, ay) = land_pt(eng, i, st[a].x, st[a].y); let da = sq(ax - cx) + sq(ay - cy);
    let scan = un(cf.tp_land_scan);
    eng.wards.iter().filter(|w| { let d = sq(w.x - cx) + sq(w.y - cy); w.team == st[i].team && w.until > t + ch && d <= near * near && d < da && walkable(&eng.gmap, w.x, w.y) })
        .filter(|w| { let land = P { x: w.x, y: w.y, ..st[i] }; let in_tower = eng.tw.iter().any(|tw| tw.team != st[i].team && dist(&land, tw) <= slot_reach(tw, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin));
            !in_tower && (vis_foes(sm, st, i, w.x, w.y, scan) as i64) < allies_at(st, i, w.x, w.y, scan) as i64 + 1 + cf.tp_land_enemy_plus })
        .min_by_key(|w| (sq(w.x - cx) + sq(w.y - cy), w.x, w.y)).map(|w| (w.x, w.y))
}
/// 와드 목적지면 Tp 에 표시(tp_begin 바로 뒤)
fn mark_ward(eng: &mut Eng, i: usize) { if let Some(p) = eng.tp[i].as_mut() { p.ward = true; } eng.ward_stat[0] += 1; }
/// 1순위 교전 합류(06 §2-1): 걸어서는 horizon 안에 못 가는 교전 — 교전 대상 적 j 에 가장 가까운 아군에게
/// 12-09 오브젝트 싸움 한 판(오브젝트 하나 × 우리 편 팀 하나): 시작 틱 · 마지막으로 다툰 틱 · 멀리 텔레포트 준비된 우리 편 · 합류 평가 · 텔레포트
#[derive(Clone, Default)] pub struct ObjEp { pub h: u64, pub team: u64, pub t0: usize, pub last: usize, pub far_ready: bool, pub eval: bool, pub tp: bool }
const OBJ_R: i64 = 10; const OBJ_FAR: i64 = 25; const OBJ_GAP_S: f64 = 5.0;
/// 15틱마다: 에픽(kind 3)·세르펜(kind 4)이 맞는 중(HP < 최대)이고 양 팀 챔피언이 10칸 안에 있으면 「다툼」 — 판마다 [판 수, 멀리 준비, 평가 옴, 텔레포트, -, -]
unsafe fn obj_watch(eng: &mut Eng, sm: &Sim, st: &[P], t: usize, out: &mut String) {
    if t % 15 != 0 { return; }
    let n = st.len(); let (tps, gap) = (eng.tps, tk(OBJ_GAP_S, eng.tps));
    if t % 300 == 0 || eng.objs.is_empty() { eng.objs = sm.entities().into_iter().filter(|&h| matches!(sm.pget(696, h) as u32, 3 | 4)).filter_map(|h| sm.pos(h).map(|(x, y)| (h, x as i64, y as i64))).collect(); }
    let objs = eng.objs.clone();
    for (h, ox, oy) in objs {
        if !sm.ent_bool(104, h) || !sm.hp(h).map_or(false, |(hp, mx)| mx > 0 && hp < mx) { continue; }
        let r2 = sq(OBJ_R * U); let mut side = [false; 2];
        for c in 0..n { if st[c].alive && sq(st[c].x - ox) + sq(st[c].y - oy) <= r2 && st[c].team < 2 { side[st[c].team as usize] = true; } }
        if !(side[0] && side[1]) { continue; }
        for team in 0..2u64 {
            if !(0..n).any(|c| st[c].team == team && eng.slots[c].iter().any(|x| x.0 == Sp::Teleport)) { continue; }
            let k = match eng.obj_ep.iter().position(|e| e.h == h && e.team == team && t <= e.last + gap) { Some(k) => k, None => { eng.obj_ep.push(ObjEp { h, team, t0: t, last: t, ..Default::default() }); eng.obj_ep.len() - 1 } };
            eng.obj_ep[k].last = t;
            if (0..n).any(|c| st[c].team == team && st[c].alive && eng.tp[c].is_none() && eng.ready(c, Sp::Teleport, t) && sq(st[c].x - ox) + sq(st[c].y - oy) > sq(OBJ_FAR * U)) { eng.obj_ep[k].far_ready = true; }
            if crate::spcfg::c().tp_obj_on && !eng.obj_ep[k].tp && obj_join(eng, sm, st, team, h, ox, oy, t, out) { eng.obj_ep[k].tp = true; }
        }
    }
    let _ = tps;
}
/// 12-09 오브젝트 싸움 합류: 게임 합류 평가가 오지 않는 오브젝트 다툼(OB2 · 9할)에 따로. 게임 전투 시뮬 값이 없으니 승산 몫(swing)·머릿수로만.
///   조건 = 오브젝트에서 25칸(obj_join.far_cells) 넘게 멂 · 텔레포트 준비 · 내 HP·주변 적 없음(합류와 같은 키) · 오브젝트 10칸 안 우리 편(HP 키 공유) ·
///   (우리+나) − 상대 ≥ obj_join.balance · 승산 몫 ≥ obj_join.min_swing. 한 판에 한 명.
unsafe fn obj_join(eng: &mut Eng, sm: &Sim, st: &[P], team: u64, h: u64, ox: i64, oy: i64, t: usize, out: &mut String) -> bool {
    let cf = crate::spcfg::c(); let n = st.len();
    if t < tk(cf.tp_join_min_game_s, eng.tps) { return false; }
    let r = OBJ_R * U;
    let Some(a) = (0..n).filter(|&a| st[a].team == team && st[a].alive && sq(st[a].x - ox) + sq(st[a].y - oy) <= r * r && st[a].hp * 100 >= st[a].mx * cf.tp_ally_hp).min_by_key(|&a| (sq(st[a].x - ox) + sq(st[a].y - oy), a)) else { return false };
    let ours = (0..n).filter(|&c| st[c].team == team && st[c].alive && sq(st[c].x - ox) + sq(st[c].y - oy) <= r * r).count() as i64;
    let theirs = (0..n).filter(|&c| st[c].team != team && st[c].alive && sq(st[c].x - ox) + sq(st[c].y - oy) <= r * r && sm.vis(team, st[c].e)).count() as i64;
    let (mut uh, mut ul, mut eh, mut el) = (0f64, 0f64, 0f64, 0f64);
    for c in 0..n {
        if !st[c].alive || sq(st[c].x - ox) + sq(st[c].y - oy) > r * r { continue; }
        if st[c].team == team { uh += st[c].hp as f64; ul += st[c].lv.max(1) as f64; } else if sm.vis(team, st[c].e) { eh += st[c].hp as f64; el += st[c].lv.max(1) as f64; }
    }
    let share = |h: f64, l: f64| { let u = h * l; let e = eh * el; if u + e <= 0.0 { 0.5 } else { u / (u + e) } };
    let far = un(cf.tp_obj_far);
    let mut best: Option<(i64, usize)> = None;
    for i in 0..n {
        if st[i].team != team || !st[i].alive || eng.tp[i].is_some() || !eng.ready(i, Sp::Teleport, t) { continue; }
        let d = sq(st[i].x - ox) + sq(st[i].y - oy); if d <= far * far { continue; }
        if st[i].hp * 100 < st[i].mx * cf.tp_my_hp || vis_foes(sm, st, i, st[i].x, st[i].y, un(cf.tp_safe_range)) > 0 { continue; }
        if best.map_or(true, |b| d < b.0) { best = Some((d, i)); } // 멀리 있는 후보 중 오브젝트에 가장 가까운 선수
    }
    let Some((_, i)) = best else { return false };
    let (s0, s1) = (share(uh, ul), share(uh + st[i].hp as f64, ul + st[i].lv.max(1) as f64));
    let kind = sm.pget(696, h) as u32;
    let extra = format!(",\"obj\":{kind},\"ours\":{ours},\"theirs\":{theirs},\"s0\":{s0:.3},\"s1\":{s1:.3},\"atag\":{},\"mtag\":{}", eng.ptag[a], eng.ptag[i]);
    let why = if ours + 1 - theirs < cf.tp_obj_balance { Some("balance") } else if s1 - s0 < cf.tp_obj_swing { Some("swing") } else { None };
    if let Some(w) = why { eng.obj_ep_stat[1] += 1; let _ = writeln!(out, "{{\"t\":\"tpskip\",\"tick\":{t},\"i\":{i},\"why\":\"obj_{w}\"{extra}}}"); return false; }
    eng.obj_ep_stat[0] += 1;
    let wd = ward_pick(eng, sm, st, i, a, ox, oy, r, t);
    let (wx, wy) = wd.unwrap_or((0, 0));
    tp_begin(eng, sm, st, i, t, a, wx, wy, 0, "obj_join", out, format!("{extra},\"ward\":{}", wd.is_some()));
    if wd.is_some() { mark_ward(eng, i); }
    true
}
/// 합류 평가 자리(교전 대상 적 위치)가 지금 다투는 오브젝트 10칸 안이면 그 판 번호
fn obj_ep_at(eng: &Eng, team: u64, x: i64, y: i64, t: usize) -> Option<usize> {
    let gap = tk(OBJ_GAP_S, eng.tps);
    eng.obj_ep.iter().position(|e| e.team == team && t <= e.last + gap && eng.objs.iter().any(|o| o.0 == e.h && sq(o.1 - x) + sq(o.2 - y) <= sq((OBJ_R + 3) * U)))
}
/// 경기 끝 집계: [판 수, 멀리 텔레포트 준비된 우리 편 있던 판, 그중 합류 평가가 온 판, 텔레포트 한 판, -, -]
pub fn obj_ep_sum(eng: &Eng) -> [u64; 6] {
    let mut v = [0u64; 6];
    for e in &eng.obj_ep { v[0] += 1; if e.far_ready { v[1] += 1; if e.eval { v[2] += 1; } } if e.tp { v[3] += 1; } }
    v[4] = eng.obj_ep_stat[0]; v[5] = eng.obj_ep_stat[1];
    v
}
/// 12-09(유저 「능력치 따라 0.15~0.3 · 집중력도 약간 · 랜덤으로 살짝 흔들림」) 상대 시전을 알아챈 뒤 반응할 때까지 틱.
///   = 느림 − (느림 − 빠름) × 회피/100  − 집중력 몫 × (집중력 − 50)/50  + 흔들림 × [−1, 1]  → [최소, 최대]
///   능력치 = 선수 구조체 +0xF8 u64 17개(eng.ath · [1] skill_avoid · [5] concentration · 0~100 · replay_patch FIELDS 순서).
///   흔들림 = (시전 틱 · 시전자 · 나) 고정 해시 — 같은 경기는 늘 같은 값(재현) · 게임 난수는 안 건드림.
///   끔(react_by_stat.on false) 또는 능력치 못 읽음 = 예전처럼 notice_react_s 한 값. notice_react_s 음수 = 반응 지연 없음(12-02 방식) 그대로.
fn nt_of(eng: &Eng, i: usize, th: &Threat) -> usize {
    let cf = crate::spcfg::c();
    if cf.dodge_notice_s < 0.0 { return 0; }
    let Some(a) = eng.ath.get(i).filter(|a| cf.rs_on && a.iter().any(|&v| v != 0)) else { return tk(cf.dodge_notice_s, eng.tps) };
    let (av, co) = ((a[1] as f64).clamp(0.0, 100.0), (a[5] as f64).clamp(0.0, 100.0));
    let mut x = (th.launch as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((th.caster as u64) << 40) ^ (i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 31; x = x.wrapping_mul(0x94D0_49BB_1331_11EB); x ^= x >> 29;
    let u = (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
    let s = cf.rs_slow - (cf.rs_slow - cf.rs_fast) * av / 100.0 - cf.rs_focus * (co - 50.0) / 50.0 + cf.rs_jitter * u;
    tk(s.clamp(cf.rs_min, cf.rs_max), eng.tps)
}
/// 12-09 0.8.0b 큰 플랜 태그: 11 EpicHuntAndPoke · 12 SerpenHuntAndPoke (RE 안드로이드궁 §태그표)
fn is_obj(tag: i64) -> bool { let cf = crate::spcfg::c(); tag == cf.tag_epic || tag == cf.tag_serpen }
unsafe fn tp_join(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, j: usize, t: usize, arr: i64, hz: i64, sim: Option<[i64; 4]>, out: &mut String) -> bool {
    let cf = crate::spcfg::c(); let n = st.len();
    if st[i].hp * 100 < st[i].mx * cf.tp_my_hp { return false; }
    if vis_foes(sm, st, i, st[i].x, st[i].y, un(cf.tp_safe_range)) > 0 { return false; }
    let near = un(cf.tp_ally_near);
    // 12-09 1차 시험: 한 교전에 둘·셋이 한꺼번에 텔레포트(바텀 듀오가 25초에 같이 탑으로) → 그 교전 근처로 이미 채널 중인 우리 편이 있으면 안 함
    if (0..n).any(|c| c != i && st[c].team == st[i].team && eng.tp[c].map_or(false, |tp| tp.ally < n && d2(&st[tp.ally], &st[j]) <= near * near)) { return false; }
    let Some(a) = (0..n).filter(|&a| a != i && st[a].team == st[i].team && st[a].alive).min_by_key(|&a| (d2(&st[a], &st[j]), a)) else { return false };
    if d2(&st[a], &st[j]) > near * near || st[a].hp * 100 < st[a].mx * cf.tp_ally_hp { return false; }
    // 12-10(유저 OK · 07 §13 진단: 흐지부지 대부분 = 채널 동안 노린 적이 빠짐): 「이미 붙은 싸움」에만 간다 —
    //   최근 engaged_within_s 초 안에 노린 적 HP(+보호막)가 줄었거나, 가장 가까운 아군 HP 가 줄었고 둘이 engaged_cells 칸 안
    let eng_code = {
        let w = crate::spcfg::tk(cf.tp_join_engaged_s, eng.tps).clamp(1, 63);
        let lost = |k: usize| t >= w && (1..=w).map(|d| eng.ehist[k][(t - d) % 64]).max().unwrap_or(0) > eng.ehist[k][t % 64];
        let close = d2(&st[a], &st[j]) <= sq(un(cf.tp_join_engaged_cells));
        (lost(j) as i64) | (((lost(a) && close) as i64) << 1) | ((close as i64) << 2)
    };
    // engaged_both: 「서로 주고받는 중」 — 노린 적도 맞았고 가까운 아군도 맞았어야(라인 미니언·포탑 피해만으로는 안 감)
    if cf.tp_join_engaged && (if cf.tp_join_engaged_both { eng_code & 3 != 3 } else { eng_code & 3 == 0 }) {
        let _ = writeln!(out, "{{\"t\":\"tpskip\",\"tick\":{t},\"i\":{i},\"why\":\"not_engaged\",\"enemy\":{j},\"ally\":{a},\"eng\":{eng_code}}}");
        return false;
    }
    let ours = allies_at(st, i, st[j].x, st[j].y, near) as i64 + 1; let theirs = vis_foes(sm, st, i, st[j].x, st[j].y, near) as i64;
    if ours - theirs < cf.tp_balance { return false; }
    // 12-09(유저): 「나를 넣은 승산 − 나를 뺀 승산」이 클 때만 간다 — 이미 이긴 싸움·이미 끝난 싸움엔 안 감.
    // 쪽마다 힘 = (근처 HP 합) × (레벨 합)(수의 제곱에 가깝게 큼) · 승산 = 우리 힘 ÷ (우리 + 상대). 이미 읽은 값만 더한다(부담 ≈ 0)
    let (mut uh, mut ul, mut eh, mut el) = (0f64, 0f64, 0f64, 0f64);
    for c in 0..n {
        if c == i || !st[c].alive || d2(&st[c], &st[j]) > near * near { continue; }
        if st[c].team == st[i].team { uh += st[c].hp as f64; ul += st[c].lv.max(1) as f64; } else if sm.vis(st[i].team, st[c].e) { eh += st[c].hp as f64; el += st[c].lv.max(1) as f64; }
    }
    let share = |h: f64, l: f64| { let u = h * l; let e = eh * el; if u + e <= 0.0 { 0.5 } else { u / (u + e) } };
    let (s0, s1) = (share(uh, ul), share(uh + st[i].hp as f64, ul + st[i].lv.max(1) as f64));
    let swing = s1 - s0;
    // 12-09 계획 A(유저): 게임 전투 시뮬(0x12206A0)로 「아군만 vs 나 포함(채널 뒤 도착)」 — 증분 판정 0 = 확실히 이득 · 2 = 애매 · 1 = 손해(RE 2026-12-09_합류이득-시뮬결과-도착틱바꿔치기)
    let (sd, sv, sh) = sim.map_or((0, -1, 0), |v| (v[0], v[1], v[2])); let (vinc, vabs) = if sv < 0 { (-1, -1) } else { (sv & 0xff, (sv >> 8) & 0xff) };
    // 12-10(유저 「나를 넣고 계산해 보니 여유롭게 이겨서 안 간다는 건 막자 · 내가 없을 때와 있을 때를 따로」): 게임 시뮬의 「나 포함 절대 판정」이 이김(0)이면
    //   증분이 작아도(이미 이기는 싸움) 간다 — when.teleport.join.go_if_win_with_me
    let win_abs = cf.tp_join_win_abs && cf.tp_join_sim && sim.is_some() && vabs == 0;
    let why = if win_abs { None } else if swing < cf.tp_join_swing { Some("swing") } else if cf.tp_join_sim && sim.is_none() { Some("nosim") } else if cf.tp_join_sim && !(vinc == 0 || (cf.tp_join_sim_even && vinc == 2)) { Some("sim") } else { None };
    let extra = format!(",\"enemy\":{j},\"ours\":{ours},\"theirs\":{theirs},\"s0\":{s0:.3},\"s1\":{s1:.3},\"sd\":{sd},\"shx\":{sh},\"vinc\":{vinc},\"vabs\":{vabs}");
    if let Some(w) = why { eng.tp_stat[8] += 1; let _ = writeln!(out, "{{\"t\":\"tpskip\",\"tick\":{t},\"i\":{i},\"why\":\"{w}\"{extra}}}"); return false; }
    let wd = ward_pick(eng, sm, st, i, a, st[j].x, st[j].y, near, t);
    let (wx, wy) = wd.unwrap_or((0, 0));
    tp_begin(eng, sm, st, i, t, a, wx, wy, 0, "join", out, format!(",\"arr\":{arr},\"hz\":{hz},\"atag\":{},\"mtag\":{},\"ward\":{},\"win_abs\":{win_abs},\"eng\":{eng_code}{extra}", eng.ptag[a], eng.ptag[i], wd.is_some()));
    if let Some(p) = eng.tp[i].as_mut() { p.foe = j; } // 12-10 착지 뒤 진단: 합류하려던 싸움의 적
    if wd.is_some() { mark_ward(eng, i); }
    true
}
/// 살아 있는 우리 팀 미니언(개체 종류 1 · 팀 = 개체 +88 · 포탑과 같은 표현) — 필요한 순간에만 부른다(개체 표 한 바퀴)
unsafe fn our_minions(sm: &Sim, team: u64) -> Vec<(u64, i64, i64)> {
    // 12-09 2차: 1차(300경기)에서 미니언 목적지 862회 중 채널 중 미니언 사망 89 · 적 포탑 사거리로 걸어 들어가 착지 취소 43(15%) →
    // ① HP 70% 이상 ② 적 미니언과 5칸 안에서 붙어 있지 않은(싸우는 중 아닌) 미니언만 ③ 적 포탑 사거리 + 여유 + 3칸 밖(safe_minion)
    let all: Vec<(u64, u64, i64, i64, bool)> = sm.entities().into_iter().filter(|&h| sm.pget(696, h) as u32 == 1 && sm.ent_bool(104, h))
        .filter_map(|h| { let (x, y) = sm.pos(h)?; let ok = sm.hp(h).map_or(false, |(hp, mx)| mx > 0 && hp * 100 >= mx * 70); Some((h, sm.pget(88, h), x as i64, y as i64, ok)) }).collect();
    let r = 5 * U;
    all.iter().filter(|m| m.1 == team && m.4 && !all.iter().any(|e| e.1 != team && sq(e.2 - m.2) + sq(e.3 - m.3) <= r * r)).map(|m| (m.0, m.2, m.3)).collect()
}
/// 목적지로 쓸 만한 미니언: 적 포탑 사거리(+여유 +3칸 — 미니언이 채널 3초 동안 앞으로 걷는 몫) 밖 · 그 근처 보이는 적 ≤ max_foes
unsafe fn safe_minion(eng: &Eng, sm: &Sim, st: &[P], i: usize, x: i64, y: i64, max_foes: i64) -> bool {
    let cf = crate::spcfg::c(); let land = P { x, y, ..st[i] };
    !eng.tw.iter().any(|w| w.team != st[i].team && dist(&land, w) <= slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin) + 3 * U) && vis_foes(sm, st, i, x, y, un(cf.tp_land_scan)) as i64 <= max_foes
}
/// 12-09 끝내기 후보: 텔레포트 준비 · 살아 있음 · HP·주변 안전 · 적 넥서스까지 걸어서 tp_finish_walk_s 초 넘게 · 적 넥서스 tp_finish_near 칸 안에
/// 우리 미니언·아군 챔피언이 있으면 그중 적 포탑 사거리 밖에서 넥서스에 가장 가까운 것이 목적지
unsafe fn fin_candidates(eng: &mut Eng, sm: &Sim, st: &[P], t: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let cf = crate::spcfg::c(); let n = st.len();
    if eng.dbg { crate::hooks::FINRAW.store(1, Relaxed); }
    if t % 15 == 0 {
        let ents = sm.entities();
        if eng.nx.is_empty() { eng.nx = ents.iter().filter(|&&h| sm.pget(696, h) as u32 == 6).filter_map(|&h| sm.pos(h).map(|(x, y)| (sm.pget(88, h), x as i64, y as i64))).collect(); }
        // 12-09 2차: 1차 300경기 끝내기 5회 중 2회가 채널 중 미니언 사망 → HP 70% 이상 미니언만
        let mins: Vec<(u64, u64, i64, i64)> = ents.iter().filter(|&&h| sm.pget(696, h) as u32 == 1 && sm.ent_bool(104, h) && sm.hp(h).map_or(false, |(hp, mx)| mx > 0 && hp * 100 >= mx * 70)).filter_map(|&h| sm.pos(h).map(|(x, y)| (h, sm.pget(88, h), x as i64, y as i64))).collect();
        let near = un(cf.tp_finish_near);
        for i in 0..n {
            eng.fin_dest[i] = None;
            if !st[i].alive || eng.tp[i].is_some() || !eng.ready(i, Sp::Teleport, t) || st[i].hp * 100 < st[i].mx * cf.tp_my_hp { continue; }
            let Some(&(_, ex, ey)) = eng.nx.iter().find(|w| w.0 != st[i].team) else { continue };
            if ((sq(ex - st[i].x) + sq(ey - st[i].y)) as f64).sqrt() as i64 / st[i].ms.max(1) <= tk(cf.tp_finish_walk_s, eng.tps) as i64 { continue; }
            if vis_foes(sm, st, i, st[i].x, st[i].y, un(cf.tp_safe_range)) > 0 { continue; }
            let ok = |x: i64, y: i64| { let land = P { x, y, ..st[i] }; sq(x - ex) + sq(y - ey) <= near * near && !eng.tw.iter().any(|w| w.team != st[i].team && dist(&land, w) <= slot_reach(w, 0, &st[i]).unwrap_or(0) + un(cf.in_tower_margin)) };
            let mut best: Option<(i64, (u64, usize, i64, i64))> = None;
            for m in mins.iter().filter(|m| m.1 == st[i].team) { if ok(m.2, m.3) { let d = sq(m.2 - ex) + sq(m.3 - ey); if best.map_or(true, |b| d < b.0) { best = Some((d, (m.0, usize::MAX, m.2, m.3))); } } }
            for a in (0..n).filter(|&a| a != i && st[a].alive && st[a].team == st[i].team) { if ok(st[a].x, st[a].y) { let d = sq(st[a].x - ex) + sq(st[a].y - ey); if best.map_or(true, |b| d < b.0) { best = Some((d, (0, a, st[a].x, st[a].y))); } } }
            eng.fin_dest[i] = best.map(|b| b.1);
        }
    }
    for i in 0..n.min(16) {
        let c = eng.fin_dest[i].filter(|_| st[i].alive && eng.tp[i].is_none() && eng.ready(i, Sp::Teleport, t));
        crate::hooks::FIN[i].store(if c.is_some() { tk(cf.tp_channel_s, eng.tps).max(1) } else { 0 }, Relaxed);
        if let Some((_, _, x, y)) = c { crate::hooks::FINX[i].store(x as usize, Relaxed); crate::hooks::FINY[i].store(y as usize, Relaxed); }
    }
}
/// 끝내기 텔레포트 판단: 나 포함이면 넥서스 파괴 틱 + 여유 < 우리 전멸 틱(게임 집중 유지 판정 a < b 에 여유) 이고, 나 없이는 못 깨거나 깨는 게 여유보다 늦을 때
unsafe fn tp_finish(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, v: [i64; 4], out: &mut String) {
    let cf = crate::spcfg::c(); eng.fin_stat[0] += 1;
    let Some((mh, ally, px, py)) = eng.fin_dest[i] else { return };
    if !eng.ready(i, Sp::Teleport, t) || !st[i].alive { return; }
    let m = tk(cf.tp_finish_margin_s, eng.tps) as i64;
    let with = v[0] >= 0 && v[0] + m < v[1];
    let without = v[2] >= 0 && v[2] + m < v[3];
    let extra = format!(",\"with\":[{},{}],\"without\":[{},{}]", v[0], v[1], v[2], v[3]);
    if !with || (without && !cf.tp_finish_even_if_won) {
        if with { eng.fin_stat[1] += 1; }
        if eng.dbg { let _ = writeln!(out, "{{\"t\":\"finskip\",\"tick\":{t},\"i\":{i}{extra}}}"); }
        return;
    }
    if cf.tp_finish_dry { eng.fin_stat[2] += 1; let _ = writeln!(out, "{{\"t\":\"findry\",\"tick\":{t},\"i\":{i}{extra}}}"); return; }
    eng.fin_stat[3] += 1;
    tp_begin(eng, sm, st, i, t, ally, px, py, mh, "finish", out, extra);
}
/// 우리 기지 쪽 포탑(기지에 가장 가까운 살아 있는 우리 포탑 = 넥서스 또는 넥서스 포탑)
fn base_tower(eng: &Eng, st: &[P], i: usize) -> Option<P> { let (hx, hy) = eng.home[i]; eng.tw.iter().filter(|w| w.team == st[i].team).min_by_key(|w| sq(w.x - hx) + sq(w.y - hy)).copied() }
/// 2순위 기지 방어(06 §2-2) + 기지 방어 유체화(06 §3 #4 · 귀환 vs 걷기 비교 = RE §3-2 의 게임 식과 같은 척도)
unsafe fn defense(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, t: usize, out: &mut String) {
    let cf = crate::spcfg::c(); let tps = eng.tps;
    let Some(w) = base_tower(eng, st, i) else { let _ = writeln!(out, "{{\"t\":\"defchk\",\"tick\":{t},\"i\":{i},\"no_tower\":true}}"); return };
    let v = st[i].ms.max(1); let d_me = dist(&st[i], &w); let walk = d_me / v;
    let _ = writeln!(out, "{{\"t\":\"defchk\",\"tick\":{t},\"i\":{i},\"walk\":{walk},\"d\":{d_me},\"v\":{v},\"tw\":[{},{}],\"home\":[{},{}],\"tp_ready\":{},\"gh_ready\":{},\"foes\":{}}}", w.x, w.y, eng.home[i].0, eng.home[i].1, eng.ready(i, Sp::Teleport, t), eng.ready(i, Sp::Ghost, t), vis_foes(sm, st, i, st[i].x, st[i].y, un(cf.tp_safe_range)));
    if cf.tp_defense_on && eng.ready(i, Sp::Teleport, t) && walk > tk(cf.tp_defense_walk_s, tps) as i64 && vis_foes(sm, st, i, st[i].x, st[i].y, un(cf.tp_safe_range)) == 0 {
        tp_begin(eng, sm, st, i, t, usize::MAX, w.x, w.y, 0, "defense", out, format!(",\"walk\":{walk}")); return;
    }
    if !cf.ghost_def_on || !eng.ready(i, Sp::Ghost, t) { return; }
    let (hx, hy) = eng.home[i]; let d_f = (((w.x - hx) as f64).hypot((w.y - hy) as f64)) as i64;
    let g = cf.ghost_ms_pct.max(0); let vg = (v * (100 + g) / 100).max(1); let r = eng.recall_ticks;
    let would_recall = r > 0 && d_me > d_f && r + d_f / v < d_me / v;
    let ghost_better = d_me / vg < r + d_f / vg;
    if (would_recall && ghost_better) || (!would_recall && walk >= tk(cf.ghost_def_min_walk_s, tps) as i64) {
        eng.gh_stat[2] += 1; ghost(eng, sm, st, i, i, t, out, if would_recall { "defense_instead_of_recall" } else { "defense_walk" });
    }
}
/// 3순위 라인 복귀(06 §2-3 · 유저: 시험 삼아 켬): 큰 플랜이 PassiveLine 으로 돌아온 순간 기지 근처면, 마지막으로 있던 라인 쪽 우리 포탑으로
unsafe fn lane_return(eng: &mut Eng, sm: &Sim, st: &[P], i: usize, old: i64, t: usize, out: &mut String) {
    let cf = crate::spcfg::c(); let tps = eng.tps;
    { let (hx, hy) = eng.home[i]; let _ = writeln!(out, "{{\"t\":\"lanechk\",\"tick\":{t},\"i\":{i},\"old\":{old},\"home_d\":{},\"field\":[{},{}],\"tp_ready\":{}}}", (((st[i].x - hx) as f64).hypot((st[i].y - hy) as f64)) as i64, eng.field[i].0, eng.field[i].1, eng.ready(i, Sp::Teleport, t)); }
    if !eng.ready(i, Sp::Teleport, t) { return; }
    let (hx, hy) = eng.home[i];
    if sq(st[i].x - hx) + sq(st[i].y - hy) > sq(un(cf.tp_home_range)) || eng.field[i] == (0, 0) { return; }
    // 12-09 1차 시험 정정: 「마지막으로 있던 곳에 가장 가까운 포탑」은 교전하러 간 곳을 따라가 탑 라이너가 미드·바텀으로 갔다 →
    // 내 포지션 라인(탑 0 · 미드 2 · 바텀 3·4 · 정글 1 은 라인 복귀 없음)의 살아 있는 우리 포탑 중 기지에서 가장 먼 것(1차 포탑)
    // 라인 판정 = x+y(블루 기지 ≈ 왼쪽 아래 · 레드 ≈ 오른쪽 위 · 탑 = 왼쪽 위 모서리 쪽 x+y 작음 · 바텀 = x+y 큼 — 계산기 좌표 실측)
    let want = match eng.lanes[i] { 0 => 0, 2 => 1, 3 | 4 => 2, _ => return };
    let lane_of = |x: i64, y: i64| -> u8 { let s = x + y; if s < 700_000 { 0 } else if s > 1_220_000 { 2 } else { 1 } };
    let Some(w) = eng.tw.iter().filter(|w| w.team == st[i].team && sq(w.x - hx) + sq(w.y - hy) > sq(25 * U) && lane_of(w.x, w.y) == want).max_by_key(|w| sq(w.x - hx) + sq(w.y - hy)).copied() else { return };
    // 12-09(유저): 목적지에 우리 미니언도 — 1차 포탑보다 앞선(기지에서 더 먼) 같은 라인 미니언 중 안전한 가장 앞선 것
    let wd = sq(w.x - hx) + sq(w.y - hy);
    let m = if cf.tp_minion_on { our_minions(sm, st[i].team).into_iter().filter(|&(_, x, y)| lane_of(x, y) == want && sq(x - hx) + sq(y - hy) > wd && safe_minion(eng, sm, st, i, x, y, cf.tp_lane_tower_enemies)).max_by_key(|&(_, x, y)| sq(x - hx) + sq(y - hy)) } else { None };
    let (mh, px, py) = m.unwrap_or((0, w.x, w.y));
    let walk = ((sq(px - st[i].x) + sq(py - st[i].y)) as f64).sqrt() as i64 / st[i].ms.max(1);
    if walk <= tk(cf.tp_lane_walk_s, tps) as i64 { return; }
    if mh == 0 && vis_foes(sm, st, i, w.x, w.y, un(cf.tp_land_scan)) as i64 > cf.tp_lane_tower_enemies { return; }
    tp_begin(eng, sm, st, i, t, usize::MAX, px, py, mh, "lane_return", out, format!(",\"old_tag\":{old},\"walk\":{walk}"));
}
