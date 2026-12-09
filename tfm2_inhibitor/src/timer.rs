//! v0.2.0 억제기 부활 타이머 — 미니맵(억제기 자리)과 점수판 아래(팀별)에 「남은 시간」을 그린다.
//! 판단은 **화면 쪽**에서만 한다(배경 병렬 시뮬·사전시뮬 World 와 짝지을 필요가 없게):
//!   바닐라 미니맵 렌더 덩어리 0x23a18c0 진입 훅 → a2 = 화면 경기 GameView(GV) · a4 = 뷰 옵션.
//!   GV 의 VE 표를 훑어 억제기 VE(이름 끝 "tower" ∧ 억제기 좌표)가 살아 있는지 보고, 살아 있다 → 사라짐/dead 로 바뀐
//!   재생 틱(GV+0x290)을 파괴 시각으로 기록한다. 남은 시간 = 파괴 + respawn_sec×60 − 재생 틱.
//!   ⚠화면에 들어오기 전에 이미 깨져 있던 억제기(중간 합류·리플레이 건너뛰기)는 파괴 시각을 몰라 표시하지 않는다.
//! 그리기 = SDK post_render `draw_text("UI")` (경기 필드 위 — 표준 UI 노드는 경기 월드 아래에 깔려 가려진다).
//! 근거 RE = REPORT\tfm2_inhibitor\RE\2026-12-02_미니맵렌더-23a18c0-훅사양.md
#![allow(dead_code)]
use crate::mem::{rd_bytes, rd_u32, rd_u64, rd_u8};
use mod_api_stable::{StableClient, TextAlignXV1, TextAlignYV1};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

pub const RVA_MINIMAP: usize = 0x3541b30;
/// 진입 16B(검증용) — 앞 12B(push×8)만 트램폴린으로 옮긴다(복귀 0x23a18cc = sub rsp,0xC58 명령 경계)
pub const PRO_MINIMAP: [u8; 16] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x48]; // 0.8.0 sub rsp,0xC48 (0.8.0b 0xC58)

// GameView(0.8.0 · 괄호 = 0.8.0b · 일괄 +0x18) — 근거 = 신 0x3541b30 asm 대조(RE\2026-12-09_0.8.0-재핀판정.md)
const GV_NO_MINIMAP: usize = 0x159; // u8 != 0 → 미니맵 안 그림 (0x141)
const GV_POS_SET: usize = 0x14C;    // u32 == 1 → 씬 지정 위치 (0x134)
const GV_POS: usize = 0x150;        // f32 x, y (0x138)
const GV_PLAYED: usize = 0x2E8;    // u64 재생 틱 (0x2D0)
const GV_VE_CTRL: usize = 0x190;    // hashbrown ctrl ptr (0x178)
const GV_VE_MASK: usize = 0x198;    // bucket_mask (0x180)
const VE_BUCKET: usize = 0x298;     // 버킷 = id u64 + VE (0x1D0 · VE 는 여전히 버킷+8)
// 뷰 옵션(a4) — 0.8.0b·0.8.0 그대로
const OPT_FULL: usize = 0x4D;
const OPT_ALT: usize = 0x4E;
// VE (0.8.0b·0.8.0 같음 — 버킷 0x298·필드 대조 · 괄호 = 0.7.4)
const VE_NAME_PTR: usize = 0xE0;   // (0x40)
const VE_NAME_LEN: usize = 0xE8;   // (0x48)
const VE_ACT_PTR: usize = 0x110;   // (0x70)
const VE_ACT_LEN: usize = 0x118;   // (0x78)
const VE_DEAD: usize = 0x282;      // (0x1BA · dead-retain 신 0x2f33260 `cmp byte [rdx+0x282],1`)
const VE_X: usize = 0x23C;         // (0x17C)
const VE_Y: usize = 0x240;         // (0x180)
// Assets(a5): +0x4F0 bit0 → 바닐라 미니맵 타이머 글자 26, 아니면 18 (0.8.0b·0.8.0 그대로)
const AS_BIG_FONT: usize = 0x4F0;

