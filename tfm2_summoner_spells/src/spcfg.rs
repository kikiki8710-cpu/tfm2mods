// ⚠자동 생성(tools/port_engine.py) — 원본 = tfm2_battle_lab/lab/src/spcfg.rs. 여기서 고치지 말고 원본을 고친 뒤 다시 돌릴 것.
//! 소환사 주문 엔진 설정 (2026-12-02) — 효과 수치 + 발동 조건(임계값)
//! 파일 = LAB_SPELLS_CFG=<경로> (JSON + `//`·`/* */` 주석 허용). 없으면 기본값 = 2026-12-02 하드코딩 값과 같다(결과 비트 동일).
//! 키는 "구역.이름" 으로 읽는다(예: {"heal": {"pct": 15}} → heal.pct). 모르는 키는 경고만 하고 무시한다.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Val { Num(f64), Str(String), Bool(bool) }

// ── 아주 작은 JSON(+주석) 읽기: 객체·문자열·숫자·true/false/null·배열(건너뜀) ──
struct Rd<'a> { s: &'a [u8], i: usize }
impl<'a> Rd<'a> {
    fn ws(&mut self) {
        loop {
            while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() { self.i += 1; }
            if self.s[self.i..].starts_with(b"//") { while self.i < self.s.len() && self.s[self.i] != b'\n' { self.i += 1; } continue; }
            if self.s[self.i..].starts_with(b"/*") { self.i += 2; while self.i + 1 < self.s.len() && !self.s[self.i..].starts_with(b"*/") { self.i += 1; } self.i += 2; continue; }
            break;
        }
    }
    fn err<T>(&self, m: &str) -> Result<T, String> { let line = self.s[..self.i.min(self.s.len())].iter().filter(|&&c| c == b'\n').count() + 1; Err(format!("{m} ({line}번째 줄)")) }
    fn str(&mut self) -> Result<String, String> {
        if self.s.get(self.i) != Some(&b'"') { return self.err("따옴표(\")가 와야 함"); }
        self.i += 1; let mut o: Vec<u8> = vec![];
        while self.i < self.s.len() {
            let c = self.s[self.i]; self.i += 1;
            match c {
                b'"' => return String::from_utf8(o).map_err(|_| "UTF-8 아님".into()),
                b'\\' => { let e = self.s.get(self.i).copied().unwrap_or(b'"'); self.i += 1; match e { b'n' => o.push(b'\n'), b't' => o.push(b'\t'), b'u' => { let h = std::str::from_utf8(&self.s[self.i..(self.i + 4).min(self.s.len())]).unwrap_or("0"); self.i += 4; if let Some(ch) = u32::from_str_radix(h, 16).ok().and_then(char::from_u32) { let mut b = [0u8; 4]; o.extend_from_slice(ch.encode_utf8(&mut b).as_bytes()); } } x => o.push(x) } }
                x => o.push(x),
            }
        }
        self.err("문자열이 안 닫힘")
    }
    fn val(&mut self, key: &str, out: &mut BTreeMap<String, Val>) -> Result<(), String> {
        self.ws();
        match self.s.get(self.i).copied() {
            Some(b'{') => {
                self.i += 1;
                loop {
                    self.ws();
                    if self.s.get(self.i) == Some(&b'}') { self.i += 1; return Ok(()); }
                    let k = self.str()?; self.ws();
                    if self.s.get(self.i) != Some(&b':') { return self.err("콜론(:)이 와야 함"); }
                    self.i += 1;
                    let full = if key.is_empty() { k } else { format!("{key}.{k}") };
                    self.val(&full, out)?; self.ws();
                    match self.s.get(self.i) { Some(b',') => { self.i += 1; } Some(b'}') => {} _ => return self.err("쉼표(,) 또는 }") }
                }
            }
            Some(b'[') => { // 배열은 지원 안 함 — 통째로 건너뛴다
                let mut depth = 0;
                while self.i < self.s.len() { match self.s[self.i] { b'[' => depth += 1, b']' => { depth -= 1; if depth == 0 { self.i += 1; break; } } b'"' => { self.str()?; continue; } _ => {} } self.i += 1; }
                Ok(())
            }
            Some(b'"') => { let s = self.str()?; out.insert(key.into(), Val::Str(s)); Ok(()) }
            Some(b't') if self.s[self.i..].starts_with(b"true") => { self.i += 4; out.insert(key.into(), Val::Bool(true)); Ok(()) }
            Some(b'f') if self.s[self.i..].starts_with(b"false") => { self.i += 5; out.insert(key.into(), Val::Bool(false)); Ok(()) }
            Some(b'n') if self.s[self.i..].starts_with(b"null") => { self.i += 4; Ok(()) }
            _ => {
                let st = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
                let t = std::str::from_utf8(&self.s[st..self.i]).unwrap_or("");
                match t.parse::<f64>() { Ok(v) => { out.insert(key.into(), Val::Num(v)); Ok(()) } Err(_) => self.err(&format!("'{key}' 값을 못 읽음")) }
            }
        }
    }
}
pub fn parse(text: &str) -> Result<BTreeMap<String, Val>, String> {
    let t = text.trim_start_matches('\u{feff}');
    let mut r = Rd { s: t.as_bytes(), i: 0 }; let mut m = BTreeMap::new();
    r.val("", &mut m)?; Ok(m)
}

