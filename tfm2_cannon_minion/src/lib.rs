//! tfm2_cannon_minion — 롤식 대포(공성) 미니언 (게임 0.8.0b · stable 껍데기 + exe RE 네이티브 훅).
//! 일부 미니언 웨이브에 원거리 미니언을 복제한 대포 미니언이 1마리 더 나온다(전용 그림 · 공격·체력·방어 강화 ·
//! 모르가드 버프 때 사거리 가산 · 처치 골드 설정). tfm2_inhibitor v0.2.4 에서 떼어 낸 모드(2026-12-05).
//! 설계·RE = F:\claude\tfm2\mods_report\tfm2_cannon_minion\ (RVA 근거는 tfm2_inhibitor RE 를 가리킨다).
//! 안전: 모든 detour 본문 catch_unwind · 메모리는 VEH 보호 읽기/쓰기 · 프롤로그 검증 · 외부 훅 체인(serpen·억제기 모드와 공유).
#![allow(dead_code)]
use mod_api_stable::{declare_stable_mod, LogLevel, StableClient, StableExtension, StableHost, StableMod};
use std::io::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

mod cannon;
mod game;
mod hook;
mod mem;
mod status;
mod view;
#[path = "../../common/log_dir.rs"]
mod log_dir;

use game::*;

pub const MOD_ID: &str = "tfm2_cannon_minion";
pub const VERSION: &str = "0.1.0";
/// 진단 로그(설치 결과·양보·모르가드 변경). ⚠배포 전 /deploy 디버그 OFF 점검 대상 — 릴리스 = false.
pub const LOG_ENABLED: bool = false;
const LOG_LINE_CAP: u64 = 20000;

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
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}\\cannon_minion.log", dir)) {
            let _ = writeln!(f, "[{}] {}", ts(), msg);
        }
    }
}

// ── 설정 파일 ─────────────────────────────────────────────────────────────
// 키 이름은 tfm2_inhibitor v0.2.4 cfg 의 대포 키와 같다(처음 만들 때 그 값을 가져온다 — import_from_inhibitor).
const CFG_DEFAULT: &str = "# tfm2_cannon_minion settings (key = value). Restart the game after editing.\n\
# tfm2_cannon_minion 설정 (키 = 값). 고친 뒤 게임을 다시 켜야 적용된다.\n\
# Delete this file to get the defaults back (the mod writes a new one on the next start).\n\
# 이 파일을 지우면 다음 실행 때 기본값으로 다시 만들어진다.\n\
\n\
# Whole mod on/off. 0 = no cannon minions (vanilla matches).\n\
# 모드 전체 켜기/끄기. 0 = 대포 미니언 없음(원래 게임과 같음).\n\
enabled = 1\n\
\n\
# ── How often / 얼마나 자주 ──\n\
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
\n\
# ── Strength / 강함 ──\n\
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
\n\
# ── Gold / 골드 ──\n\
# Gold for killing a cannon minion, as an exact amount (only the champion who lands the last hit gets it).\n\
#   -1 = same as a ranged minion: the game gives 20, +4 every 30 seconds from 1:00, up to 50 at 4:30.\n\
#   0 or more = that much, then the game applies its usual position rule (e.g. a support gets 85%).\n\
# 대포 미니언 처치 골드(정확한 값 · 막타 친 챔피언 1명만 받는다).\n\
#   -1 = 원거리 미니언과 같음: 게임 값 20, 1:00 부터 30초마다 +4, 4:30 에 최대 50.\n\
#   0 이상 = 그 값. 그 뒤 게임의 포지션 규칙은 그대로 적용된다(예: 서포터는 85%).\n\
cannon_gold = -1\n\
\n\
# ── With the inhibitor mod / 억제기 모드와 함께 ──\n\
# 1 = when the Inhibitors mod (tfm2_inhibitor v0.3.0 or later) sends a super minion with a wave,\n\
#   that wave gets no cannon in that lane (LoL rule: the super minion takes the cannon's place). 0 = always add the cannon.\n\
#   Without the inhibitor mod this does nothing.\n\
# 1 = 억제기 모드(tfm2_inhibitor v0.3.0 이상)가 웨이브에 슈퍼미니언을 보내면 그 라인 그 웨이브엔 대포를 넣지 않는다\n\
#   (롤 규칙: 슈퍼미니언이 대포 자리를 대신한다). 0 = 대포를 늘 넣음. 억제기 모드가 없으면 아무 일도 안 한다.\n\
yield_to_super = 1\n";