type FnMinimap = extern "win64" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> usize;
pub static NEXT: AtomicUsize = AtomicUsize::new(0);
pub static CALLS: AtomicU64 = AtomicU64::new(0);
pub static SCANS_BAD: AtomicU64 = AtomicU64::new(0);

pub extern "win64" fn minimap_detour(a1: usize, gv: usize, a3: usize, opt: usize, a5: usize, a6: usize, a7: usize, a8: usize) -> usize {
    CALLS.fetch_add(1, Ordering::Relaxed);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { observe(gv, opt, a5) }));
    let next = NEXT.load(Ordering::Acquire);
    // next == 0 일 수 없다(설치 전에 detour 로 들어올 수 없음) — 그래도 방어: a1 을 그대로 돌려주면 콜러가 빈 Vec 로 읽는다
    if next == 0 { return a1; }
    unsafe { core::mem::transmute::<usize, FnMinimap>(next)(a1, gv, a3, opt, a5, a6, a7, a8) }
}

// ── 화면 상태(GV 별) ─────────────────────────────────────────────────────
#[derive(Clone, Copy, Default)]
struct Slot {
    seen_alive: bool,       // 이 GV 에서 한 번이라도 살아 있는 걸 봤나
    alive: bool,
    dead_at: Option<u64>,   // 살아 있다 → 없어진 재생 틱
}
#[derive(Clone, Default)]
struct Screen {
    last_played: u64,
    slots: [[Slot; 3]; 2],
    last_call: u64,
}
static SCREENS: Mutex<Option<HashMap<usize, Screen>>> = Mutex::new(None);

/// post_render 가 그릴 것(가장 최근에 미니맵을 그린 GV 기준)
#[derive(Clone, Default)]
pub struct Display {
    pub seq: u64,
    pub origin: Option<(f32, f32)>,        // 미니맵 아이콘 기준점 o = 원점 + (20,20)
    pub big_font: bool,
    pub left: [[Option<u64>; 3]; 2],       // 남은 틱(파괴 시각을 아는 깨진 억제기만)
    pub pos: [[(u64, u64); 3]; 2],         // 억제기 sim 좌표
}
static DISPLAY: Mutex<Display> = Mutex::new(Display { seq: 0, origin: None, big_font: false, left: [[None; 3]; 2], pos: [[(0, 0); 3]; 2] });

fn ends_with(addr: usize, len: usize, suffix: &[u8]) -> bool {
    if len < suffix.len() || len > 64 { return false; }
    let mut b = [0u8; 64];
    let ok = unsafe { rd_bytes(addr, &mut b[..len]) };
    ok && &b[len - suffix.len()..len] == suffix
}

