//! 대포 미니언 핵심 로직 — tfm2_inhibitor v0.2.4 inhib.rs 의 대포 부분을 떼어 왔다(2026-12-05 분리).
//! 설계 = mods_report\tfm2_cannon_minion\01_구조.md
//!   ① spawn_minion 원본 뒤: 웨이브의 첫 원거리 미니언(out)을 보고 웨이브를 센다. 주기에 맞으면 out 을 복제해 예약.
//!   ② 다음 틱 MOBATICK 원본 **전**: 예약분에 대포 버프(공격·체력·방어·마저·크기)를 붙이고 처치 골드를 쓴 뒤 World 에 넣는다.
//!      (원본 전에 넣어야 같은 틱 EntityInfo 스캔이 뷰 개체를 만든다 — 억제기 RE AI·뷰 §4)
//!   ③ MOBATICK 뒤 5틱마다: 모르가드 버프를 받은 대포는 사거리 가산(cannon_morgard_range), 아니면 0.
//!   억제기 모드(tfm2_inhibitor v0.3.0+)가 같이 켜져 있으면: 그 웨이브 그 라인에 슈퍼미니언이 나왔으면 대포를 넣지 않는다(롤 규칙).
//!      슈퍼미니언은 그 모드가 「근접 미니언 스폰 다음 틱 pre」에 넣으므로, 우리는 한 틱 늦춰 「다음 틱 post」에서 확인하고 그다음 pre 에 넣는다.
//! 결정성: 판단은 World 내용과 틱만 쓴다(난수·시각·스레드 무관). 억제기 dll 로드 여부는 세션 동안 고정.
#![allow(dead_code)]
use crate::game::*;
use crate::mem::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

// ── 설정 ─────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug)]
pub struct Cfg {
    pub enabled: bool,
    pub attack_mult: i32, // % (원거리 미니언 대비)
    pub hp_mult: i32,     // %
    pub defence: i32,
    pub mr: i32,
    pub radius_mult: i32, // %
    pub every: [u32; 3],  // 몇 웨이브마다(초반·중반·후반) — 롤 = 3·2·1
    pub mid_ticks: u64,   // 중반 시작(기본 5분 · 롤은 15분 — 팀파매2 경기가 6~12분이라 줄임)
    pub late_ticks: u64,  // 후반 시작(기본 8분 · 롤은 25분)
    pub morgard_range: u64, // 모르가드 버프 동안 사거리 가산. 0 = 끔
    pub gold: i64,        // 처치 골드 절대값. -1 = 손대지 않음(복제한 원거리 미니언 값 그대로)
    pub yield_to_super: bool, // 억제기 모드의 슈퍼미니언이 나온 웨이브·라인엔 대포를 안 넣음
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg { enabled: true, attack_mult: 80, hp_mult: 200, defence: 20, mr: 20, radius_mult: 20,
              every: [3, 2, 1], mid_ticks: 5 * 3600, late_ticks: 8 * 3600, morgard_range: 50000, gold: -1, yield_to_super: true }
    }
}
/// 설정은 init 에서 한 번 정한다(매 틱 읽으므로 잠금 없이).
pub static CFG: std::sync::OnceLock<Cfg> = std::sync::OnceLock::new();
pub fn cfg() -> Cfg { CFG.get().copied().unwrap_or_default() }

/// 같은 라인·팀의 원거리 미니언이 이 틱 수 안에 또 나오면 같은 웨이브(억제기 모드 super_gap_sec 기본 10초와 같음)
pub const WAVE_GAP_TICKS: u64 = 10 * 60;
/// 억제기 모드가 같이 로드됐나(setup 에서 1회) — 참이면 슈퍼미니언 확인 때문에 대포를 한 틱 늦게 넣는다
pub static INHIB_LOADED: AtomicBool = AtomicBool::new(false);
pub fn yield_mode(c: &Cfg) -> bool { c.yield_to_super && INHIB_LOADED.load(Ordering::Relaxed) }