/// 엔진이 쓰는 값. 단위: 쿨·지속 = 초 · 거리 = 칸(1칸 = 12000) · 체력 기준 = 최대 HP 의 정수 %
#[derive(Clone, Debug)]
pub struct Cfg {
    pub loadout: [String; 5], pub gcd_s: f64,
    // 12-10: 밴픽 스왑 단계에서 우리 팀 챔피언 읽기(밴픽 씬 update 훅). false = 훅 안 검(다른 밴픽 모드와 충돌 회피 · 주문은 포지션 기본값만)
    pub draft_read: bool,
    pub cd_flash: f64, pub cd_heal: f64, pub cd_barrier: f64, pub cd_ignite: f64, pub cd_exhaust: f64, pub cd_cleanse: f64, pub cd_ghost: f64, pub cd_teleport: f64,
    // 효과
    pub flash_dist: f64,
    pub heal_pct: i64, pub heal_ally_range: f64, pub heal_ms_pct: i64, pub heal_ms_s: f64,
    pub barrier_pct: i64, pub barrier_s: f64,
    pub ignite_total_pct: i64, pub ignite_pulses: i64, pub ignite_interval_s: f64, pub ignite_heal_reduce: i64, pub ignite_debuff_s: f64,
    pub exhaust_slow_pct: i64, pub exhaust_atk_pct: i64, pub exhaust_ap_pct: i64, pub exhaust_s: f64,
    pub cleanse_toughness: i64, pub cleanse_s: f64, pub cleanse_delay_s: f64,
    pub br_on: bool, pub br_react_s: f64, pub br_dmg_pct: i64, pub br_ult_always: bool, pub br_hp_below: i64, // 12-09 상대 시전 반응 방어막
    pub ghost_ms_pct: i64, pub ghost_s: f64,
    // 12-09 1차 시험: 맵 끝→끝 걷기 ≈ 14초(이속 +0x6C0 ≈ 1000~1200/틱) — 걷기 문턱 기지 방어 8→4초 · 라인 복귀 15→7초
    // 12-09 텔레포트(안드로이드 궁 원형 · REPORT tfm2_summoner_spells 06 §1~2) · 합류·기지 방어 유체화(06 §3 #3·#4)
    pub tp_block_skills: bool, pub tp_block_attacks: bool, pub tp_cancel_on_hit: bool, pub tp_land_lock_ticks: i64, pub tp_ward_on: bool, pub tp_channel_s: f64, pub tp_slow_pct: i64, pub tp_join_on: bool, pub tp_join_min_game_s: f64, pub tp_join_swing: f64, pub tp_join_sim: bool, pub tp_join_sim_even: bool, pub tp_join_win_abs: bool, pub tp_incoming: bool, pub tp_keep_fight: bool, pub tp_keep_fight_cells: f64, pub tp_join_engaged: bool, pub tp_join_engaged_s: f64, pub tp_join_engaged_cells: f64, pub tp_join_engaged_both: bool, pub tp_defense_on: bool, pub tp_lane_on: bool, pub tp_minion_on: bool, pub tp_finish_on: bool, pub tp_finish_dry: bool, pub tp_finish_even_if_won: bool, pub tp_finish_walk_s: f64, pub tp_finish_near: f64, pub tp_finish_margin_s: f64,
    pub tp_obj_on: bool, pub tp_obj_far: f64, pub tp_obj_balance: i64, pub tp_obj_swing: f64, pub tp_my_hp: i64, pub tp_safe_range: f64, pub tp_ally_near: f64, pub tp_ally_hp: i64, pub tp_balance: i64, pub tp_land_back: f64, pub tp_land_scan: f64, pub tp_land_enemy_plus: i64,
    pub tp_defense_walk_s: f64, pub tp_lane_walk_s: f64, pub tp_lane_tower_enemies: i64, pub tp_home_range: f64,
    pub tag_defense: i64, pub tag_recall: i64, pub tag_line: i64, pub tag_epic: i64, pub tag_serpen: i64,
    pub ghost_join_on: bool, pub ghost_join_min_s: f64, pub ghost_far_on: bool, pub ghost_def_on: bool, pub ghost_def_min_walk_s: f64,
    // 발동 조건
    pub cleanse_min_cc_s: f64, pub cleanse_enemy_range: f64, pub cleanse_hp_below: i64,
    pub burst_window_s: f64, pub burst_drop_pct: i64, pub burst_hp_below: i64, pub burst_enemy_range: f64, pub burst_move_hp_below: i64,
    pub lethal_on: bool, pub lethal_min_hp: i64,
    pub exhaust_enemy_near_ally: f64, pub exhaust_caster_range: f64,
    pub runaway_on: bool, pub runaway_hp_below: i64, pub runaway_enemy_range: f64,
    pub save_flash_enemy_range: f64,
    pub chase_on: bool, pub chase_ignite_range: f64, pub chase_ignite_hp: i64, pub chase_ghost_tgt_hp: i64, pub chase_ghost_my_hp: i64, pub chase_flash_tgt_hp: i64, pub chase_flash_my_hp: i64,
    pub commit_on: bool, pub commit_memory_s: f64, pub commit_ignite_range: f64, pub commit_ignite_hp: i64, pub commit_flash_tgt_hp: i64, pub commit_flash_my_hp: i64,
    pub commit_ghost_min_dist: f64, pub commit_ghost_tgt_hp: i64, pub commit_exhaust_tgt_hp: i64, pub commit_exhaust_range: f64,
    pub lowhp_ignite_on: bool, pub lowhp_ignite_hp: i64, pub lowhp_ignite_range: f64,
    pub rs_on: bool, pub rs_slow: f64, pub rs_fast: f64, pub rs_focus: f64, pub rs_jitter: f64, pub rs_min: f64, pub rs_max: f64, pub dodge_on: bool, pub dodge_hp_below: i64, pub dodge_ult_always: bool, pub dodge_min_hp: i64, pub dodge_react_s: f64, pub dodge_margin: f64, pub dodge_scan: f64, pub dodge_max_after: i64, pub dodge_w_heading: f64, pub dodge_heading_s: f64, pub dodge_w_keep: f64, pub dodge_notice_s: f64, pub dodge_reveal: f64,
    pub esc_skip_approaching: bool,
    pub esc_scan_range: f64, pub esc_max_reach_after: i64,
    pub in_need_approach: bool, pub in_approach_window_s: f64, pub in_approach_min: f64,
    pub in_min_gap: f64, pub in_walk: f64, pub in_min_move: f64, pub in_flee_hp: i64, pub in_tower_margin: f64, pub in_max_threats: i64, pub in_ally_radius: f64,
    pub w_block: f64, pub w_ally: f64, pub w_threat: f64, pub w_move: f64,
}
pub struct Loaded { pub cfg: Cfg, pub path: Option<String>, pub unknown: Vec<String>, pub error: Option<String>, pub used: BTreeMap<String, String> }