unsafe fn observe(gv: usize, opt: usize, assets: usize) {
    let c = crate::inhib::cfg();
    if !c.enabled { return; }
    let Some(pos) = crate::inhib::inhib_positions_cached() else { return };
    let Some(played) = rd_u64(gv + GV_PLAYED) else { return };
    // 이 GV 에 지금 있는 억제기 VE (팀, 라인) → 살아 있음
    let mut alive = [[false; 3]; 2];
    let (Some(ctrl), Some(mask)) = (rd_u64(gv + GV_VE_CTRL), rd_u64(gv + GV_VE_MASK)) else { return };
    let (ctrl, mask) = (ctrl as usize, mask as usize);
    if ctrl == 0 || mask == 0 || mask >= 1 << 16 || (mask + 1) & mask != 0 { SCANS_BAD.fetch_add(1, Ordering::Relaxed); return; }
    let mut cb = vec![0u8; mask + 1];
    if !rd_bytes(ctrl, &mut cb) { SCANS_BAD.fetch_add(1, Ordering::Relaxed); return; }
    for (i, &cv) in cb.iter().enumerate() {
        if cv & 0x80 != 0 { continue; } // 빈칸·삭제
        let ve = ctrl.wrapping_sub((i + 1) * VE_BUCKET) + 8;
        let (Some(np), Some(nl)) = (rd_u64(ve + VE_NAME_PTR), rd_u64(ve + VE_NAME_LEN)) else { continue };
        if !ends_with(np as usize, nl as usize, b"tower") { continue; }
        let (Some(xb), Some(yb)) = (rd_u32(ve + VE_X), rd_u32(ve + VE_Y)) else { continue };
        let (x, y) = (f32::from_bits(xb) as f64 * 1000.0, f32::from_bits(yb) as f64 * 1000.0);
        if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 { continue; }
        let Some((t, l)) = crate::inhib::inhib_slot_at((x as u64, y as u64)) else { continue };
        let dead_flag = rd_u8(ve + VE_DEAD).unwrap_or(0) != 0;
        let dead_act = match (rd_u64(ve + VE_ACT_PTR), rd_u64(ve + VE_ACT_LEN)) { (Some(p), Some(n)) => ends_with(p as usize, n as usize, b"dead"), _ => false };
        if !dead_flag && !dead_act { alive[t][l] = true; }
    }
    let call = CALLS.load(Ordering::Relaxed);
    let mut g = SCREENS.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    map.retain(|_, s| call.saturating_sub(s.last_call) < 3600); // 오래 안 그려진 GV 는 버린다
    let s = map.entry(gv).or_default();
    // 되감기(리플레이 처음부터·새 경기에 같은 GV 재사용) = 기록 초기화
    if played + 60 < s.last_played { *s = Screen::default(); }
    s.last_played = played;
    s.last_call = call;
    let mut left = [[None; 3]; 2];
    for t in 0..2 { for l in 0..3 {
        if !crate::inhib::lane_on(&c, l) { continue; }
        let sl = &mut s.slots[t][l];
        if alive[t][l] {
            sl.alive = true; sl.seen_alive = true; sl.dead_at = None;
        } else {
            if sl.alive { sl.dead_at = Some(played); } // 살아 있다 → 없어짐 = 파괴 시각
            sl.alive = false;
        }
        if let Some(d) = sl.dead_at {
            if c.respawn_ticks > 0 {
                let due = d + c.respawn_ticks;
                if due > played { left[t][l] = Some(due - played); }
            }
        }
    } }
    drop(g);
    // 미니맵 원점(RE §3) — GV+0x131 != 0 이면 미니맵 없음
    let origin = if rd_u8(gv + GV_NO_MINIMAP).unwrap_or(1) != 0 { None }
        else if rd_u32(gv + GV_POS_SET) == Some(1) {
            match (rd_u32(gv + GV_POS), rd_u32(gv + GV_POS + 4)) { (Some(x), Some(y)) => Some((f32::from_bits(x), f32::from_bits(y))), _ => None }
        } else if rd_u8(opt + OPT_FULL).unwrap_or(0) != 0 { Some((1561.0, 720.0)) }
        else { Some((if rd_u8(opt + OPT_ALT).unwrap_or(0) != 0 { 995.0 } else { 565.0 }, 711.0)) };
    let big_font = rd_u8(assets + AS_BIG_FONT).map(|v| v & 1 != 0).unwrap_or(false);
    let mut d = DISPLAY.lock().unwrap_or_else(|e| e.into_inner());
    d.seq = d.seq.wrapping_add(1);
    d.origin = origin.map(|(x, y)| (x + 20.0, y + 20.0));
    d.big_font = big_font;
    d.left = left;
    d.pos = pos;
}

// ── 그리기(post_render) ──────────────────────────────────────────────────
static LAST_SEQ: AtomicU64 = AtomicU64::new(0);
static STALE: AtomicU64 = AtomicU64::new(u64::MAX / 2);
pub static DRAWN: AtomicU64 = AtomicU64::new(0);
static KO: AtomicBool = AtomicBool::new(false);
static LANG_POLL: AtomicU64 = AtomicU64::new(0);

