//! v0.1.8 상태 파일 `inhibitor_status.txt` — LOG_ENABLED 와 무관하게 항상 쓴다(post_update 에서 약 5초마다 덮어씀).
//! 목적: 다른 PC 에서 「억제기가 안 뜬다」를 원인별로 가른다.
//!   ① 훅 설치 결과(OK/SKIP/FAIL)와, 진입부를 이미 다른 코드가 점유했으면 그 점프를 따라가 **주인 dll 이름**
//!   ② 설치 뒤 진입부가 바뀌었는지(덮어쓰기 감시 — 읽기만, 재설치·재체인은 하지 않는다: DONE 상호 체인 사고)
//!   ③ 경기 판정 단계(가드 탈락 사유·늦은 설치·생성 실패)  ④ 같이 로드된 코드 모드 dll 목록
//! 경로는 폴더\파일 두 단계만 적는다(사용자 이름 등 전체 경로를 남기지 않는다).
#![allow(dead_code)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, addr: *const u16, h: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, buf: *mut u16, size: u32) -> u32;
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn K32EnumProcessModules(process: usize, mods: *mut usize, cb: u32, needed: *mut u32) -> i32;
    fn GetCurrentProcess() -> usize;
}

// ── 카운터(디투어·가드에서 원자적으로만 올린다) ──────────────────────────────
pub static MOBA_CALLS: AtomicU64 = AtomicU64::new(0);
pub static TOWER_CALLS: AtomicU64 = AtomicU64::new(0);
pub static SPAWN_CALLS: AtomicU64 = AtomicU64::new(0);
/// 가드 탈락 사유별 횟수: 0 꺼짐 · 1 포인터 · 2 5v5 아님 · 3 미니언 없음 · 4 초기화 전 · 5 억제기 좌표 실패
pub static GUARD_FAIL: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
/// 본 경기 모드 비트(모드 번호 < 64)
pub static MODES_SEEN: AtomicU64 = AtomicU64::new(0);
/// 첫 틱을 놓쳐(훅이 경기 시작 뒤에 걸림) 관리하지 않은 경기 수와 그때 처음 본 틱
pub static N_LATE: AtomicU64 = AtomicU64::new(0);
pub static LAST_LATE_TICK: AtomicU64 = AtomicU64::new(0);
/// 생성 실패(쌍둥이 못 찾음·복제 실패) 수와 그때 팀별 쌍둥이 수(하위 32비트 = 블루, 상위 = 레드)
pub static N_CREATE_FAIL: AtomicU64 = AtomicU64::new(0);
pub static LAST_TWINS: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn guard_fail(reason: usize) { if reason < 6 { GUARD_FAIL[reason].fetch_add(1, Ordering::Relaxed); } }
#[inline]
pub fn mode_seen(mode: u8) { if mode < 64 { MODES_SEEN.fetch_or(1u64 << mode, Ordering::Relaxed); } }

// ── 훅 기록 ──────────────────────────────────────────────────────────────
#[derive(Clone)]
struct HookRec {
    name: &'static str,
    rva: usize,
    detour: usize,      // 0 = 설치 안 됨
    result: String,
    overwritten: Option<(String, u64)>, // (지금 진입부가 가리키는 주인, 그때의 우리 호출 수)
}
static HOOKS: Mutex<Vec<HookRec>> = Mutex::new(Vec::new());

/// 설치 시도 결과를 기록한다(같은 이름은 덮어씀). `detour` = 설치됐으면 우리 detour 주소, 아니면 0.
pub fn hook(name: &'static str, rva: usize, detour: usize, result: String) {
    let mut v = HOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let r = HookRec { name, rva, detour, result, overwritten: None };
    match v.iter_mut().find(|h| h.name == name) { Some(h) => *h = r, None => v.push(r) }
}