pub fn load() -> Loaded {
    let path = crate::hooks::mod_file("spells_config.jsonc").filter(|p| std::path::Path::new(p).exists()); // 게임: 모드 폴더의 설정 파일
    let (map, error) = match &path {
        None => (BTreeMap::new(), None),
        Some(p) => match std::fs::read_to_string(p) { Ok(t) => match parse(&t) { Ok(m) => (m, None), Err(e) => (BTreeMap::new(), Some(format!("{p}: {e} — 기본값 사용"))) }, Err(e) => (BTreeMap::new(), Some(format!("{p}: 못 읽음({e}) — 기본값 사용"))) },
    };
    let mut used: BTreeMap<String, String> = BTreeMap::new();
    let mut f = |k: &str, d: f64| -> f64 { let v = match map.get(k) { Some(Val::Num(x)) => *x, _ => d }; used.insert(k.into(), format!("{v}")); v };
    // 정수 %·횟수: 소수를 넣으면 반올림
    macro_rules! i { ($k:expr, $d:expr) => { f($k, $d as f64).round() as i64 } }
    let mut cfg = Cfg {
        loadout: Default::default(), gcd_s: f("common.gcd_s", 1.0), draft_read: true,
        cd_flash: f("cooldown.flash", 100.0), cd_heal: f("cooldown.heal", 80.0), cd_barrier: f("cooldown.barrier", 70.0), cd_ignite: f("cooldown.ignite", 70.0),
        cd_exhaust: f("cooldown.exhaust", 70.0), cd_cleanse: f("cooldown.cleanse", 70.0), cd_ghost: f("cooldown.ghost", 70.0), cd_teleport: f("cooldown.teleport", 60.0),
        flash_dist: f("flash.distance", 4.5),
        heal_pct: i!("heal.pct", 15), heal_ally_range: f("heal.ally_range", 8.0), heal_ms_pct: i!("heal.move_speed_pct", 30), heal_ms_s: f("heal.move_speed_s", 1.0),
        barrier_pct: i!("barrier.pct", 22), barrier_s: f("barrier.duration_s", 2.5),
        ignite_total_pct: i!("ignite.total_pct", 12), ignite_pulses: i!("ignite.pulses", 5).max(1), ignite_interval_s: f("ignite.interval_s", 1.0), ignite_heal_reduce: i!("ignite.heal_reduce_pct", 40), ignite_debuff_s: f("ignite.heal_reduce_s", 5.0),
        exhaust_slow_pct: i!("exhaust.slow_pct", 30), exhaust_atk_pct: i!("exhaust.attack_down_pct", 35), exhaust_ap_pct: i!("exhaust.magic_down_pct", 35), exhaust_s: f("exhaust.duration_s", 3.0),
        cleanse_toughness: i!("cleanse.toughness", 65), cleanse_s: f("cleanse.duration_s", 3.0), cleanse_delay_s: f("cleanse.delay_s", 0.1),
        br_on: true, br_react_s: f("when.barrier_react.react_s", 0.3), br_dmg_pct: i!("when.barrier_react.est_dmg_pct_of_hp", 40), br_ult_always: true, br_hp_below: i!("when.barrier_react.unknown_hp_below_pct", 50),
        ghost_ms_pct: i!("ghost.move_speed_pct", 35), ghost_s: f("ghost.duration_s", 6.0),
        tp_block_skills: true, tp_block_attacks: true, tp_cancel_on_hit: true, tp_land_lock_ticks: i!("teleport.land_lock_ticks", 2), tp_ward_on: true, tp_channel_s: f("teleport.channel_s", 2.0), tp_slow_pct: i!("teleport.channel_slow_pct", 60), tp_join_on: true, tp_join_min_game_s: f("when.teleport.join.min_game_s", 0.0), tp_join_swing: f("when.teleport.join.min_swing", -1.0), tp_join_sim: true, tp_join_sim_even: false, tp_join_win_abs: true, tp_incoming: false, tp_keep_fight: false, tp_keep_fight_cells: f("teleport.incoming_keeps_fight_cells", 10.0), tp_join_engaged: false, tp_join_engaged_s: f("when.teleport.join.engaged_within_s", 1.5), tp_join_engaged_cells: f("when.teleport.join.engaged_cells", 4.0), tp_join_engaged_both: false, tp_defense_on: true, tp_lane_on: true, tp_minion_on: true, tp_finish_on: true, tp_finish_dry: false, tp_finish_even_if_won: false, tp_finish_walk_s: f("when.teleport.finish.min_walk_s", 7.0), tp_finish_near: f("when.teleport.finish.near_nexus", 15.0) /* 12-09 2차: ~~50칸~~(맵 절반 — 미드 한가운데 미니언으로 간 사례) → 15칸 */, tp_finish_margin_s: f("when.teleport.finish.margin_s", 1.0),
        tp_obj_on: true, tp_obj_far: f("when.teleport.objective.far_cells", 25.0), tp_obj_balance: i!("when.teleport.objective.ally_minus_enemy_at_least", 0), tp_obj_swing: f("when.teleport.objective.min_swing", 0.1), tp_my_hp: i!("when.teleport.my_hp_pct", 50), tp_safe_range: f("when.teleport.no_enemy_within", 6.0), tp_ally_near: f("when.teleport.ally_near_target", 8.0), tp_ally_hp: i!("when.teleport.ally_hp_pct", 30),
        tp_balance: i!("when.teleport.ally_minus_enemy_at_least", -1), tp_land_back: f("teleport.land_back", 1.0), tp_land_scan: f("teleport.land_scan", 6.0), tp_land_enemy_plus: i!("teleport.cancel_if_enemies_exceed_allies_by", 2),
        tp_defense_walk_s: f("when.teleport.defense_walk_s", 4.0), tp_lane_walk_s: f("when.teleport.lane_walk_s", 7.0), tp_lane_tower_enemies: i!("when.teleport.lane_tower_max_enemies", 1), tp_home_range: f("when.teleport.home_range", 10.0),
        tag_defense: i!("ai.plan_tag.defense_nexus", 14), tag_recall: i!("ai.plan_tag.active_recall", 8), tag_line: i!("ai.plan_tag.passive_line", 3), tag_epic: i!("ai.plan_tag.epic_hunt", 11), tag_serpen: i!("ai.plan_tag.serpen_hunt", 12),
        ghost_join_on: true, ghost_join_min_s: f("when.ghost_join.min_arrive_s", 3.0), ghost_far_on: true, ghost_def_on: true, ghost_def_min_walk_s: f("when.ghost_defense.min_walk_s", 8.0),
        cleanse_min_cc_s: f("when.cleanse.min_cc_s", 0.4), cleanse_enemy_range: f("when.cleanse.enemy_range", 6.0), cleanse_hp_below: i!("when.cleanse.or_hp_below_pct", 50),
        burst_window_s: f("when.burst.window_s", 1.0), burst_drop_pct: i!("when.burst.drop_pct", 25), burst_hp_below: i!("when.burst.hp_below_pct", 45), burst_enemy_range: f("when.burst.enemy_range", 6.0), burst_move_hp_below: i!("when.burst.flash_ghost_hp_below_pct", 35),
        lethal_on: true, lethal_min_hp: i!("when.lethal.min_hp_pct", 5),
        exhaust_enemy_near_ally: f("when.exhaust.enemy_near_ally", 5.0), exhaust_caster_range: f("when.exhaust.caster_range", 8.0),
        runaway_on: true, runaway_hp_below: i!("when.runaway.flash_hp_below_pct", 65), runaway_enemy_range: f("when.runaway.enemy_range", 5.0),
        save_flash_enemy_range: f("when.save.flash_enemy_range", 5.0),
        chase_on: true, chase_ignite_range: f("when.chase.ignite_range", 6.0), chase_ignite_hp: i!("when.chase.ignite_target_hp_pct", 50), chase_ghost_tgt_hp: i!("when.chase.ghost_target_hp_below_pct", 60), chase_ghost_my_hp: i!("when.chase.ghost_my_hp_pct", 30),
        chase_flash_tgt_hp: i!("when.chase.flash_target_hp_below_pct", 50), chase_flash_my_hp: i!("when.chase.flash_my_hp_pct", 25),
        commit_on: true, commit_memory_s: f("when.commit.memory_s", 1.5), commit_ignite_range: f("when.commit.ignite_range", 6.0), commit_ignite_hp: i!("when.commit.ignite_target_hp_pct", 75),
        commit_flash_tgt_hp: i!("when.commit.flash_target_hp_pct", 65), commit_flash_my_hp: i!("when.commit.flash_my_hp_pct", 25),
        commit_ghost_min_dist: f("when.commit.ghost_min_distance", 3.0), commit_ghost_tgt_hp: i!("when.commit.ghost_target_hp_pct", 70),
        commit_exhaust_tgt_hp: i!("when.commit.exhaust_target_hp_pct", 60), commit_exhaust_range: f("when.commit.exhaust_range", 6.0),
        lowhp_ignite_on: true, lowhp_ignite_hp: i!("when.low_hp_ignite.target_hp_pct", 50), lowhp_ignite_range: f("when.low_hp_ignite.range", 6.0),
        rs_on: true, rs_slow: f("when.flash_dodge.react_by_stat.avoid_0_s", 0.30), rs_fast: f("when.flash_dodge.react_by_stat.avoid_100_s", 0.15), rs_focus: f("when.flash_dodge.react_by_stat.concentration_s", 0.06), rs_jitter: f("when.flash_dodge.react_by_stat.jitter_s", 0.06), rs_min: f("when.flash_dodge.react_by_stat.min_s", 0.15), rs_max: f("when.flash_dodge.react_by_stat.max_s", 0.33),
        dodge_on: true, dodge_hp_below: i!("when.flash_dodge.hp_below_pct", 65), dodge_ult_always: true, dodge_min_hp: i!("when.flash_dodge.min_hp_pct", 5), dodge_react_s: f("when.flash_dodge.react_s", 0.2), dodge_margin: f("when.flash_dodge.hit_margin", 0.3), dodge_scan: f("when.flash_dodge.scan_range", 15.0), dodge_max_after: i!("when.flash_dodge.max_enemies_reaching_after", 1), dodge_w_heading: f("when.flash_dodge.prefer_heading", 4.0), dodge_heading_s: f("when.flash_dodge.heading_window_s", 0.5), dodge_w_keep: f("when.flash_dodge.keep_distance", 1.5), dodge_notice_s: f("when.flash_dodge.notice_react_s", 0.25), dodge_reveal: f("when.flash_dodge.hidden_reveal", 1.5),
        esc_skip_approaching: true, esc_scan_range: f("when.flash_escape.scan_range", 15.0), esc_max_reach_after: i!("when.flash_escape.max_enemies_reaching_after", 1),
        in_need_approach: true, in_approach_window_s: f("when.flash_in.approach_window_s", 0.5), in_approach_min: f("when.flash_in.approach_min", 0.5),
        in_min_gap: f("when.flash_in.min_gap", 3.0), in_walk: f("when.flash_in.walk_after", 0.0), in_min_move: f("when.flash_in.min_move", 3.0),
        in_flee_hp: i!("when.flash_in.faster_fleeing_target_hp_pct", 35), in_tower_margin: f("when.flash_in.tower_margin", 1.0), in_max_threats: i!("when.flash_in.max_other_enemies", 2), in_ally_radius: f("when.flash_in.ally_radius", 6.0),
        w_block: f("when.flash_in.score_block", 30.0), w_ally: f("when.flash_in.score_ally", 10.0), w_threat: f("when.flash_in.score_threat", 25.0), w_move: f("when.flash_in.score_move", 1.0),
    };
    let mut b = |k: &str, d: bool| -> bool { let v = match map.get(k) { Some(Val::Bool(x)) => *x, Some(Val::Num(x)) => *x != 0.0, _ => d }; used.insert(k.into(), format!("{v}")); v };
    cfg.lethal_on = b("when.lethal.on", true); cfg.runaway_on = b("when.runaway.on", true); cfg.chase_on = b("when.chase.on", true);
    cfg.commit_on = b("when.commit.on", true); cfg.lowhp_ignite_on = b("when.low_hp_ignite.on", true); cfg.in_need_approach = b("when.flash_in.must_approach", true); cfg.esc_skip_approaching = b("when.flash_escape.skip_if_approaching", true); cfg.dodge_on = b("when.flash_dodge.on", true); cfg.dodge_ult_always = b("when.flash_dodge.ult_always", true);
    cfg.tp_block_skills = b("teleport.block_skills", true); cfg.tp_block_attacks = b("teleport.block_attacks", true); cfg.tp_cancel_on_hit = b("teleport.cancel_on_hit", true); cfg.tp_ward_on = b("when.teleport.ward_target.on", true); cfg.tp_join_on = b("when.teleport.join.on", true); cfg.rs_on = b("when.flash_dodge.react_by_stat.on", true); cfg.tp_obj_on = b("when.teleport.objective.on", true); cfg.tp_join_sim = b("when.teleport.join.game_sim", true); cfg.tp_join_sim_even = b("when.teleport.join.game_sim_allow_even", false); cfg.tp_join_win_abs = b("when.teleport.join.go_if_win_with_me", true); cfg.tp_incoming = b("teleport.count_incoming_for_allies", false); cfg.tp_keep_fight = b("teleport.incoming_keeps_fight", false); cfg.tp_join_engaged = b("when.teleport.join.only_if_engaged", false); cfg.tp_join_engaged_both = b("when.teleport.join.engaged_both", false); cfg.tp_defense_on = b("when.teleport.defense.on", true); cfg.tp_lane_on = b("when.teleport.lane_return.on", true); cfg.tp_minion_on = b("when.teleport.minion_target.on", true); cfg.tp_finish_on = b("when.teleport.finish.on", true); cfg.tp_finish_dry = b("when.teleport.finish.dry_run", false); cfg.tp_finish_even_if_won = b("when.teleport.finish.even_if_already_winning", false);
    cfg.draft_read = b("draft.read_champions", true);
    cfg.br_on = b("when.barrier_react.on", true); cfg.br_ult_always = b("when.barrier_react.unknown_ult_always", true);
    cfg.ghost_join_on = b("when.ghost_join.on", true); cfg.ghost_far_on = b("when.ghost_join.far_on", true); cfg.ghost_def_on = b("when.ghost_defense.on", true);
    let lanes = ["top", "jungle", "mid", "bottom", "support"];
    let dl = ["flash+ignite", "flash+ghost", "flash+barrier", "flash+heal", "flash+exhaust"];
    for (k, (ln, d)) in lanes.iter().zip(dl).enumerate() {
        let key = format!("loadout.{ln}");
        cfg.loadout[k] = match map.get(&key) { Some(Val::Str(s)) => s.clone(), _ => d.to_string() };
        used.insert(key, cfg.loadout[k].clone());
    }
    let unknown = map.keys().filter(|k| !used.contains_key(*k) && !k.split('.').any(|p| p.starts_with('_'))).cloned().collect();
    Loaded { cfg, path, unknown, error, used }
}

static CFG: std::sync::OnceLock<Cfg> = std::sync::OnceLock::new();
pub fn set(c: Cfg) { let _ = CFG.set(c); }
pub fn c() -> &'static Cfg { CFG.get_or_init(|| load().cfg) }
/// 초 → 틱(반올림)
pub fn tk(s: f64, tps: usize) -> usize { (s * tps as f64).round().max(0.0) as usize }
/// 칸 → 좌표 단위(반올림)
pub fn un(k: f64) -> i64 { (k * 12000.0).round() as i64 }
