//! tfm2_inhibitor v0.1.0 — 롤식 억제기(게임 0.8.0b · stable 껍데기 + exe RE 네이티브 훅).
//! 라인마다 2차 포탑 뒤에 공격하지 않는 억제기를 세운다. 억제기가 깨지면 그 라인 상대 미니언이 강화되고,
//! 일정 시간 뒤 억제기가 다시 생긴다. 쌍둥이 포탑은 억제기가 하나라도 깨져 있어야, 넥서스는 쌍둥이 둘이 깨지면 공격 가능.
//! 설계·RE 원문 = F:\claude\tfm2\mods_report\tfm2_inhibitor\ (RVA 근거 = RE\2026-11-26_*.md).
//! 안전: 모든 detour 본문 catch_unwind · 메모리는 VEH 보호 읽기/쓰기 · 프롤로그 검증 · 외부 훅 체인(serpen 과 MOBATICK 공유).
#![allow(dead_code)]
use mod_api_stable::{declare_stable_mod, LogLevel, StableClient, StableExtension, StableHost, StableMod};
use std::io::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

mod ai;
mod game;
mod hook;
mod inhib;
mod mem;
mod view;
mod perf;
mod status;
mod timer;
#[path = "../../common/log_dir.rs"]
mod log_dir;

use game::*;

pub const MOD_ID: &str = "tfm2_inhibitor";
pub const VERSION: &str = "0.2.4";
/// 진단 로그(설치 결과·경기별 생성/재생성·주기 카운터). ⚠배포 전 /deploy 디버그 OFF 점검 대상.
/// v0.1.6~(릴리스) = false. 시험할 때만 true 로 다시 빌드 (cfg perf_log 도 이 로그로 나오므로 false 면 출력 없음).
pub const LOG_ENABLED: bool = false;
const LOG_LINE_CAP: u64 = 20000; // v0.1.5: 파괴·재생성 줄이 늘어 2000 → 20000 (~2MB)

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleFileNameW(module: usize, buf: *mut u16, size: u32) -> u32;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, h: *mut usize) -> i32;
    fn GetModuleHandleW(name: *const u16) -> usize;
}
pub fn mod_dir() -> Option<String> {
    let mut h: usize = 0;
    if unsafe { GetModuleHandleExW(0x4 | 0x2, mod_dir as *const () as *const u16, &mut h) } == 0 || h == 0 { return None; }
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() { return None; }
    let p = String::from_utf16_lossy(&buf[..n]);
    p.rfind(|c| c == '\\' || c == '/').map(|i| p[..i].to_string())
}
fn ts() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let s = ms / 1000 + 9 * 3600;
    format!("{:02}:{:02}:{:02}.{:03}", (s / 3600) % 24, (s / 60) % 60, s % 60, ms % 1000)
}
static LOG_N: AtomicU64 = AtomicU64::new(0);
static LOG_LOCK: Mutex<()> = Mutex::new(());
pub fn log(msg: &str) {
    if !LOG_ENABLED { return; }
    if LOG_N.fetch_add(1, Ordering::Relaxed) >= LOG_LINE_CAP { return; }
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = mod_dir() {
        let dir = log_dir::log_dir(&d);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}\\inhibitor.log", dir)) {
            let _ = writeln!(f, "[{}] {}", ts(), msg);
        }
    }
}

/// 모르가드 대포 진단(12-05 · 1호기 재시험용) — `inhibitor_diag.log` 에 따로 쓴다(LOG 상한과 분리). ⚠릴리스 = false.
pub const DIAG: bool = false;
const DIAG_LINE_CAP: u64 = 60000;
static DIAG_N: AtomicU64 = AtomicU64::new(0);
pub fn diag(msg: &str) {
    if !DIAG { return; }
    if DIAG_N.fetch_add(1, Ordering::Relaxed) >= DIAG_LINE_CAP { return; }
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = mod_dir() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}\\inhibitor_diag.log", d)) {
            let _ = writeln!(f, "[{}] {}", ts(), msg);
        }
    }
}