/// 키 → 값 적용. 못 읽으면 false(기본값 유지).
fn apply_kv(c: &mut cannon::Cfg, k: &str, v: &str) -> bool {
    // 분 단위 문턱은 소수도 받는다(예: 4.5) — 틱 = 분 × 3600(60틱/초)
    if k == "cannon_mid_min" || k == "cannon_late_min" {
        return match v.parse::<f64>() {
            Ok(m) if m.is_finite() => {
                let t = (m.clamp(0.0, 600.0) * 3600.0).round() as u64;
                if k == "cannon_mid_min" { c.mid_ticks = t } else { c.late_ticks = t }
                true
            }
            _ => false,
        };
    }
    let Ok(n) = v.parse::<i64>() else { return false };
    match k {
        "enabled" => c.enabled = n != 0,
        "cannon_every_early" => c.every[0] = n.clamp(0, 100) as u32,
        "cannon_every_mid" => c.every[1] = n.clamp(0, 100) as u32,
        "cannon_every_late" => c.every[2] = n.clamp(0, 100) as u32,
        "cannon_attack_pct" => c.attack_mult = n.clamp(-90, 1000) as i32,
        "cannon_hp_pct" => c.hp_mult = n.clamp(-90, 1000) as i32,
        "cannon_defence" => c.defence = n.clamp(-1000, 10000) as i32,
        "cannon_magic_resist" => c.mr = n.clamp(-1000, 10000) as i32,
        "cannon_size_pct" => c.radius_mult = n.clamp(-50, 200) as i32,
        "cannon_morgard_range" => c.morgard_range = n.clamp(0, 200000) as u64,
        "cannon_gold" => c.gold = if n < 0 { -1 } else { n.min(100000) },
        "yield_to_super" => c.yield_to_super = n != 0,
        _ => return false,
    }
    true
}

fn parse_cfg(text: &str) -> cannon::Cfg {
    let mut c = cannon::Cfg::default();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if !apply_kv(&mut c, k, v) && !k.is_empty() { log(&format!("cfg: {} = '{}' 를 못 읽음 — 기본값 유지", k, v)); }
    }
    c
}

/// 억제기 모드 v0.2.1~v0.2.4 cfg 에서 옮겨 올 키(같은 이름 · 같은 뜻)
const IMPORT_KEYS: [&str; 12] = ["cannon_every_early", "cannon_every_mid", "cannon_every_late", "cannon_mid_min", "cannon_late_min",
    "cannon_attack_pct", "cannon_hp_pct", "cannon_defence", "cannon_magic_resist", "cannon_size_pct", "cannon_morgard_range", "cannon_gold"];

/// 새 cfg 를 만들 때 1회: 억제기 모드 cfg 에 대포 값이 있으면 기본 텍스트의 그 줄 값을 바꿔 넣는다(설명 줄은 그대로).
/// 읽을 수 있는 값만 옮긴다. 반환 = (새 텍스트, 옮긴 키 수).
fn import_from_inhibitor(default: &str, inhib: &str) -> (String, usize) {
    let mut vals: Vec<(&str, String)> = Vec::new();
    for line in inhib.trim_start_matches('\u{feff}').lines() {
        let l = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = l.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let Some(&key) = IMPORT_KEYS.iter().find(|&&x| x == k) else { continue };
        if !apply_kv(&mut cannon::Cfg::default(), key, v) { continue; }
        vals.retain(|(x, _)| *x != key);
        vals.push((key, v.to_string()));
    }
    let mut n = 0;
    let out: Vec<String> = default.split('\n').map(|l| {
        if let Some((k, _)) = l.split_once('=') {
            if !l.trim_start().starts_with('#') {
                if let Some((key, v)) = vals.iter().find(|(x, _)| *x == k.trim()) {
                    n += 1;
                    return format!("{} = {}", key, v);
                }
            }
        }
        l.to_string()
    }).collect();
    (out.join("\n"), n)
}