// ── 점프 해독 · 주인 모듈 ────────────────────────────────────────────────
/// `p` 에 있는 바이트 `b`(≥16) 가 무조건 점프면 목적지. `rd` = 8바이트 메모리 읽기(jmp [rip+x] 용).
pub fn decode_jump(p: usize, b: &[u8], rd: &dyn Fn(usize) -> Option<u64>) -> Option<usize> {
    if b.len() < 16 { return None; }
    let u64_at = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
    let i32_at = |i: usize| i32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    // movabs r64, imm64 ; jmp r64 | push r64 ; ret   (48/49 b8+r)
    if (b[0] == 0x48 || b[0] == 0x49) && (0xb8..=0xbf).contains(&b[1]) {
        let t = u64_at(2) as usize;
        let r = b[1] - 0xb8;
        let rex_b = b[0] == 0x49;
        let jmp_ok = if rex_b { b[10] == 0x41 && b[11] == 0xff && b[12] == 0xe0 + r } else { b[10] == 0xff && b[11] == 0xe0 + r };
        let push_ok = if rex_b { b[10] == 0x41 && b[11] == 0x50 + r && b[12] == 0xc3 } else { b[10] == 0x50 + r && b[11] == 0xc3 };
        if jmp_ok || push_ok { return Some(t); }
    }
    // jmp qword ptr [rip + disp32]
    if b[0] == 0xff && b[1] == 0x25 {
        let slot = (p as i64 + 6 + i32_at(2) as i64) as usize;
        if slot == p + 6 { return Some(u64_at(6) as usize); } // 바로 뒤 8바이트(14B 절대 점프)
        return rd(slot).map(|v| v as usize);
    }
    // jmp rel32 / jmp rel8
    if b[0] == 0xe9 { return Some((p as i64 + 5 + i32_at(1) as i64) as usize); }
    if b[0] == 0xeb { return Some((p as i64 + 2 + b[1] as i8 as i64) as usize); }
    // push imm32 ; mov dword [rsp+4], imm32 ; ret
    if b[0] == 0x68 && b[5] == 0xc7 && b[6] == 0x44 && b[7] == 0x24 && b[8] == 0x04 && b[13] == 0xc3 {
        let lo = u32::from_le_bytes(b[1..5].try_into().unwrap()) as u64;
        let hi = u32::from_le_bytes(b[9..13].try_into().unwrap()) as u64;
        return Some((lo | (hi << 32)) as usize);
    }
    None
}

fn module_of(addr: usize) -> usize {
    let mut h = 0usize;
    // FROM_ADDRESS(0x4) | UNCHANGED_REFCOUNT(0x2)
    if unsafe { GetModuleHandleExW(0x4 | 0x2, addr as *const u16, &mut h) } == 0 { 0 } else { h }
}
fn module_path(h: usize) -> String {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() { return String::new(); }
    String::from_utf16_lossy(&buf[..n])
}
/// 경로의 마지막 두 단계만(예 `3837226352\combat_core.dll`, `tower_gold\tower_gold.dll`).
pub fn short_path(p: &str) -> String {
    let parts: Vec<&str> = p.split(|c| c == '\\' || c == '/').filter(|s| !s.is_empty()).collect();
    match parts.len() { 0 => String::new(), 1 => parts[0].to_string(), n => format!("{}\\{}", parts[n - 2], parts[n - 1]) }
}
fn owner_name(addr: usize) -> String {
    let h = module_of(addr);
    if h == 0 { return format!("(no module: allocated memory {:#x})", addr); }
    if h == crate::hook::exe_base() { return "game exe".into(); }
    let me = module_of(owner_name as *const () as usize);
    let s = short_path(&module_path(h));
    if h == me { format!("{} (this mod)", s) } else { s }
}

/// 진입부를 설명한다: 앞 16바이트 + 점프를 따라간 경로 + 최종 주인. 반환 = (설명, 최종 주인).
pub fn describe_entry(addr: usize) -> (String, String) {
    let mut b = [0u8; 16];
    if !unsafe { crate::mem::rd_bytes(addr, &mut b) } { return ("(unreadable)".into(), "?".into()); }
    let hex: Vec<String> = b.iter().map(|x| format!("{:02x}", x)).collect();
    let rd = |a: usize| unsafe { crate::mem::rd_u64(a) };
    let exe = crate::hook::exe_base();
    let mut path = Vec::new();
    let mut cur = addr;
    let mut bytes = b;
    let mut owner = "game exe (not a jump - bytes changed in place)".to_string();
    for _ in 0..5 {
        let Some(t) = decode_jump(cur, &bytes, &rd) else { break };
        let h = module_of(t);
        owner = owner_name(t);
        path.push(format!("{:#x} [{}]", t, owner));
        // 다른 dll 안에 닿았으면 그게 주인. exe 안·할당 메모리(중계 스텁)면 한 번 더 따라간다.
        if h != 0 && h != exe { break; }
        if !unsafe { crate::mem::rd_bytes(t, &mut bytes) } { break; }
        cur = t;
    }
    let d = if path.is_empty() { format!("bytes {}", hex.join(" ")) } else { format!("bytes {} -> {}", hex.join(" "), path.join(" -> ")) };
    (d, owner)
}