// ── 설정 파일 ─────────────────────────────────────────────────────────────
const CFG_DEFAULT: &str = "# tfm2_inhibitor settings (key = value). Restart the game after editing.\n\
# tfm2_inhibitor 설정 (키 = 값). 고친 뒤 게임을 다시 켜야 적용된다.\n\
# Delete this file to get the defaults back (the mod writes a new one on the next start).\n\
# 이 파일을 지우면 다음 실행 때 기본값으로 다시 만들어진다.\n\
\n\
# Whole mod on/off. 0 = vanilla matches.\n\
# 모드 전체 켜기/끄기. 0 = 원래 게임과 같음.\n\
enabled = 1\n\
\n\
# ── Inhibitors / 억제기 ──\n\
# Lanes that get an inhibitor: all, or any of top,mid,bot (e.g. lanes = mid  /  lanes = top,bot).\n\
#   A lane without an inhibitor works like vanilla: once its two towers fall, the nexus towers open.\n\
# 억제기를 둘 라인: all 또는 top,mid,bot 중 골라서 (예: lanes = mid  /  lanes = top,bot).\n\
#   억제기가 없는 라인은 원래 게임처럼 1·2차 포탑이 다 깨지면 쌍둥이 포탑이 열린다.\n\
lanes = all\n\
# Respawn time in seconds. 0 = destroyed inhibitors never come back.\n\
# 부활 시간(초). 0 = 깨진 억제기가 다시 생기지 않음.\n\
respawn_sec = 300\n\
# 1 = show the respawn countdown of destroyed inhibitors on the minimap and under each team's scoreboard. 0 = hide.\n\
# 1 = 깨진 억제기의 부활까지 남은 시간을 미니맵과 팀 점수판 아래에 표시. 0 = 표시 안 함.\n\
respawn_timer = 1\n\
# Health as a percent of a nexus tower's health (100 = same, 200 = double).\n\
# 체력: 쌍둥이 포탑 체력 대비 % (100 = 같음, 200 = 2배).\n\
hp_pct = 100\n\
# Position on the lane, in percent: 0 = at the lane's second tower, 100 = at the minion spawn point.\n\
# 위치(%): 0 = 그 라인 2차 포탑 자리, 100 = 미니언 출발점.\n\
position_pct = 50\n\
# 1 = the nexus towers can only be attacked while at least one of their team's inhibitors is down (LoL rule).\n\
#   0 = vanilla rule.\n\
# 1 = 쌍둥이 포탑은 자기 팀 억제기가 하나라도 깨져 있어야 공격할 수 있다(롤 규칙). 0 = 원래 게임 규칙.\n\
lock_twin = 1\n\
# 1 = once both nexus towers are destroyed, the nexus can be attacked even if inhibitors are alive (LoL rule).\n\
#   0 = vanilla rule.\n\
# 1 = 쌍둥이 포탑 둘이 깨지면 억제기가 살아 있어도 넥서스를 공격할 수 있다(롤 규칙). 0 = 원래 게임 규칙.\n\
lol_nexus = 1\n\
\n\
# ── Super minions / 슈퍼미니언 ──\n\
# 1 = while an inhibitor is down, every enemy minion wave in that lane brings 1 extra super minion. 0 = off.\n\
# 1 = 억제기가 깨진 라인은 상대 미니언 웨이브마다 슈퍼미니언이 1마리 더 나온다. 0 = 끔.\n\
super_minion = 1\n\
# Attack / health bonus over a melee minion, in percent (150 = 2.5x, 300 = 4x).\n\
# 근접 미니언보다 공격력·체력을 몇 % 더 (150 = 2.5배, 300 = 4배).\n\
super_attack_pct = 150\n\
super_hp_pct = 300\n\
# Defense / magic resist added on top of a melee minion's (flat values).\n\
# 근접 미니언 방어·마법저항에 더하는 값.\n\
super_defence = 40\n\
super_magic_resist = 40\n\
# Collision size bonus in percent (does not change the sprite size).\n\
# 충돌 크기를 몇 % 더 (그림 크기는 그대로).\n\
super_size_pct = 30\n\
# Minimum seconds between two super minions in the same lane (keeps it at one per wave).\n\
# 같은 라인 슈퍼미니언 사이 최소 간격(초) — 웨이브마다 1마리로 맞추는 용도.\n\
super_gap_sec = 10\n\
\n\
# ── Cannon minions / 대포 미니언 ──\n\
# 1 = some minion waves bring 1 extra cannon (siege) minion, like League of Legends. 0 = off.\n\
#   In a lane whose enemy inhibitor is down, the super minion takes the cannon's place (LoL rule).\n\
# 1 = 롤처럼 일부 미니언 웨이브에 대포 미니언이 1마리 더 나온다. 0 = 끔.\n\
#   상대 억제기가 깨진 라인에서는 대포 대신 슈퍼미니언이 나온다(롤 규칙).\n\
cannon_minion = 1\n\
# A cannon comes every N waves: before cannon_mid_min minutes (match clock), until cannon_late_min, and after that.\n\
#   0 = never in that phase. Minutes may have decimals (e.g. 4.5).\n\
#   Defaults = every 3rd wave, every 2nd wave from 5:00, every wave from 8:00.\n\
#   LoL uses 15:00 / 25:00, but a Teamfight Manager 2 match usually ends in 6-12 minutes,\n\
#   so those times would almost never come. Set 15 and 25 here for the exact LoL timing.\n\
# 몇 웨이브마다 나올지: cannon_mid_min 분(경기 시계) 전 / cannon_late_min 분 전 / 그 뒤.\n\
#   0 = 그 구간엔 안 나옴. 분은 소수도 된다(예: 4.5).\n\
#   기본 = 3웨이브마다, 5분부터 2웨이브마다, 8분부터 매 웨이브.\n\
#   롤은 15분 / 25분이지만 팀파매2 경기는 보통 6~12분에 끝나 그 시각까지 거의 가지 않는다.\n\
#   롤과 똑같이 하려면 여기를 15 와 25 로.\n\
cannon_every_early = 3\n\
cannon_every_mid = 2\n\
cannon_every_late = 1\n\
cannon_mid_min = 5\n\
cannon_late_min = 8\n\
# Attack / health bonus over a ranged minion, in percent (80 = 1.8x, 200 = 3x).\n\
# 원거리 미니언보다 공격력·체력을 몇 % 더 (80 = 1.8배, 200 = 3배).\n\
cannon_attack_pct = 80\n\
cannon_hp_pct = 200\n\
# Defense / magic resist added on top of a ranged minion's (flat values).\n\
# 원거리 미니언 방어·마법저항에 더하는 값.\n\
cannon_defence = 20\n\
cannon_magic_resist = 20\n\
# Collision size bonus in percent.\n\
# 충돌 크기를 몇 % 더.\n\
cannon_size_pct = 20\n\
# Extra attack range of a cannon minion while it has the Morgard buff (towers reach 75000, ranged minions 35000).\n\
#   The default 50000 lets an empowered cannon hit towers from outside their range, like LoL's Baron siege minions. 0 = off.\n\
# 모르가드 버프를 받은 대포 미니언의 사거리 가산 (포탑 75000, 원거리 미니언 35000).\n\
#   기본 50000 = 포탑 사거리 밖에서 포탑을 칠 수 있다(롤 바론 버프 대포처럼). 0 = 끔.\n\
cannon_morgard_range = 50000\n\
# Gold for killing a cannon minion, as an exact amount (only the champion who lands the last hit gets it).\n\
#   -1 = same as a ranged minion: the game gives 20, +4 every 30 seconds from 1:00, up to 50 at 4:30.\n\
#   0 or more = that much, then the game applies its usual position rule (e.g. a support gets 85%).\n\
# 대포 미니언 처치 골드(정확한 값 · 막타 친 챔피언 1명만 받는다).\n\
#   -1 = 원거리 미니언과 같음: 게임 값 20, 1:00 부터 30초마다 +4, 4:30 에 최대 50.\n\
#   0 이상 = 그 값. 그 뒤 게임의 포지션 규칙은 그대로 적용된다(예: 서포터는 85%).\n\
cannon_gold = -1\n\
\n\
# ── Diagnostics (leave as is) / 진단 (그대로 둘 것) ──\n\
# fast_path = 1 uses the optimized code path (cached positions, updates only when something changes).\n\
#   0 = the older, slower path with the same result.\n\
# fast_path = 1 이면 최적화 경로(좌표 캐시, 바뀔 때만 갱신). 0 = 예전 경로(더 느리고 결과는 같음).\n\
fast_path = 1\n\
# perf_log = 1 writes timing to the mod log. Release builds have the log turned off, so it does nothing.\n\
# perf_log = 1 이면 시간 측정을 로그에 쓴다. 배포판은 로그가 꺼져 있어 아무것도 안 나온다.\n\
perf_log = 0\n";