fn load_cfg() -> cannon::Cfg {
    let Some(d) = mod_dir() else { return cannon::Cfg::default() };
    let dir = format!("{}\\config", d);
    let p = format!("{}\\cannon_minion.cfg", dir);
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(_) => {
            // 처음: 같은 mods 폴더에 억제기 모드 cfg 가 있으면 그 대포 값을 가져온다(그 파일은 건드리지 않음)
            let mut t = CFG_DEFAULT.to_string();
            let sib = std::path::Path::new(&d).parent().map(|m| m.join("tfm2_inhibitor").join("config").join("inhibitor.cfg"));
            if let Some(Ok(it)) = sib.map(std::fs::read_to_string) {
                let (nt, n) = import_from_inhibitor(CFG_DEFAULT, &it);
                if n > 0 { t = nt; log(&format!("cfg: 억제기 모드 cfg 에서 대포 값 {}개를 가져옴", n)); }
            }
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&p, t.as_bytes());
            t
        }
    };
    parse_cfg(&text)
}

// ── detour ───────────────────────────────────────────────────────────────
type FnMobaTick = extern "win64" fn(usize, usize, usize, usize);
type FnSpawnMinion = extern "win64" fn(usize, usize, u64, u64, u64, u64, u64, u64) -> usize;
static NEXT_MOBATICK: AtomicUsize = AtomicUsize::new(0);
static NEXT_SPAWN: AtomicUsize = AtomicUsize::new(0);
static PANICS: AtomicU64 = AtomicU64::new(0);