/// 이미 다른 코드가 걸어 둔 진입부의 주인(체인 설치 때 기록용). 할당 메모리 중계 스텁이면 점프를 더 따라간다.
pub fn owner_of_target(t: usize) -> String {
    let exe = crate::hook::exe_base();
    let rd = |a: usize| unsafe { crate::mem::rd_u64(a) };
    let mut cur = t;
    for _ in 0..5 {
        let h = module_of(cur);
        if h != 0 && h != exe { break; }
        let mut b = [0u8; 16];
        if !unsafe { crate::mem::rd_bytes(cur, &mut b) } { break; }
        match decode_jump(cur, &b, &rd) { Some(n) => cur = n, None => break }
    }
    owner_name(cur)
}

// ── 로드된 코드 모드 ─────────────────────────────────────────────────────
fn loaded_mod_dlls() -> Vec<String> {
    let mut mods = vec![0usize; 2048];
    let mut need = 0u32;
    let ok = unsafe { K32EnumProcessModules(GetCurrentProcess(), mods.as_mut_ptr(), (mods.len() * 8) as u32, &mut need) };
    if ok == 0 { return vec!["(EnumProcessModules failed)".into()]; }
    let n = ((need as usize) / 8).min(mods.len());
    let mut out: Vec<String> = mods[..n].iter().filter_map(|&h| {
        let p = module_path(h);
        let l = p.to_ascii_lowercase();
        if l.contains("\\mods\\") || l.contains("\\workshop\\content\\") { Some(short_path(&p)) } else { None }
    }).collect();
    out.sort_by_key(|s| s.to_ascii_lowercase());
    out
}

// ── 주기 점검 + 파일 쓰기 ────────────────────────────────────────────────
/// 설치된 훅의 진입부가 아직 우리 점프인지 본다(읽기만). 바뀌었으면 그 주인을 기록.
fn check_overwrites() {
    let exe = crate::hook::exe_base();
    let mut v = HOOKS.lock().unwrap_or_else(|e| e.into_inner());
    for h in v.iter_mut() {
        if h.detour == 0 { continue; }
        let addr = exe + h.rva;
        let mut b = [0u8; 12];
        if !unsafe { crate::mem::rd_bytes(addr, &mut b) } { continue; }
        if b == crate::hook::jmp_abs(h.detour) { h.overwritten = None; continue; }
        if h.overwritten.is_none() {
            let (_, owner) = describe_entry(addr);
            h.overwritten = Some((owner, calls_of(h.name)));
        }
    }
}
fn calls_of(name: &str) -> u64 {
    let r = Ordering::Relaxed;
    match name { "MOBATICK" => MOBA_CALLS.load(r), "TOWER_UPDATE" => TOWER_CALLS.load(r), "SPAWN_MINION" => SPAWN_CALLS.load(r), _ => 0 }
}

static WRITES: AtomicU64 = AtomicU64::new(0);