// ── 진단 카운터 ───────────────────────────────────────────────────────────
pub static N_WORLDS: AtomicU64 = AtomicU64::new(0);
pub static N_TICKS: AtomicU64 = AtomicU64::new(0);
pub static N_WAVES: AtomicU64 = AtomicU64::new(0);
pub static N_CANNON: AtomicU64 = AtomicU64::new(0);
pub static N_YIELD: AtomicU64 = AtomicU64::new(0);   // 슈퍼미니언에 양보해 버린 대포
pub static N_ERR: AtomicU64 = AtomicU64::new(0);
pub static N_MORGARD_ON: AtomicU64 = AtomicU64::new(0);
pub static N_MORGARD_OFF: AtomicU64 = AtomicU64::new(0);
pub static N_OLD_INHIB_CANNON: AtomicU64 = AtomicU64::new(0); // 옛 억제기 모드(v0.2.x) 대포가 보인 횟수
pub static GATE_STATE: AtomicU64 = AtomicU64::new(0);    // 0 안 함 · 1 패치됨 · 2 원본 바이트 다름(건너뜀) · 3 꺼짐(cfg) · 4 쓰기 실패
pub static GATE_VALUE: AtomicU64 = AtomicU64::new(0);
pub static TOWER_RADIUS: AtomicU64 = AtomicU64::new(u64::MAX); // 실측 — 관문값 검증용 · MAX = 아직 못 봄
pub static TOWER_CAST_TAG: AtomicU64 = AtomicU64::new(u64::MAX);
pub static GOLD_SEEN_MIN: AtomicU64 = AtomicU64::new(u64::MAX); // 복제 원본(원거리 미니언) 골드 관측
pub static GOLD_SEEN_MAX: AtomicU64 = AtomicU64::new(0);
pub static N_GOLD_SET: AtomicU64 = AtomicU64::new(0);

// ── 게임 함수 주소(설치 시 채움) ───────────────────────────────────────────
pub static FN_CLONE: AtomicUsize = AtomicUsize::new(0);
pub static FN_ADD_ENTITY: AtomicUsize = AtomicUsize::new(0);
pub static FN_ADD_BUFF: AtomicUsize = AtomicUsize::new(0);