/// 게임 UI 언어(`<게임>\config\game\base.json` 의 "lang") — 영어 글꼴에 한글을 쓰면 □ 로 깨진다(serpen 07-25 실측)
fn poll_lang() {
    if LANG_POLL.fetch_add(1, Ordering::Relaxed) % 300 != 0 { return; }
    let Some(d) = crate::mod_dir() else { return };
    let p = std::path::Path::new(&d).parent().and_then(|m| m.parent()).map(|g| g.join("config").join("game").join("base.json"));
    let Some(t) = p.and_then(|p| std::fs::read_to_string(p).ok()) else { return };
    let ko = t.find("\"lang\"").and_then(|i| t[i + 6..].split('"').nth(1).map(|v| v.eq_ignore_ascii_case("ko"))).unwrap_or(false);
    KO.store(ko, Ordering::Relaxed);
}

fn mmss(ticks: u64) -> String { let s = ticks.div_ceil(60); format!("{}:{:02}", s / 60, s % 60) }

pub fn post_render(ctx: &mut StableClient<'_>) {
    poll_lang();
    let d = DISPLAY.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // 미니맵 렌더가 최근에 불리지 않았으면(경기 화면이 아님) 아무것도 안 그린다
    if d.seq != LAST_SEQ.swap(d.seq, Ordering::Relaxed) { STALE.store(0, Ordering::Relaxed); } else { STALE.fetch_add(1, Ordering::Relaxed); }
    if STALE.load(Ordering::Relaxed) > 30 { return; }
    let ko = KO.load(Ordering::Relaxed);
    const FONT: &str = "asset/base/font/set/bold";
    const Z: i32 = 120;
    let mut drew = 0u64;
    // ① 미니맵: 억제기 자리 위에 m:ss (바닐라 에픽 타이머와 같은 사각형 · 흰 글자 · 어두운 받침)
    if let Some((ox, oy)) = d.origin {
        let size = if d.big_font { 22.0 } else { 16.0 };
        for t in 0..2 { for l in 0..3 {
            let Some(left) = d.left[t][l] else { continue };
            let (sx, sy) = d.pos[t][l];
            let (cx, cy) = (ox + sx as f32 / 3000.0, oy + sy as f32 / 3000.0);
            let txt = mmss(left);
            ctx.draw_rect("UI", cx - 22.0, cy - 10.0, 44.0, 20.0, Z, 5.0, 0x000000b4);
            if ctx.draw_text("UI", &txt, FONT, (cx - 40.0, cy - 15.0, 80.0, 30.0), Z + 1, size, if t == 0 { 0x9fd2ffff } else { 0xffa8a8ff }, TextAlignXV1::Center, TextAlignYV1::Center) { drew += 1; }
        } }
    }
    // ② 점수판 아래: 팀별 「억제기 탑 2:31 · 미드 4:10」(그 팀의 깨진 억제기 = 상대가 슈퍼미니언을 받는 라인)
    let lane_names: [&str; 3] = if ko { ["탑", "미드", "봇"] } else { ["TOP", "MID", "BOT"] };
    let head = if ko { "억제기" } else { "Inhib" };
    for t in 0..2 {
        let parts: Vec<String> = (0..3).filter_map(|l| d.left[t][l].map(|v| format!("{} {}", lane_names[l], mmss(v)))).collect();
        if parts.is_empty() { continue; }
        let txt = format!("{} {}", head, parts.join("  "));
        let (w, h, y) = (250.0f32, 24.0f32, 52.0f32);
        let x = if t == 0 { 653.0 } else { 1920.0 - 653.0 - w };
        ctx.draw_rect("UI", x, y, w, h, Z, 6.0, 0x1f2230e6);
        if ctx.draw_text("UI", &txt, FONT, (x + 6.0, y, w - 12.0, h), Z + 1, 15.0, if t == 0 { 0x9fd2ffff } else { 0xffa8a8ff }, TextAlignXV1::Center, TextAlignYV1::Center) { drew += 1; }
    }
    DRAWN.fetch_add(drew, Ordering::Relaxed);
}

pub fn stats() -> String {
    let d = DISPLAY.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let r = Ordering::Relaxed;
    format!("minimap calls={} bad_scans={} drawn_labels={} origin={:?} left={:?}", CALLS.load(r), SCANS_BAD.load(r), DRAWN.load(r), d.origin, d.left)
}