/// v0.2.1·v0.2.2 cfg 의 대포 시각 설명(롤 15분/25분 기본) — 이 4줄이 그대로 있으면 v0.2.3 설명으로 바꾼다.
const OLD_CANNON_TIMING_NOTE: [&str; 4] = [
    "# A cannon comes every N waves: before cannon_mid_min minutes, until cannon_late_min, and after that.",
    "#   LoL = every 3rd wave, every 2nd wave from 15:00, every wave from 25:00. 0 = never in that phase.",
    "# 몇 웨이브마다 나올지: cannon_mid_min 분 전 / cannon_late_min 분 전 / 그 뒤.",
    "#   롤 = 3웨이브마다, 15분부터 2웨이브마다, 25분부터 매 웨이브. 0 = 그 구간엔 안 나옴.",
];

/// 옛 판(v0.2.1·v0.2.2)이 만든 cfg 를 v0.2.3 기본(5분·8분)으로 올린다. 바꿀 게 없으면 None.
/// - 옛 설명 4줄이 연달아 그대로 있으면 새 설명(한·영)으로 바꾼다.
/// - 그때 `cannon_mid_min = 15` · `cannon_late_min = 25`(옛 기본값 그대로)면 5 · 8 로 바꾼다.
///   옛 판에선 기본값과 「일부러 롤 시각을 고른 것」을 구분할 수 없어 기본값으로 본다 — 새 설명이 15·25 로 되돌리는 법을 알려 준다.
/// - 값을 다른 수로 고쳐 둔 사람의 값은 건드리지 않는다. 설명이 이미 새 것이면 아무것도 안 한다(한 번만 일어남).
fn upgrade_cannon_timing(text: &str) -> Option<String> {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.split(nl).collect();
    let i = (0..lines.len()).find(|&i| i + 4 <= lines.len() && (0..4).all(|j| lines[i + j].trim_end() == OLD_CANNON_TIMING_NOTE[j]))?;
    let (a, b) = (CFG_DEFAULT.find("# A cannon comes every N waves")?, CFG_DEFAULT.find("cannon_every_early =")?);
    let new_note: Vec<&str> = CFG_DEFAULT[a..b].trim_end_matches('\n').split('\n').collect();
    let mid = lines.iter().position(|l| l.trim() == "cannon_mid_min = 15");
    let late = lines.iter().position(|l| l.trim() == "cannon_late_min = 25");
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 8);
    for (k, l) in lines.iter().enumerate() {
        if k == i { out.extend(new_note.iter().map(|s| s.to_string())); }
        if k >= i && k < i + 4 { continue; }
        if let (Some(m), Some(t)) = (mid, late) {
            if k == m { out.push("cannon_mid_min = 5".into()); continue; }
            if k == t { out.push("cannon_late_min = 8".into()); continue; }
        }
        out.push(l.to_string());
    }
    Some(out.join(nl))
}

/// `lanes = all | top,mid,bot` → 비트(1 탑·2 미드·4 봇). 못 읽으면 None(기본값 유지).
fn parse_lanes(v: &str) -> Option<u8> {
    let mut m = 0u8;
    for tok in v.split(|ch: char| ch == ',' || ch == ' ' || ch == '/' || ch == '+').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()) {
        m |= match tok.as_str() {
            "all" | "전부" | "모두" | "3" => 7,
            "top" | "탑" => 1,
            "mid" | "미드" => 2,
            "bot" | "bottom" | "봇" | "바텀" => 4,
            "none" | "0" => 0,
            _ => return None,
        };
    }
    Some(m)
}