pub fn render(frame: u64) -> String {
    use crate::inhib::*;
    let r = Ordering::Relaxed;
    check_overwrites();
    let hooks = HOOKS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let c = cfg();
    let exe = crate::hook::exe_base();
    let (moba, worlds, created, adopt) = (MOBA_CALLS.load(r), N_WORLDS.load(r), N_CREATED.load(r), N_ADOPT.load(r));
    let gf: Vec<u64> = GUARD_FAIL.iter().map(|a| a.load(r)).collect();
    let modes = MODES_SEEN.load(r);
    let modes_s: Vec<String> = (0..64).filter(|i| modes & (1u64 << i) != 0).map(|i| i.to_string()).collect();

    // 판정(위에서부터 첫 번째)
    let moba_rec = hooks.iter().find(|h| h.name == "MOBATICK");
    let bad = hooks.iter().find(|h| h.detour == 0 && (h.result.starts_with("SKIP") || h.result.starts_with("FAIL")) && !matches!(h.name, "KEYRES" | "AI_BUILDER" | "MINIMAP"));
    // 덮어쓰기: 진입부가 남을 가리키고, 그 뒤로 우리 훅 호출이 한 번도 늘지 않았다(제대로 체인했다면 계속 늘어난다)
    let over = hooks.iter().find(|h| matches!(h.name, "MOBATICK" | "TOWER_UPDATE" | "SPAWN_MINION")
        && h.overwritten.as_ref().map(|(_, at)| calls_of(h.name) == *at).unwrap_or(false));
    let (en, ko) = if !c.enabled {
        ("DISABLED: enabled = 0 in config/inhibitor.cfg".to_string(), "설정에서 꺼져 있음(enabled = 0)".to_string())
    } else if c.lanes == 0 {
        ("NO LANES: lanes = none in config/inhibitor.cfg".to_string(), "설정에서 억제기 라인이 없음(lanes)".to_string())
    } else if let Some(h) = bad {
        let owner = h.result.split("owner: ").nth(1).unwrap_or("?").to_string();
        (format!("CONFLICT: {} was already patched by another mod -> {}", h.name, owner),
         format!("충돌: {} 함수를 다른 모드가 먼저 고쳐 놓음 -> {}", h.name, owner))
    } else if let Some(h) = over {
        let o = h.overwritten.as_ref().map(|x| x.0.clone()).unwrap_or_default();
        (format!("CONFLICT: after install, another mod overwrote the {} hook -> {} (our hook has not been called since; if a match ran after that, this mod is the cause)", h.name, o),
         format!("충돌: 설치 뒤 다른 모드가 {} 훅을 덮어씀 -> {} (그 뒤 우리 훅 호출 0 — 그 뒤에 경기를 봤다면 이 모드가 원인)", h.name, o))
    } else if moba_rec.map(|h| h.detour == 0).unwrap_or(true) {
        ("WAITING: MOBATICK hook not installed yet".to_string(), "아직 경기 훅 설치 전".to_string())
    } else if moba == 0 {
        ("NO MATCH YET: start any match (the title-screen demo match also counts)".to_string(), "아직 경기를 못 봄 — 아무 경기나(메인화면 배경 경기 포함) 보면 갱신됨".to_string())
    } else if worlds == 0 {
        let (i, _) = gf.iter().enumerate().skip(1).max_by_key(|(_, n)| **n).unwrap_or((0, &0));
        let why = ["disabled", "bad pointer", "not a 5v5 full-map match", "match has no minions", "match not initialized", "inhibitor positions (map data) unreadable"][i];
        (format!("SKIPPED: matches were seen but none qualified (most common reason: {}; modes seen: [{}])", why, modes_s.join(",")),
         format!("경기는 봤지만 대상 아님 (가장 많은 사유: {} · 본 모드: [{}])", why, modes_s.join(",")))
    } else if created == 0 && adopt == 0 {
        if N_CREATE_FAIL.load(r) > 0 {
            let t = LAST_TWINS.load(r);
            (format!("CREATE FAILED: could not build inhibitors from the nexus towers (nexus towers found: blue {}, red {})", t & 0xffff_ffff, t >> 32),
             format!("생성 실패: 쌍둥이 포탑으로 억제기를 못 만듦(쌍둥이 수 블루 {} 레드 {})", t & 0xffff_ffff, t >> 32))
        } else if N_LATE.load(r) > 0 {
            (format!("LATE: the match tick hook started after the match had begun (first tick seen {}), so that match stays vanilla. Start a new match.", LAST_LATE_TICK.load(r)),
             format!("늦음: 경기가 시작된 뒤에 훅이 붙어서 그 경기는 원래대로 둠(처음 본 틱 {}) — 새 경기를 시작해 볼 것", LAST_LATE_TICK.load(r)))
        } else {
            ("UNKNOWN: matches were managed but no inhibitor was created".to_string(), "원인 불명: 경기는 잡았는데 억제기를 안 만듦".to_string())
        }
    } else {
        (format!("OK: {} inhibitors created in {} matches ({} adopted)", created, worlds, adopt), format!("정상: 억제기 {}개 생성(경기 {})", created, worlds))
    };

    let mut s = String::new();
    s.push_str(&format!("tfm2_inhibitor v{} status  (rewritten every few seconds while the game runs / 게임 실행 중 몇 초마다 다시 씀)\n", crate::VERSION));
    s.push_str(&format!("frame {}  write #{}\n\n", frame, WRITES.fetch_add(1, r) + 1));
    s.push_str(&format!("VERDICT: {}\n판정: {}\n\n", en, ko));
    s.push_str("[hooks]\n");
    for h in &hooks {
        s.push_str(&format!("{:<13} rva={:#09x}  {}\n", h.name, h.rva, h.result));
        if h.detour != 0 {
            match &h.overwritten {
                None => s.push_str("              entry now: ours\n"),
                Some((o, at)) => s.push_str(&format!("              entry now points to: {}  (our calls at that time {}, now {})\n", o, at, calls_of(h.name))),
            }
        }
    }
    if hooks.is_empty() { s.push_str("(none yet)\n"); }
    let _ = exe;
    s.push_str("\n[match]\n");
    s.push_str(&format!("match tick calls={} tower calls={} minion spawn calls={}\n", moba, TOWER_CALLS.load(r), SPAWN_CALLS.load(r)));
    s.push_str(&format!("matches managed={} inhibitors created={} adopted={} late={} create_fail={} respawned={} super minions={} errors={} seh_faults={}\n",
        worlds, created, adopt, N_LATE.load(r), N_CREATE_FAIL.load(r), N_RESPAWN.load(r), N_SUPER.load(r), N_ERR.load(r), crate::mem::SEH_FAULTS.load(r)));
    s.push_str(&format!("skipped ticks: disabled={} bad_ptr={} not_5v5={} no_minions={} not_initialized={} positions={}  modes seen=[{}]\n",
        gf[0], gf[1], gf[2], gf[3], gf[4], gf[5], modes_s.join(",")));
    s.push_str(&format!("config: enabled={} lanes={:03b} respawn_sec={} hp_pct={} lock_twin={} lol_nexus={} super_minion={}\n",
        c.enabled as u8, c.lanes, c.respawn_ticks / 60, c.hp_pct, c.lock_twin as u8, c.lol_nexus as u8, c.super_minion as u8));
    s.push_str(&format!("cannon minions: on={} spawned={} every={}/{}/{} waves (from min {}/{}) morgard_range={}\n",
        c.cannon_minion as u8, crate::inhib::N_CANNON.load(r), c.cannon_every[0], c.cannon_every[1], c.cannon_every[2],
        c.cannon_mid_ticks as f64 / 3600.0, c.cannon_late_ticks as f64 / 3600.0, c.cannon_morgard_range));
    {
        use crate::inhib::*;
        let gs = match GATE_STATE.load(r) { 1 => "patched", 2 => "SKIP (bytes differ)", 3 => "off", 4 => "FAIL (write)", _ => "not tried" };
        let tr = TOWER_RADIUS.load(r);
        s.push_str(&format!("morgard cannon: extra_range={} on={} off={} | attack gate: {} {}->{} | tower radius={} cast_tag={}\n",
            c.cannon_morgard_range, N_MORGARD_ON.load(r), N_MORGARD_OFF.load(r), gs, crate::game::GATE_VANILLA, GATE_VALUE.load(r),
            if tr == u64::MAX { "?".to_string() } else { tr.to_string() },
            if TOWER_CAST_TAG.load(r) == u64::MAX { "?".to_string() } else { TOWER_CAST_TAG.load(r).to_string() }));
    }
    {
        use crate::inhib::*;
        let (lo, hi) = (GOLD_SEEN_MIN.load(r), GOLD_SEEN_MAX.load(r));
        s.push_str(&format!("cannon gold: cfg={} ({}) set={} | ranged minion gold seen={}\n",
            c.cannon_gold, if c.cannon_gold < 0 { "same as ranged" } else { "exact" }, N_GOLD_SET.load(r),
            if lo == u64::MAX { "?".to_string() } else if lo == hi { lo.to_string() } else { format!("{}..{}", lo, hi) }));
    }
    s.push_str(&format!("art: inhibitor={} super_minion={} cannon_minion={}\n", crate::view::art_inhib(), crate::view::art_super(), crate::view::art_cannon()));
    s.push_str(&format!("respawn timer: {}\n", crate::timer::stats()));
    s.push_str("\n[loaded code mods]\n");
    for m in loaded_mod_dlls() { s.push_str(&m); s.push('\n'); }
    s
}