// ── MOBATICK → spawn_minion 전달(같은 스레드 · const 초기화 · Drop 없음) ──
thread_local! {
    pub static CUR_W: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// ── World 별 상태 ──────────────────────────────────────────────────────────
#[derive(Clone, Copy, Default)]
struct Pend {
    buf: usize,     // 복제해 둔 엔티티 버퍼(우리 Box · 0 = 없음)
    wave_tick: u64, // 그 웨이브 첫 원거리 미니언 틱
    ready: bool,    // 넣어도 됨(양보 확인 끝 또는 확인 안 함)
}
#[derive(Clone, Copy, Default)]
struct WState {
    last_tick: u64,
    seen: bool,
    wave_tick: [[u64; 3]; 2], // 마지막 웨이브 첫 원거리 미니언 틱(+1 저장 — 0 = 없음)
    waves: [[u32; 3]; 2],     // 이 World 에서 센 웨이브 수
    pending: [[Pend; 3]; 2],
}
static WORLDS: Mutex<Option<HashMap<usize, WState>>> = Mutex::new(None);
fn with_state<R>(w: usize, f: impl FnOnce(&mut WState) -> R) -> R {
    let mut g = WORLDS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 4096 { m.clear(); } // 끝난 World 정리(주소만 키라 무한 누적 방지)
    f(m.entry(w).or_default())
}

/// 공통 가드. 반환 = tick
unsafe fn guard(w: usize, ctx: usize, c: &Cfg) -> Option<u64> {
    use crate::status::{guard_fail, mode_seen};
    if !c.enabled { guard_fail(0); return None; }
    if !ptr_ok(w) || !ptr_ok(ctx) { guard_fail(1); return None; }
    let Some(mode) = rd_u8(ctx + C_MODE) else { guard_fail(1); return None };
    mode_seen(mode);
    if mode != 0 && mode != 8 { guard_fail(2); return None; }
    if rd_u8(ctx + C_NO_MINION) != Some(0) { guard_fail(3); return None; }
    if rd_u8(w + W_INIT_DONE) != Some(1) { guard_fail(4); return None; }
    rd_u64(w + W_TICK)
}

/// MOBATICK 원본 **전**. 새 경기(틱이 줄었으면 주소 재사용) 판정 + 준비된 대포를 넣는다.
pub unsafe fn pre_tick(w: usize, ctx: usize) {
    let c = cfg();
    let Some(tick) = guard(w, ctx, &c) else { return };
    N_TICKS.fetch_add(1, Ordering::Relaxed);
    let pend = with_state(w, |s| {
        if !s.seen || tick < s.last_tick {
            *s = WState { seen: true, ..Default::default() };
            N_WORLDS.fetch_add(1, Ordering::Relaxed);
        }
        s.last_tick = tick;
        let mut out = [[0usize; 3]; 2];
        for t in 0..2 { for l in 0..3 {
            let p = s.pending[t][l];
            if p.buf != 0 && p.ready { out[t][l] = p.buf; s.pending[t][l] = Pend::default(); }
        } }
        out
    });
    for t in 0..2 { for l in 0..3 {
        let b = pend[t][l];
        if b == 0 { continue; }
        if ptr_ok(b) { set_gold(b, &c); }
        if spawn_buffed(w, b, &cannon_buff(&c)) { N_CANNON.fetch_add(1, Ordering::Relaxed); } else { N_ERR.fetch_add(1, Ordering::Relaxed); }
    } }
}

/// MOBATICK 원본 **뒤**. 양보 확인(억제기 모드와 같이 켰을 때) + 모르가드 사거리.
pub unsafe fn post_tick(w: usize, ctx: usize) {
    let c = cfg();
    let Some(tick) = guard(w, ctx, &c) else { return };
    if yield_mode(&c) { check_yield(w, tick); }
    minion_tick(w, tick, &c);
}

/// 아직 확인 안 한 예약 대포마다: 같은 팀·라인에 그 웨이브 슈퍼미니언(억제기 모드 버프)이 있으면 버리고, 없으면 ready.
unsafe fn check_yield(w: usize, tick: u64) {
    let todo = with_state(w, |s| {
        let mut v = [[None::<u64>; 3]; 2];
        for t in 0..2 { for l in 0..3 {
            let p = s.pending[t][l];
            if p.buf != 0 && !p.ready { v[t][l] = Some(p.wave_tick); }
        } }
        v
    });
    if todo.iter().flatten().all(|x| x.is_none()) { return; }
    let mut has_super = [[false; 3]; 2];
    if let Some((dp, dn)) = dense(w) {
        for i in 0..dn {
            let e = dp + i * ENT_STRIDE;
            if rd_u32(e + E_KIND) != Some(KIND_MINION) || rd_u8(e + E_MN_IS_RANGE) != Some(0) { continue; }
            let (Some(team), Some(line), Some(st)) = (rd_u64(e + E_TEAM), rd_u8(e + E_MN_LINE), rd_u64(e + E_SPAWN_TICK)) else { continue };
            if team > 1 || line > 2 { continue; }
            let Some(wt) = todo[team as usize][line as usize] else { continue };
            if st + WAVE_GAP_TICKS < wt || st > tick { continue; }
            if has_buff_named(e, INHIB_SUPER_BUFF) { has_super[team as usize][line as usize] = true; }
        }
    } else { N_ERR.fetch_add(1, Ordering::Relaxed); }
    let mut drop_bufs = Vec::new();
    with_state(w, |s| {
        for t in 0..2 { for l in 0..3 {
            if todo[t][l].is_none() { continue; }
            let p = &mut s.pending[t][l];
            if p.buf == 0 || p.ready { continue; }
            if has_super[t][l] { drop_bufs.push(p.buf); *p = Pend::default(); } else { p.ready = true; }
        } }
    });
    for b in drop_bufs {
        // 복제본은 World 에 안 넣었다 — 바이트만 해제(안의 Arc 참조는 새는 채로 둔다: drop 을 돌리지 않는다)
        drop(Box::from_raw(b as *mut [u64; ENT_STRIDE / 8]));
        N_YIELD.fetch_add(1, Ordering::Relaxed);
        crate::log(&format!("world {:#x} tick {}: cannon yielded to a super minion", w, tick));
    }
}

/// 원거리 미니언 버프 목록 훑기(5틱마다): 모르가드 사거리 맞추기 + 옛 억제기 모드 대포 감지(60틱마다) + 포탑 반지름 1회 실측.
unsafe fn minion_tick(w: usize, tick: u64, c: &Cfg) {
    let morgard = c.morgard_range != 0;
    let detect = tick % 60 == 0;
    if tick % 5 != 0 || (!morgard && !detect) { return; }
    let Some((dp, dn)) = dense(w) else { return };
    let probe = TOWER_RADIUS.load(Ordering::Relaxed) == u64::MAX;
    for i in 0..dn {
        let e = dp + i * ENT_STRIDE;
        let Some(kind) = rd_u32(e + E_KIND) else { return };
        if probe && kind == KIND_TOWER && TOWER_RADIUS.load(Ordering::Relaxed) == u64::MAX {
            if let (Some(r), Some(t)) = (rd_u64(e + E_RADIUS), rd_u32(e + E_ATK_CAST_TAG)) {
                TOWER_RADIUS.store(r, Ordering::Relaxed);
                TOWER_CAST_TAG.store(t as u64, Ordering::Relaxed);
            }
        }
        if kind != KIND_MINION || rd_u8(e + E_MN_IS_RANGE).unwrap_or(0) == 0 { continue; }
        let (Some(bp), Some(bl)) = (rd_u64(e + E_BUF_PTR), rd_u64(e + E_BUF_LEN)) else { continue };
        if bl == 0 || bl > 64 || !ptr_ok(bp as usize) { continue; }
        let (mut mine, mut epic) = (0usize, false);
        for k in 0..bl as usize {
            let it = bp as usize + k * BUFF_SIZE;
            if name_is(it, CANNON_BUFF_NAME) { mine = it; }
            else if name_is(it, EPIC_MINION_BUFF) { epic = true; }
            else if detect && name_is(it, INHIB_OLD_CANNON_BUFF) { N_OLD_INHIB_CANNON.fetch_add(1, Ordering::Relaxed); }
        }
        if mine == 0 || !morgard { continue; }
        let want = if epic { c.morgard_range } else { 0 };
        let (Some(cur), Some(agg)) = (rd_u64(mine + B_RANGE), rd_u64(e + E_RANGE_BONUS)) else { continue };
        if cur == want { continue; }
        // 우리 버프 항목의 사거리와 합산값을 같은 차이만큼 고친다 → 게임이 언제 다시 합산하든 결과가 같다(버프를 붙였다 떼지 않음)
        if wr_u64(mine + B_RANGE, want) {
            wr_u64(e + E_RANGE_BONUS, agg.wrapping_add(want).wrapping_sub(cur));
            if epic { N_MORGARD_ON.fetch_add(1, Ordering::Relaxed); } else { N_MORGARD_OFF.fetch_add(1, Ordering::Relaxed); }
            crate::log(&format!("world {:#x} tick {}: cannon id {} morgard range {} -> {}", w, tick, rd_u64(e + E_ID).unwrap_or(0), cur, want));
        }
    }
}

unsafe fn name_is(it: usize, name: &[u8]) -> bool {
    if rd_u32(it + B_NAME_LEN) != Some(name.len() as u32) { return false; }
    let mut b = [0u8; 32];
    let n = name.len().min(32);
    rd_bytes(it + B_NAME, &mut b[..n]) && &b[..n] == name
}
unsafe fn has_buff_named(e: usize, name: &[u8]) -> bool {
    let (Some(bp), Some(bl)) = (rd_u64(e + E_BUF_PTR), rd_u64(e + E_BUF_LEN)) else { return false };
    if bl == 0 || bl > 64 || !ptr_ok(bp as usize) { return false; }
    (0..bl as usize).any(|k| name_is(bp as usize + k * BUFF_SIZE, name))
}

// ── 모르가드 관문 ─────────────────────────────────────────────────────────
/// 관문 거리: 바닐라 80000 은 원거리 미니언(35000 + 자기 반지름 10000 + 대상 반지름)에 대상 반지름 35000 까지 여유를 준다.
/// 대포는 사거리 가산 + 커진 반지름만큼 늘려 같은 여유를 유지한다.
pub fn gate_for(c: &Cfg) -> u64 {
    let extra = (10000i64 * c.radius_mult.max(0) as i64 / 100) as u64;
    GATE_VANILLA + c.morgard_range + extra
}
pub fn morgard_on(c: &Cfg) -> bool { c.enabled && c.morgard_range != 0 }

/// 설치 때 1회: run_action 의 80000 관문 imm64 를 바꾼다. 원본 바이트가 다르면(패치·다른 모드) 손대지 않는다.
pub unsafe fn patch_range_gate(c: &Cfg) {
    if !morgard_on(c) { GATE_STATE.store(3, Ordering::Relaxed); return; }
    let a = crate::hook::exe_base() + RVA_MINION_RANGE_GATE;
    let mut cur = [0u8; 15];
    if !rd_bytes(a, &mut cur) || cur != GATE_ORIG {
        GATE_STATE.store(2, Ordering::Relaxed);
        crate::log(&format!("GATE SKIP: bytes {:02x?}", cur));
        return;
    }
    let g = gate_for(c);
    let v = g.saturating_mul(g).saturating_add(1);
    if crate::hook::patch_code(a + 2, &v.to_le_bytes()) {
        GATE_VALUE.store(g, Ordering::Relaxed);
        GATE_STATE.store(1, Ordering::Relaxed);
        crate::log(&format!("GATE OK: {} -> {}", GATE_VANILLA, g));
    } else { GATE_STATE.store(4, Ordering::Relaxed); }
}

// ── 스폰 ─────────────────────────────────────────────────────────────────
/// 웨이브 번호(1부터)와 틱으로 대포를 넣을지 — 기본: 5분 전 3웨이브마다(3·6·9…), 5~8분 2웨이브마다, 8분 뒤 매 웨이브.
pub fn cannon_wave(c: &Cfg, wave: u32, tick: u64) -> bool {
    let every = if tick >= c.late_ticks { c.every[2] } else if tick >= c.mid_ticks { c.every[1] } else { c.every[0] };
    every != 0 && wave != 0 && wave % every == 0
}

/// spawn_minion 원본이 out 을 다 쓴 뒤: 웨이브의 첫 원거리 미니언이면 웨이브를 세고, 주기에 맞으면 복제해 예약.
pub unsafe fn after_spawn_minion(out: usize, tick: u64) {
    let c = cfg();
    if !c.enabled { return; }
    let w = CUR_W.with(|v| v.get());
    if w == 0 || !ptr_ok(out) { return; }
    if rd_u32(out + E_KIND) != Some(KIND_MINION) { return; }
    if rd_u8(out + E_MN_IS_RANGE).unwrap_or(0) == 0 { return; }
    let (Some(team), Some(line)) = (rd_u64(out + E_TEAM), rd_u8(out + E_MN_LINE)) else { return };
    if team > 1 || line > 2 { return; }
    let (t, l) = (team as usize, line as usize);
    let ready = !yield_mode(&c);
    let go = with_state(w, |s| {
        if !s.seen { return false; } // pre 를 아직 못 본 World(훅이 틱 중간에 걸림)
        if s.wave_tick[t][l] != 0 && tick.saturating_sub(s.wave_tick[t][l] - 1) < WAVE_GAP_TICKS { return false; } // 같은 웨이브의 두 번째 원거리
        s.wave_tick[t][l] = tick + 1;
        s.waves[t][l] = s.waves[t][l].saturating_add(1);
        N_WAVES.fetch_add(1, Ordering::Relaxed);
        if s.pending[t][l].buf != 0 { return false; }
        cannon_wave(&c, s.waves[t][l], tick)
    });
    if !go { return; }
    let f_clone = FN_CLONE.load(Ordering::Relaxed);
    if f_clone == 0 { return; }
    // out 은 원본이 다 쓴 완성 엔티티 — 그대로 복제해 두고(원본 미니언은 손대지 않음) 다음 틱 pre 에 버프 붙여 삽입
    let buf: Box<[u64; ENT_STRIDE / 8]> = Box::new([0u64; ENT_STRIDE / 8]);
    let b = Box::into_raw(buf) as usize;
    core::mem::transmute::<usize, FnClone>(f_clone)(b as *mut u8, out as *const u8);
    with_state(w, |s| s.pending[t][l] = Pend { buf: b, wave_tick: tick, ready });
}

/// 대포 복제본(add_entity 전)의 처치 골드 칸을 cfg 절대값으로. -1 이면 원거리 미니언 값 그대로.
unsafe fn set_gold(b: usize, c: &Cfg) {
    if let Some(g) = rd_u64(b + E_MN_GOLD) {
        GOLD_SEEN_MIN.fetch_min(g, Ordering::Relaxed);
        GOLD_SEEN_MAX.fetch_max(g, Ordering::Relaxed);
    }
    if c.gold >= 0 && wr_u64(b + E_MN_GOLD, c.gold as u64) { N_GOLD_SET.fetch_add(1, Ordering::Relaxed); }
}

/// 복제해 둔 미니언 버퍼에 버프를 붙이고 World 에 넣는다. 버퍼는 add_entity 가 move 하므로 바이트만 해제.
unsafe fn spawn_buffed(w: usize, b: usize, buf: &[u8; BUFF_SIZE]) -> bool {
    let f_buff = FN_ADD_BUFF.load(Ordering::Relaxed);
    let f_add = FN_ADD_ENTITY.load(Ordering::Relaxed);
    if f_buff == 0 || f_add == 0 || !ptr_ok(b) { return false; }
    core::mem::transmute::<usize, FnAddBuff>(f_buff)(b, buf.as_ptr()); // push + 재계산 + HP 비례
    if let Some(mx) = rd_u64(b + E_MAX_HP) { wr_u64(b + E_HP, mx); }
    core::mem::transmute::<usize, FnAddEntity>(f_add)(w, b as *mut u8);
    drop(Box::from_raw(b as *mut [u64; ENT_STRIDE / 8]));
    true
}

/// 대포 버프 이름 — 그림 교체(view.rs)와 모르가드(minion_tick)가 이 이름으로 대포를 알아본다.
pub const CANNON_BUFF_NAME: &[u8] = b"tfm2_cannon_minion";
/// 영구 버프(BuffState 0x120) — 공격·체력 배율 %, 방어·마저 가산, 충돌 크기 %
pub fn cannon_buff(c: &Cfg) -> [u8; BUFF_SIZE] {
    let name = CANNON_BUFF_NAME;
    let mut b = [0u8; BUFF_SIZE];
    b[B_NAME_LEN..B_NAME_LEN + 4].copy_from_slice(&(name.len() as u32).to_le_bytes());
    b[B_NAME..B_NAME + name.len()].copy_from_slice(name);
    b[B_DURATION..B_DURATION + 4].copy_from_slice(&0u32.to_le_bytes()); // Permanent
    let mut put = |off: usize, v: i32| b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    put(B_ATTACK_MULT, c.attack_mult);
    put(B_HP_MULT, c.hp_mult);
    put(B_DEFENCE, c.defence);
    put(B_MR, c.mr);
    put(B_RADIUS_MULT, c.radius_mult);
    b
}