fn load_cfg() -> inhib::Cfg {
    let mut c = inhib::Cfg::default();
    let Some(d) = mod_dir() else { return c };
    let dir = format!("{}\\config", d);
    let p = format!("{}\\inhibitor.cfg", dir);
    let mut text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(_) => { let _ = std::fs::create_dir_all(&dir); let _ = std::fs::write(&p, CFG_DEFAULT); CFG_DEFAULT.to_string() }
    };
    // v0.2.1·v0.2.2 cfg — 대포 시각 설명·옛 기본값(15분/25분)을 v0.2.3 것으로(덧붙이기보다 먼저: 파일 전체를 다시 쓰므로)
    if let Some(new) = upgrade_cannon_timing(&text) {
        match std::fs::write(&p, new.as_bytes()) {
            Ok(()) => { log("cfg: 대포 시각 설명·옛 기본값(15/25분)을 v0.2.3 기본(5/8분)으로 바꿈"); text = new; }
            Err(e) => log(&format!("cfg: 대포 시각 갱신 쓰기 실패 {} — 이번엔 파일 값 그대로", e)),
        }
    }
    // 옛 판(v0.1.3 이전)이 만든 cfg 에는 lanes 줄이 없다 — 보이게 덧붙인다(값은 기본 all · 다른 줄은 건드리지 않음)
    if !text.lines().any(|l| l.trim_start().starts_with("lanes")) {
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&p) {
            let _ = f.write_all("\n# Lanes that get an inhibitor: all, or any of top,mid,bot (e.g. lanes = mid).\n# 억제기를 둘 라인: all 또는 top,mid,bot 중 골라서 (예: lanes = mid).\nlanes = all\n".as_bytes());
        }
    }
    // v0.2.1 이전 cfg 에는 대포 미니언 절이 없다 — 기본값 절을 그대로 덧붙여 보이게 한다(다른 줄은 그대로)
    if !text.lines().any(|l| l.trim_start().starts_with("cannon_minion")) {
        if let (Some(a), Some(b)) = (CFG_DEFAULT.find("# ── Cannon minions"), CFG_DEFAULT.find("# ── Diagnostics")) {
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&p) {
                let _ = f.write_all(format!("\n{}", &CFG_DEFAULT[a..b]).as_bytes());
            }
        }
    } else if !text.lines().any(|l| l.trim_start().starts_with("cannon_morgard_range")) {
        // v0.2.1 cfg(대포 절은 있고 모르가드 줄만 없음) — 그 줄과 설명만 덧붙인다
        if let (Some(a), Some(b)) = (CFG_DEFAULT.find("# Extra attack range of a cannon"), CFG_DEFAULT.find("# ── Diagnostics")) {
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&p) {
                let _ = f.write_all(format!("\n{}", &CFG_DEFAULT[a..b]).as_bytes());
            }
        }
    } else if !text.lines().any(|l| l.trim_start().starts_with("cannon_gold")) {
        // v0.2.2·v0.2.3 cfg(모르가드 줄까지 있고 골드 줄만 없음) — 그 줄과 설명만 덧붙인다
        if let (Some(a), Some(b)) = (CFG_DEFAULT.find("# Gold for killing a cannon"), CFG_DEFAULT.find("# ── Diagnostics")) {
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&p) {
                let _ = f.write_all(format!("\n{}", &CFG_DEFAULT[a..b]).as_bytes());
            }
        }
    }
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if k == "lanes" {
            match parse_lanes(v) { Some(m) => c.lanes = m, None => log(&format!("cfg: lanes = '{}' 를 못 읽음 — 기본(all) 유지", v)) }
            continue;
        }
        // 분 단위 문턱은 소수도 받는다(예: 4.5) — 틱 = 분 × 3600(60틱/초)
        if k == "cannon_mid_min" || k == "cannon_late_min" {
            match v.parse::<f64>() {
                Ok(m) if m.is_finite() => {
                    let t = (m.clamp(0.0, 600.0) * 3600.0).round() as u64;
                    if k == "cannon_mid_min" { c.cannon_mid_ticks = t } else { c.cannon_late_ticks = t }
                }
                _ => log(&format!("cfg: {} = '{}' 를 못 읽음 — 기본값 유지", k, v)),
            }
            continue;
        }
        let n: i64 = match v.parse() { Ok(n) => n, Err(_) => continue };
        match k {
            "enabled" => c.enabled = n != 0,
            "respawn_sec" => c.respawn_ticks = (n.max(0) as u64) * 60,
            "position_pct" => c.pos_pct = n.clamp(0, 100) as u64,
            "hp_pct" => c.hp_pct = n.clamp(1, 1000) as u64,
            "lock_twin" => c.lock_twin = n != 0,
            "lol_nexus" => c.lol_nexus = n != 0,
            "super_minion" => c.super_minion = n != 0,
            "super_attack_pct" => c.super_attack_mult = n.clamp(-90, 1000) as i32,
            "super_hp_pct" => c.super_hp_mult = n.clamp(-90, 1000) as i32,
            "super_defence" => c.super_defence = n.clamp(-1000, 10000) as i32,
            "super_magic_resist" => c.super_mr = n.clamp(-1000, 10000) as i32,
            "super_size_pct" => c.super_radius_mult = n.clamp(-50, 200) as i32,
            "super_gap_sec" => c.super_gap_ticks = (n.clamp(1, 600) as u64) * 60,
            "cannon_minion" => c.cannon_minion = n != 0,
            "cannon_every_early" => c.cannon_every[0] = n.clamp(0, 100) as u32,
            "cannon_every_mid" => c.cannon_every[1] = n.clamp(0, 100) as u32,
            "cannon_every_late" => c.cannon_every[2] = n.clamp(0, 100) as u32,
            "cannon_attack_pct" => c.cannon_attack_mult = n.clamp(-90, 1000) as i32,
            "cannon_hp_pct" => c.cannon_hp_mult = n.clamp(-90, 1000) as i32,
            "cannon_defence" => c.cannon_defence = n.clamp(-1000, 10000) as i32,
            "cannon_magic_resist" => c.cannon_mr = n.clamp(-1000, 10000) as i32,
            "cannon_size_pct" => c.cannon_radius_mult = n.clamp(-50, 200) as i32,
            "cannon_morgard_range" => c.cannon_morgard_range = n.clamp(0, 200000) as u64,
            "cannon_gold" => c.cannon_gold = if n < 0 { -1 } else { n.min(100000) },
            "fast_path" => c.fast_path = n != 0,
            "perf_log" => c.perf_log = n != 0,
            "respawn_timer" => c.respawn_timer = n != 0,
            _ => {}
        }
    }
    c
}