/// post_update 에서 매 프레임 — 300프레임마다(약 5초) 파일을 덮어쓴다.
pub fn tick(frame: u64) {
    if frame % 300 != 0 && frame != 30 { return; }
    write_now(frame);
}
pub fn write_now(frame: u64) {
    let Some(d) = crate::mod_dir() else { return };
    let text = render(frame);
    let _ = std::fs::write(format!("{}\\inhibitor_status.txt", d), text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pad(v: &[u8]) -> Vec<u8> { let mut b = v.to_vec(); b.resize(16, 0xcc); b }
    #[test]
    fn decode_forms() {
        let none = |_a: usize| None;
        // movabs rax ; jmp rax
        let mut b = vec![0x48, 0xb8]; b.extend_from_slice(&0x7ff8_1234_5678u64.to_le_bytes()); b.extend_from_slice(&[0xff, 0xe0]);
        assert_eq!(decode_jump(0x1000, &pad(&b), &none), Some(0x7ff8_1234_5678));
        // movabs r11 ; jmp r11
        let mut b = vec![0x49, 0xbb]; b.extend_from_slice(&0x7ff8_0000_0010u64.to_le_bytes()); b.extend_from_slice(&[0x41, 0xff, 0xe3]);
        assert_eq!(decode_jump(0x1000, &pad(&b), &none), Some(0x7ff8_0000_0010));
        // movabs rax ; push rax ; ret
        let mut b = vec![0x48, 0xb8]; b.extend_from_slice(&0x1122u64.to_le_bytes()); b.extend_from_slice(&[0x50, 0xc3]);
        assert_eq!(decode_jump(0x1000, &pad(&b), &none), Some(0x1122));
        // jmp rel32 (뒤로)
        let mut b = vec![0xe9]; b.extend_from_slice(&(-0x100i32).to_le_bytes());
        assert_eq!(decode_jump(0x2000, &pad(&b), &none), Some(0x2000 + 5 - 0x100));
        // jmp rel8
        assert_eq!(decode_jump(0x2000, &pad(&[0xeb, 0x10]), &none), Some(0x2012));
        // jmp [rip+0] ; abs64 (14B)
        let mut b = vec![0xff, 0x25, 0, 0, 0, 0]; b.extend_from_slice(&0xdead_beefu64.to_le_bytes());
        assert_eq!(decode_jump(0x3000, &pad(&b), &none), Some(0xdead_beef));
        // jmp [rip+0x20] → 메모리에서 읽기
        let b = vec![0xff, 0x25, 0x20, 0, 0, 0];
        let rd = |a: usize| if a == 0x3000 + 6 + 0x20 { Some(0xabcdu64) } else { None };
        assert_eq!(decode_jump(0x3000, &pad(&b), &rd), Some(0xabcd));
        // push lo ; mov [rsp+4], hi ; ret
        let mut b = vec![0x68]; b.extend_from_slice(&0x5678_9abcu32.to_le_bytes()); b.extend_from_slice(&[0xc7, 0x44, 0x24, 0x04]);
        b.extend_from_slice(&0x7ff8u32.to_le_bytes()); b.push(0xc3);
        assert_eq!(decode_jump(0, &pad(&b), &none), Some(0x7ff8_5678_9abc));
        // 원래 함수 머리말(push ×8) = 점프 아님
        assert_eq!(decode_jump(0, &pad(&[0x55, 0x41, 0x57, 0x41, 0x56]), &none), None);
    }
    #[test]
    fn render_runs_outside_game() {
        // 게임 밖(테스트 exe)에서도 패닉 없이 판정·목록을 만들고, 기록한 훅이 들어가는지
        crate::mem::seh_install();
        hook("TOWER_UPDATE", 0x1000, 0, "SKIP: entry already patched - x | owner: some\\other.dll".into());
        let s = render(30);
        assert!(s.contains("VERDICT: CONFLICT: TOWER_UPDATE"), "{}", s);
        assert!(s.contains("some\\other.dll"));
        assert!(s.contains("[loaded code mods]"));
        // 테스트 exe 자신의 진입부(점프 아님)도 읽을 수 있어야
        let (d, _o) = describe_entry(crate::hook::exe_base() + 0x1000);
        assert!(d.starts_with("bytes "), "{}", d);
    }
    #[test]
    fn short_path_two_levels() {
        assert_eq!(short_path(r"C:\Users\x\steamapps\workshop\content\3009300\3837226352\combat_core.dll"), r"3837226352\combat_core.dll");
        assert_eq!(short_path("a.dll"), "a.dll");
    }
}