extern "win64" fn mobatick_detour(w: usize, ctx: usize, rng: usize, ev: usize) {
    status::MOBA_CALLS.fetch_add(1, Ordering::Relaxed);
    let next = NEXT_MOBATICK.load(Ordering::Acquire);
    if next == 0 { return; }
    // 대포 삽입은 원본 전(같은 틱 EntityInfo 스캔에 잡히게)
    if catch_unwind(AssertUnwindSafe(|| unsafe { cannon::pre_tick(w, ctx) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
    cannon::CUR_W.with(|v| v.set(w));
    unsafe { core::mem::transmute::<usize, FnMobaTick>(next)(w, ctx, rng, ev) };
    cannon::CUR_W.with(|v| v.set(0));
    if catch_unwind(AssertUnwindSafe(|| unsafe { cannon::post_tick(w, ctx) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
}
extern "win64" fn spawn_detour(out: usize, setting: usize, tut: u64, tick: u64, team: u64, line: u64, buffed: u64, melee: u64) -> usize {
    status::SPAWN_CALLS.fetch_add(1, Ordering::Relaxed);
    let next = NEXT_SPAWN.load(Ordering::Acquire);
    if next == 0 { return 0; }
    let r = unsafe { core::mem::transmute::<usize, FnSpawnMinion>(next)(out, setting, tut, tick, team, line, buffed, melee) };
    if catch_unwind(AssertUnwindSafe(|| unsafe { cannon::after_spawn_minion(out, tick) })).is_err() { PANICS.fetch_add(1, Ordering::Relaxed); }
    r
}

fn prologue16(tail: &[u8; 4]) -> [u8; 16] {
    let mut p = [0u8; 16];
    p[..12].copy_from_slice(&PRO_PUSH8);
    p[12..].copy_from_slice(tail);
    p
}
/// 진입부 16B 를 검증하고 앞 12B(push×8)만 옮긴다. 외부 훅(다른 모드)이 있으면 그 뒤에 체인.
unsafe fn install_one(name: &'static str, rva: usize, tail: &[u8; 4], detour: usize, next: &AtomicUsize) -> bool {
    let full = prologue16(tail);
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
    let serpen = dll_loaded("tfm2_elemental_serpen.dll");
    let go = match st {
        hook::Entry::Foreign(_) => true,
        hook::Entry::Clean => !serpen || w >= MOBA_WAIT_LIMIT,
        hook::Entry::Mismatch(_) => true, // install_one 이 기록하고 포기
    };
    if !go { return; }
    MOBA_INSTALLED.store(true, Ordering::Relaxed);
    let ok = unsafe { install_one("MOBATICK", RVA_MOBATICK, &PRO_MOBATICK_TAIL, mobatick_detour as *const () as usize, &NEXT_MOBATICK) };
    log(&format!("MOBATICK install after {} frames (serpen dll {}) = {}", w, if serpen { "loaded" } else { "absent" }, ok));
}

fn dll_loaded(name: &str) -> bool {
    let n: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { GetModuleHandleW(n.as_ptr()) != 0 }
}

static SETUP: AtomicBool = AtomicBool::new(false);
fn setup() {
    if SETUP.swap(true, Ordering::Relaxed) { return; }
    mem::seh_install();
    let c = load_cfg();
    let _ = cannon::CFG.set(c);
    log(&format!("init v{} cfg={:?}", VERSION, c));
    let base = hook::exe_base();
    cannon::FN_CLONE.store(base + RVA_ENTITY_CLONE, Ordering::Relaxed);
    cannon::FN_ADD_ENTITY.store(base + RVA_ADD_ENTITY, Ordering::Relaxed);
    cannon::FN_ADD_BUFF.store(base + RVA_ADD_BUFF, Ordering::Relaxed);
    if !c.enabled { log("disabled by cfg"); MOBA_INSTALLED.store(true, Ordering::Relaxed); status::write_now(0); return; }
    unsafe {
        install_one("SPAWN_MINION", RVA_SPAWN_MINION, &PRO_SPAWN_TAIL, spawn_detour as *const () as usize, &NEXT_SPAWN);
        // 모르가드 대포: 미니언 공격 관문(80000) 늘리기 — 대포가 사거리 가산을 받아도 이 관문이 막는다(억제기 RE 2026-12-04 §5)
        cannon::patch_range_gate(&c);
    }
    if let Some(d) = mod_dir() { view::check_assets(&d); }
    status::write_now(0);
}

struct Ext;
static FRAME: AtomicU64 = AtomicU64::new(0);
impl StableExtension for Ext {
    fn on_init(&self, _ctx: &mut StableClient<'_>) { let _ = catch_unwind(setup); }
    fn post_update(&self, _ctx: &mut StableClient<'_>, _dt: u64) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            setup();
            let f = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
            if f >= 5 {
                // 억제기 모드 로드 여부(슈퍼미니언 양보) — 다른 dll 이 다 올라온 뒤에 본다. 첫 경기 전(5프레임)에 고정.
                if f == 5 { cannon::INHIB_LOADED.store(dll_loaded("tfm2_inhibitor.dll"), Ordering::Relaxed); }
                mobatick_install_tick();
                view::install_tick(dll_loaded("tfm2_elemental_serpen.dll"));
            }
            status::tick(f);
            if LOG_ENABLED && f % 1800 == 0 {
                use cannon::*;
                let r = Ordering::Relaxed;
                log(&format!("stats worlds={} waves={} cannon={} yield={} err={} panics={} seh={} morgard on={} off={} gate={}/{} swap={}",
                    N_WORLDS.load(r), N_WAVES.load(r), N_CANNON.load(r), N_YIELD.load(r), N_ERR.load(r), PANICS.load(r),
                    mem::SEH_FAULTS.load(r), N_MORGARD_ON.load(r), N_MORGARD_OFF.load(r), GATE_STATE.load(r), GATE_VALUE.load(r),
                    view::N_SWAP_CANNON.load(r)));
            }
        }));
    }
}

fn init(host: &StableHost) -> StableMod {
    host.log(LogLevel::Info, &format!("{} v{}", MOD_ID, VERSION));
    host.log(LogLevel::Warn, &format!("{} v{} loaded (status file: mods\\{}\\cannon_minion_status.txt)", MOD_ID, VERSION, MOD_ID));
    let _ = catch_unwind(setup);
    let mut d = StableMod::new(MOD_ID);
    d.set_extension(Ext);
    d
}
declare_stable_mod!(init);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_cfg_text_parses_to_defaults() {
        // CFG_DEFAULT 의 모든 키가 읽히고 기본 Cfg 와 같은 값인지(문서와 코드 기본값 어긋남 방지)
        let mut keys = 0;
        for line in CFG_DEFAULT.lines() {
            let l = line.split('#').next().unwrap_or("").trim();
            let Some((k, v)) = l.split_once('=') else { continue };
            assert!(apply_kv(&mut cannon::Cfg::default(), k.trim(), v.trim()), "못 읽는 키 {}", k);
            keys += 1;
        }
        assert_eq!(keys, 14);
        let (c, d) = (parse_cfg(CFG_DEFAULT), cannon::Cfg::default());
        assert_eq!(format!("{:?}", c), format!("{:?}", d));
    }
    #[test]
    fn cannon_waves_follow_lol() {
        let c = cannon::Cfg::default();
        let early: Vec<u32> = (1..=10).filter(|&n| cannon::cannon_wave(&c, n, 60)).collect();
        assert_eq!(early, vec![3, 6, 9]);
        let mid: Vec<u32> = (1..=6).filter(|&n| cannon::cannon_wave(&c, n, 6 * 3600)).collect();
        assert_eq!(mid, vec![2, 4, 6]);
        assert!((1..=5).all(|n| cannon::cannon_wave(&c, n, 9 * 3600)));
        assert_eq!((c.mid_ticks, c.late_ticks), (5 * 3600, 8 * 3600));
        assert!(!cannon::cannon_wave(&c, 1, 5 * 3600 - 1) && cannon::cannon_wave(&c, 2, 5 * 3600) && cannon::cannon_wave(&c, 1, 8 * 3600));
        let off = cannon::Cfg { every: [0, 0, 0], ..c };
        assert!(!(1..=10).any(|n| cannon::cannon_wave(&off, n, 60)));
    }
    #[test]
    fn morgard_cannon_outranges_towers() {
        let c = cannon::Cfg::default();
        let r_cannon = 10000 * (100 + c.radius_mult as u64) / 100;
        let tower_reach = 75000 + r_cannon;
        let cannon_reach = 35000 + c.morgard_range + r_cannon;
        assert!(cannon_reach >= tower_reach + 10000, "여유 1만 이상");
        assert!(cannon::gate_for(&c) >= cannon_reach + 35000);
        assert_eq!(cannon::gate_for(&cannon::Cfg { morgard_range: 0, radius_mult: 0, ..c }), 80000);
    }
    #[test]
    fn imports_cannon_values_from_inhibitor_cfg() {
        // 억제기 v0.2.4 cfg 모양(대포 절 + 다른 키 + 손댄 값 + 못 읽는 값)
        let inhib = "enabled = 1\r\nlanes = mid\r\ncannon_minion = 1\r\ncannon_every_early = 4\r\ncannon_mid_min = 4.5\r\n\
            cannon_hp_pct = abc\r\ncannon_gold = 300   # 내 값\r\nsuper_minion = 1\r\n";
        let (t, n) = import_from_inhibitor(CFG_DEFAULT, inhib);
        assert_eq!(n, 3);
        let c = parse_cfg(&t);
        assert_eq!((c.every, c.mid_ticks, c.gold, c.hp_mult), ([4, 2, 1], (4.5 * 3600.0) as u64, 300, 200));
        assert!(!t.contains("lanes") && !t.contains("super_minion") && !t.contains("cannon_minion ="));
        // 설명 줄(예: "cannon_mid_min 분")은 그대로
        assert_eq!(t.matches("# 몇 웨이브마다 나올지").count(), 1);
        // 대포 줄이 없는 cfg = 그대로
        assert_eq!(import_from_inhibitor(CFG_DEFAULT, "enabled = 1\n").1, 0);
    }
    #[test]
    fn cannon_buff_layout() {
        let b = cannon::cannon_buff(&cannon::Cfg::default());
        assert_eq!(u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize, cannon::CANNON_BUFF_NAME.len());
        assert_eq!(&b[4..4 + cannon::CANNON_BUFF_NAME.len()], cannon::CANNON_BUFF_NAME);
        assert_eq!(i32::from_le_bytes(b[B_HP_MULT..B_HP_MULT + 4].try_into().unwrap()), 200);
        // 버프 이름이 억제기 모드 것과 달라야 옛 억제기 대포를 알아볼 수 있다
        assert_ne!(cannon::CANNON_BUFF_NAME, INHIB_OLD_CANNON_BUFF);
    }
}