// ── detour ───────────────────────────────────────────────────────────────
type FnMobaTick = extern "win64" fn(usize, usize, usize, usize);
type FnTowerUpd = extern "win64" fn(usize, usize, usize, usize, u64, usize);
type FnSpawnMinion = extern "win64" fn(usize, usize, u64, u64, u64, u64, u64, u64) -> usize;
static NEXT_MOBATICK: AtomicUsize = AtomicUsize::new(0);
static NEXT_TOWER: AtomicUsize = AtomicUsize::new(0);
static NEXT_SPAWN: AtomicUsize = AtomicUsize::new(0);
static PANICS: AtomicU64 = AtomicU64::new(0);

extern "win64" fn mobatick_detour(w: usize, ctx: usize, rng: usize, ev: usize) {
    status::MOBA_CALLS.fetch_add(1, Ordering::Relaxed);
    let next = NEXT_MOBATICK.load(Ordering::Acquire);
    if next == 0 { return; }
    let pf = perf::on();
    let t0 = if pf { perf::now() } else { 0 };
    // 생성·재생성은 원본 전(같은 틱 EntityInfo 스캔에 잡히게)
    if catch_unwind(AssertUnwindSafe(|| unsafe { inhib::pre_tick(w, ctx) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
    let t1 = if pf { perf::now() } else { 0 };
    inhib::CUR_W.with(|v| v.set(w));
    unsafe { core::mem::transmute::<usize, FnMobaTick>(next)(w, ctx, rng, ev) };
    inhib::CUR_W.with(|v| v.set(0));
    let t2 = if pf { perf::now() } else { 0 };
    if catch_unwind(AssertUnwindSafe(|| unsafe { inhib::post_tick(w, ctx) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
    if pf {
        let t3 = perf::now();
        perf::T_PRE.fetch_add(t1.wrapping_sub(t0), Ordering::Relaxed);
        perf::T_ORIG.fetch_add(t2.wrapping_sub(t1), Ordering::Relaxed);
        perf::T_POST.fetch_add(t3.wrapping_sub(t2), Ordering::Relaxed);
        perf::N_MOBA.fetch_add(1, Ordering::Relaxed);
    }
}
extern "win64" fn tower_detour(w: usize, vt: usize, rng: usize, ctx: usize, id: u64, ev: usize) {
    status::TOWER_CALLS.fetch_add(1, Ordering::Relaxed);
    let pf = perf::on();
    let t0 = if pf { perf::now() } else { 0 };
    let skip = catch_unwind(AssertUnwindSafe(|| unsafe { inhib::tower_should_skip(w, vt, ctx, id) })).unwrap_or(false);
    if pf { perf::T_TOWER.fetch_add(perf::now().wrapping_sub(t0), Ordering::Relaxed); perf::N_TOWER.fetch_add(1, Ordering::Relaxed); }
    if skip { return; }
    let next = NEXT_TOWER.load(Ordering::Acquire);
    if next == 0 { return; }
    unsafe { core::mem::transmute::<usize, FnTowerUpd>(next)(w, vt, rng, ctx, id, ev) }
}
extern "win64" fn spawn_detour(out: usize, setting: usize, tut: u64, tick: u64, team: u64, line: u64, buffed: u64, melee: u64) -> usize {
    status::SPAWN_CALLS.fetch_add(1, Ordering::Relaxed);
    let next = NEXT_SPAWN.load(Ordering::Acquire);
    if next == 0 { return 0; }
    let r = unsafe { core::mem::transmute::<usize, FnSpawnMinion>(next)(out, setting, tut, tick, team, line, buffed, melee) };
    if catch_unwind(AssertUnwindSafe(|| unsafe { inhib::after_spawn_minion(out, tick) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
    r
}

fn prologue16(tail: &[u8; 4]) -> [u8; 16] {
    let mut p = [0u8; 16];
    p[..12].copy_from_slice(&PRO_PUSH8);
    p[12..].copy_from_slice(tail);
    p
}
/// 진입부 16B 를 검증하고 앞 12B(push×8)만 옮긴다.
unsafe fn install_one(name: &'static str, rva: usize, tail: &[u8; 4], detour: usize, next: &AtomicUsize) -> bool {
    let full = prologue16(tail);
    // 깨끗하면 16B 전부 일치해야(버전 검증) — 옮기는 건 12B
    let st = hook::entry_state(rva, &full);
    if let hook::Entry::Mismatch(cur) = st {
        log(&format!("HOOK {} SKIP: prologue mismatch rva={:#x} found={:02x?}", name, rva, cur));
        let (d, owner) = status::describe_entry(hook::exe_base() + rva);
        status::hook(name, rva, 0, format!("SKIP: entry already patched - {} | owner: {}", d, owner));
        return false;
    }
    match hook::install(rva, &PRO_PUSH8, detour) {
        Ok((n, mode)) => {
            next.store(n, Ordering::Release);
            log(&format!("HOOK {} OK rva={:#x} mode={}", name, rva, mode));
            let how = if mode == "clean" { "OK clean".to_string() } else { format!("OK chained after {}", status::owner_of_target(n)) };
            status::hook(name, rva, detour, how);
            true
        }
        Err(e) => { log(&format!("HOOK {} FAIL: {}", name, e)); status::hook(name, rva, 0, format!("FAIL: {}", e)); false }
    }
}

// MOBATICK 은 serpen 이 먼저 직접(체인 비인식) 설치하므로 늦게·외부훅 대기 뒤 1회 설치.
static MOBA_INSTALLED: AtomicBool = AtomicBool::new(false);
static MOBA_WAIT: AtomicU64 = AtomicU64::new(0);
const MOBA_WAIT_LIMIT: u64 = 600;
fn mobatick_install_tick() {
    if MOBA_INSTALLED.load(Ordering::Relaxed) { return; }
    let w = MOBA_WAIT.fetch_add(1, Ordering::Relaxed);
    let full = prologue16(&PRO_MOBATICK_TAIL);
    let st = unsafe { hook::entry_state(RVA_MOBATICK, &full) };
    let serpen_loaded = serpen_loaded();
    let go = match st {
        hook::Entry::Foreign(_) => true,
        hook::Entry::Clean => !serpen_loaded || w >= MOBA_WAIT_LIMIT,
        hook::Entry::Mismatch(_) => true, // install_one 이 로그 남기고 포기
    };
    if !go { return; }
    MOBA_INSTALLED.store(true, Ordering::Relaxed);
    let ok = unsafe { install_one("MOBATICK", RVA_MOBATICK, &PRO_MOBATICK_TAIL, mobatick_detour as *const () as usize, &NEXT_MOBATICK) };
    log(&format!("MOBATICK install after {} frames (serpen dll {}) = {}", w, if serpen_loaded { "loaded" } else { "absent" }, ok));
}

fn serpen_loaded() -> bool {
    let n: Vec<u16> = "tfm2_elemental_serpen.dll\0".encode_utf16().collect();
    unsafe { GetModuleHandleW(n.as_ptr()) != 0 }
}

static SETUP: AtomicBool = AtomicBool::new(false);
fn setup() {
    if SETUP.swap(true, Ordering::Relaxed) { return; }
    mem::seh_install();
    let c = load_cfg();
    let _ = inhib::CFG.set(c);
    if c.perf_log { perf::start(); }
    log(&format!("init v{} cfg={:?}", VERSION, c));
    let base = hook::exe_base();
    inhib::FN_CLONE.store(base + RVA_ENTITY_CLONE, Ordering::Relaxed);
    inhib::FN_ADD_ENTITY.store(base + RVA_ADD_ENTITY, Ordering::Relaxed);
    inhib::FN_ADD_BUFF.store(base + RVA_ADD_BUFF, Ordering::Relaxed);
    inhib::FN_RECALC.store(base + RVA_RECALC, Ordering::Relaxed);
    inhib::VT_MOBA_A.store(base + RVA_VT_MOBA_A, Ordering::Relaxed);
    if !c.enabled { log("disabled by cfg"); MOBA_INSTALLED.store(true, Ordering::Relaxed); status::write_now(0); return; }
    unsafe {
        install_one("TOWER_UPDATE", RVA_TOWER_UPDATE, &PRO_TOWER_TAIL, tower_detour as *const () as usize, &NEXT_TOWER);
        install_one("SPAWN_MINION", RVA_SPAWN_MINION, &PRO_SPAWN_TAIL, spawn_detour as *const () as usize, &NEXT_SPAWN);
        ai::install(c);
        // v0.2.2 모르가드 대포: 미니언 공격 관문(80000) 늘리기 — 대포가 사거리 가산을 받아도 이 관문이 막는다(RE 2026-12-04 §5)
        inhib::patch_range_gate(&c);
        // v0.2.0 부활 타이머: 바닐라 미니맵 렌더 덩어리 진입 훅(뷰 스레드 · 읽기만) — 진입 16B = push×8 + sub rsp,0xC58
        if c.respawn_timer {
            install_one("MINIMAP", timer::RVA_MINIMAP, &[0x48, 0x81, 0xec, 0x58], timer::minimap_detour as *const () as usize, &timer::NEXT);
        } else {
            status::hook("MINIMAP", timer::RVA_MINIMAP, 0, "OFF (respawn_timer = 0)".into());
        }
    }
    if let Some(d) = mod_dir() { view::check_assets(&d); }
    // v0.1.8: 로드되자마자 한 번(post_update 가 안 불려도 「dll 이 올라왔다」는 증거가 남게)
    status::write_now(0);
}

struct Ext;
static FRAME: AtomicU64 = AtomicU64::new(0);
impl StableExtension for Ext {
    fn on_init(&self, _ctx: &mut StableClient<'_>) { let _ = catch_unwind(setup); }
    fn post_render(&self, ctx: &mut StableClient<'_>) {
        if !inhib::cfg().respawn_timer || timer::NEXT.load(Ordering::Relaxed) == 0 { return; }
        let _ = catch_unwind(AssertUnwindSafe(|| timer::post_render(ctx)));
    }
    fn post_update(&self, _ctx: &mut StableClient<'_>, _dt: u64) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            setup();
            let f = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
            if f >= 5 { mobatick_install_tick(); view::install_tick(serpen_loaded()); }
            status::tick(f);
            if LOG_ENABLED && f % 1800 == 0 {
                use inhib::*;
                let r = Ordering::Relaxed;
                log(&format!("stats worlds={} adopt={} created={} respawn={} super={} skip_atk={} lockw={} ticks={} err={} panics={} seh={} | {}",
                    N_WORLDS.load(r), N_ADOPT.load(r), N_CREATED.load(r), N_RESPAWN.load(r), N_SUPER.load(r), N_SKIP_ATK.load(r),
                    N_LOCKW.load(r), N_TICKS.load(r), N_ERR.load(r), PANICS.load(r), mem::SEH_FAULTS.load(r), ai::stats()));
                log(&format!("cannon={} morgard on={} off={} gate={}/{} tower_radius={} | view swap inhib={} super={} cannon={} | fast={} post run={} skip={} list_fallback={}",
                    inhib::N_CANNON.load(r), N_MORGARD_ON.load(r), N_MORGARD_OFF.load(r), GATE_STATE.load(r), GATE_VALUE.load(r), TOWER_RADIUS.load(r) as i64,
                    view::N_SWAP_INHIB.load(r), view::N_SWAP_SUPER.load(r), view::N_SWAP_CANNON.load(r), cfg_fast(), N_POST_RUN.load(r), N_POST_SKIP.load(r), N_LIST_FALLBACK.load(r)));
                log(&perf::report());
            }
        }));
    }
}

fn init(host: &StableHost) -> StableMod {
    host.log(LogLevel::Info, &format!("{} v{}", MOD_ID, VERSION));
    // 게임 log.log 는 Info 줄을 남기지 않는다(메인 PC 실측: serpen·level_cap Info 줄 0) → 로드 증거용으로 Warn 한 줄
    host.log(LogLevel::Warn, &format!("{} v{} loaded (status file: mods\\{}\\inhibitor_status.txt)", MOD_ID, VERSION, MOD_ID));
    let _ = catch_unwind(setup);
    let mut d = StableMod::new(MOD_ID);
    d.set_extension(Ext);
    d
}
declare_stable_mod!(init);
fn cfg_fast() -> bool { inhib::cfg().fast_path }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lanes_parse() {
        assert_eq!(parse_lanes("all"), Some(7));
        assert_eq!(parse_lanes("mid"), Some(2));
        assert_eq!(parse_lanes("top,bot"), Some(5));
        assert_eq!(parse_lanes("Top, Mid"), Some(3));
        assert_eq!(parse_lanes("미드"), Some(2));
        assert_eq!(parse_lanes("none"), Some(0));
        assert_eq!(parse_lanes("middle"), None);
    }
    #[test]
    fn default_cfg_text_parses_to_defaults() {
        // CFG_DEFAULT 의 모든 키=값이 기본 Cfg 와 같은 값으로 읽히는지(문서와 코드 기본값 어긋남 방지)
        let mut c = inhib::Cfg { lanes: 0, respawn_ticks: 1, hp_pct: 1, super_attack_mult: 0, super_hp_mult: 0, ..inhib::Cfg::default() };
        for line in CFG_DEFAULT.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "lanes" => c.lanes = parse_lanes(v).unwrap(),
                "respawn_sec" => c.respawn_ticks = v.parse::<u64>().unwrap() * 60,
                "hp_pct" => c.hp_pct = v.parse().unwrap(),
                "super_attack_pct" => c.super_attack_mult = v.parse().unwrap(),
                "super_hp_pct" => c.super_hp_mult = v.parse().unwrap(),
                "cannon_every_early" => c.cannon_every[0] = v.parse().unwrap(),
                "cannon_every_mid" => c.cannon_every[1] = v.parse().unwrap(),
                "cannon_every_late" => c.cannon_every[2] = v.parse().unwrap(),
                "cannon_mid_min" => c.cannon_mid_ticks = (v.parse::<f64>().unwrap() * 3600.0).round() as u64,
                "cannon_late_min" => c.cannon_late_ticks = (v.parse::<f64>().unwrap() * 3600.0).round() as u64,
                "cannon_attack_pct" => c.cannon_attack_mult = v.parse().unwrap(),
                "cannon_hp_pct" => c.cannon_hp_mult = v.parse().unwrap(),
                "cannon_defence" => c.cannon_defence = v.parse().unwrap(),
                "cannon_magic_resist" => c.cannon_mr = v.parse().unwrap(),
                "cannon_size_pct" => c.cannon_radius_mult = v.parse().unwrap(),
                "cannon_morgard_range" => c.cannon_morgard_range = v.parse().unwrap(),
                "cannon_gold" => c.cannon_gold = v.parse().unwrap(),
                _ => {}
            }
        }
        let d = inhib::Cfg::default();
        assert_eq!(c.cannon_gold, d.cannon_gold);
        assert_eq!((c.lanes, c.respawn_ticks, c.hp_pct, c.super_attack_mult, c.super_hp_mult),
                   (d.lanes, d.respawn_ticks, d.hp_pct, d.super_attack_mult, d.super_hp_mult));
        assert_eq!((c.cannon_every, c.cannon_mid_ticks, c.cannon_late_ticks, c.cannon_attack_mult, c.cannon_hp_mult, c.cannon_defence, c.cannon_mr, c.cannon_radius_mult),
                   (d.cannon_every, d.cannon_mid_ticks, d.cannon_late_ticks, d.cannon_attack_mult, d.cannon_hp_mult, d.cannon_defence, d.cannon_mr, d.cannon_radius_mult));
        assert_eq!(c.cannon_morgard_range, d.cannon_morgard_range);
    }
    #[test]
    fn morgard_cannon_outranges_towers() {
        // 포탑이 대포를 치는 거리 = 75000 + 대포 반지름(+ 포탑 반지름) · 대포가 포탑을 치는 거리 = 35000 + 가산 + 대포 반지름(+ 포탑 반지름)
        let c = inhib::Cfg::default();
        let r_cannon = 10000 * (100 + c.cannon_radius_mult as u64) / 100;
        let tower_reach = 75000 + r_cannon;
        let cannon_reach = 35000 + c.cannon_morgard_range + r_cannon;
        assert!(cannon_reach >= tower_reach + 10000, "여유 1만 이상");
        // 관문은 대포가 실제로 쏘는 거리(포탑 반지름 35000 까지)를 막지 않아야 한다 — 바닐라 원거리 미니언과 같은 여유
        assert!(inhib::gate_for(&c) >= cannon_reach + 35000);
        assert_eq!(inhib::gate_for(&inhib::Cfg { cannon_morgard_range: 0, cannon_radius_mult: 0, ..c }), 80000);
    }
    #[test]
    fn old_cfg_gets_the_morgard_line() {
        let (a, b) = (CFG_DEFAULT.find("# Extra attack range of a cannon").unwrap(), CFG_DEFAULT.find("# ── Diagnostics").unwrap());
        assert!(a < b && CFG_DEFAULT[a..b].contains("cannon_morgard_range = 50000") && !CFG_DEFAULT[a..b].contains("cannon_minion ="));
        // v0.2.1 cfg 에 덧붙는 모르가드 절에는 골드 줄도 들어 있다(골드 줄 덧붙이기가 따로 또 일어나지 않게)
        assert!(CFG_DEFAULT[a..b].contains("cannon_gold = -1"));
    }
    #[test]
    fn old_cfg_gets_the_gold_line() {
        let (a, b) = (CFG_DEFAULT.find("# Gold for killing a cannon").unwrap(), CFG_DEFAULT.find("# ── Diagnostics").unwrap());
        let block = &CFG_DEFAULT[a..b];
        assert!(block.contains("cannon_gold = -1") && !block.contains("cannon_morgard_range") && !block.contains("cannon_minion ="));
        // 줄 앞이 같은 다른 키가 없어야 「cannon_gold 줄이 있나」 검사가 맞다
        assert_eq!(CFG_DEFAULT.lines().filter(|l| l.trim_start().starts_with("cannon_gold")).count(), 1);
    }
    #[test]
    fn cannon_waves_follow_lol() {
        let c = inhib::Cfg::default();
        let early: Vec<u32> = (1..=10).filter(|&n| inhib::cannon_wave(&c, n, 60)).collect();
        assert_eq!(early, vec![3, 6, 9]);
        let mid: Vec<u32> = (1..=6).filter(|&n| inhib::cannon_wave(&c, n, 6 * 3600)).collect();
        assert_eq!(mid, vec![2, 4, 6]);
        assert!((1..=5).all(|n| inhib::cannon_wave(&c, n, 9 * 3600)));
        // 기본 문턱 = 5분·8분(경기 시계 · 60틱/초)
        assert_eq!((c.cannon_mid_ticks, c.cannon_late_ticks), (5 * 3600, 8 * 3600));
        assert!(!inhib::cannon_wave(&c, 1, 5 * 3600 - 1) && !inhib::cannon_wave(&c, 2, 5 * 3600 - 1));
        assert!(inhib::cannon_wave(&c, 2, 5 * 3600));
        assert!(inhib::cannon_wave(&c, 1, 8 * 3600));
        let off = inhib::Cfg { cannon_every: [0, 0, 0], ..c };
        assert!(!(1..=10).any(|n| inhib::cannon_wave(&off, n, 60)));
    }
    #[test]
    fn old_cfg_gets_the_cannon_block() {
        let (a, b) = (CFG_DEFAULT.find("# ── Cannon minions").unwrap(), CFG_DEFAULT.find("# ── Diagnostics").unwrap());
        assert!(a < b && CFG_DEFAULT[a..b].contains("cannon_minion = 1"));
    }
    fn old_022_cfg(nl: &str, mid: &str, late: &str) -> String {
        let mut v: Vec<String> = vec!["enabled = 1".into(), "cannon_minion = 1".into()];
        v.extend(OLD_CANNON_TIMING_NOTE.iter().map(|s| s.to_string()));
        v.extend(["cannon_every_early = 3", "cannon_every_mid = 2", "cannon_every_late = 1"].iter().map(|s| s.to_string()));
        v.push(format!("cannon_mid_min = {}", mid));
        v.push(format!("cannon_late_min = {}", late));
        v.push("cannon_morgard_range = 50000".into());
        v.join(nl) + nl
    }
    #[test]
    fn old_cannon_timing_is_upgraded_once() {
        for nl in ["\n", "\r\n"] {
            let up = upgrade_cannon_timing(&old_022_cfg(nl, "15", "25")).expect("옛 기본 cfg 는 바뀌어야");
            assert!(up.contains(&format!("cannon_mid_min = 5{}", nl)) && up.contains(&format!("cannon_late_min = 8{}", nl)));
            assert!(up.contains("Minutes may have decimals") && up.contains("분은 소수도 된다"));
            assert!(!up.contains("LoL = every 3rd wave") && up.contains("cannon_morgard_range = 50000"));
            assert!(nl == "\n" || !up.replace("\r\n", "").contains('\n'), "줄바꿈 섞이지 않음");
            assert!(upgrade_cannon_timing(&up).is_none(), "두 번째엔 아무것도 안 함");
            // 바뀐 설명의 정본 블록이 CFG_DEFAULT 와 같은지
            let (a, b) = (CFG_DEFAULT.find("# A cannon comes every N waves").unwrap(), CFG_DEFAULT.find("cannon_late_min = 8").unwrap());
            assert!(up.replace("\r\n", "\n").contains(&CFG_DEFAULT[a..b]));
        }
        // 값을 손댄 사람 — 설명만 바뀌고 값은 그대로
        let up = upgrade_cannon_timing(&old_022_cfg("\n", "12", "25")).unwrap();
        assert!(up.contains("cannon_mid_min = 12\n") && up.contains("cannon_late_min = 25\n"));
        // 새 cfg 는 건드리지 않음
        assert!(upgrade_cannon_timing(CFG_DEFAULT).is_none());
    }
}
