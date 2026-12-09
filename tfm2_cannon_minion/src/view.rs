//! 외형 교체 — KEYRES(그림 키 리졸버) post-detour 로 대포 미니언만 모드 시트 키로 제자리 치환
//! (tfm2_inhibitor v0.2.4 view.rs 에서 대포 부분만 옮김 · 근거 = mods_report\tfm2_inhibitor\RE\2026-11-26_외형교체경로-KEYRES.md).
//!   · fn(rcx = out String(sret), rdx = 뷰 개체 VE) -> out. 뷰 스레드 전용 · sim 무영향.
//!   · 대포 = 출력 키가 UI_aseprite/minion ∧ VE 버프 목록(원소 0x28, 이름 +8/+0x10)에 CANNON_BUFF_NAME
//!   · 키는 cap 이하일 때만 바이트 덮고 len 만 고친다. ptr·cap 불변.
//!   ⚠`{키}#anim` 에셋이 없으면 게임이 패닉 → 모드 폴더에 파일이 있을 때만 켠다.
//!   ⚠serpen·억제기 모드도 KEYRES 를 건다 → post_update 에서 늦게·외부 훅 대기 뒤 1회 체인(매 프레임 재체인 금지).
#![allow(dead_code)]
use crate::mem::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

pub const RVA_KEYRES: usize = 0x26bb670; // 0.8.0 (0.8.0b 0x2f1d7a0 · 진입 16B·오퍼랜드 동일)
pub const PRO_KEYRES: [u8; 16] = [0x55, 0x56, 0x57, 0x48, 0x83, 0xec, 0x70, 0x48, 0x8d, 0x6c, 0x24, 0x70, 0x48, 0xc7, 0x45, 0xf8];

const K_MINION: &[u8] = b"asset/base/aseprite_resources/UI_aseprite/minion";
const K_CM: &[u8] = b"asset/tfm2_cannon_minion/s/cm"; // 바닐라 minion 시트 + range_* 프레임 교체
const CANNON_BUFF: &[u8] = crate::cannon::CANNON_BUFF_NAME;

// VE(뷰 개체) 버프 Vec (0.7.4 0xB8/0xC0)
const VE_BUFF_PTR: usize = 0x158;
const VE_BUFF_LEN: usize = 0x160;
const VE_BUFF_STRIDE: usize = 0x28;

pub static CANNON_ART: AtomicBool = AtomicBool::new(false);
pub static N_SWAP_CANNON: AtomicU64 = AtomicU64::new(0);
static NEXT: AtomicUsize = AtomicUsize::new(0);
type FnKeyRes = extern "win64" fn(usize, usize) -> usize;

extern "win64" fn keyres_detour(out: usize, ve: usize) -> usize {
    let next = NEXT.load(Ordering::Acquire);
    if next == 0 { return out; }
    let r = unsafe { core::mem::transmute::<usize, FnKeyRes>(next)(out, ve) };
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe { swap(out, ve) }));
    r
}

unsafe fn swap(out: usize, ve: usize) {
    if !CANNON_ART.load(Ordering::Relaxed) { return; }
    let (Some(cap), Some(p), Some(len)) = (rd_u64(out), rd_u64(out + 8), rd_u64(out + 0x10)) else { return };
    let (cap, p, len) = (cap as usize, p as usize, len as usize);
    if len != K_MINION.len() || !ptr_ok(p) { return; }
    let mut buf = [0u8; 64];
    if !rd_bytes(p, &mut buf[..len]) { return; }
    if &buf[..len] != K_MINION || !has_buff(ve, CANNON_BUFF) { return; }
    if K_CM.len() > cap { return; }
    if wr_bytes(p, K_CM) { wr_u64(out + 0x10, K_CM.len() as u64); N_SWAP_CANNON.fetch_add(1, Ordering::Relaxed); }
}

unsafe fn has_buff(ve: usize, name: &[u8]) -> bool {
    if name.len() > 32 { return false; }
    let (Some(p), Some(n)) = (rd_u64(ve + VE_BUFF_PTR), rd_u64(ve + VE_BUFF_LEN)) else { return false };
    if n == 0 || n > 64 || !ptr_ok(p as usize) { return false; }
    for i in 0..n as usize {
        let e = p as usize + i * VE_BUFF_STRIDE;
        let (Some(np), Some(nl)) = (rd_u64(e + 8), rd_u64(e + 0x10)) else { return false };
        if nl as usize != name.len() || !ptr_ok(np as usize) { continue; }
        let mut b = [0u8; 32];
        if rd_bytes(np as usize, &mut b[..name.len()]) && &b[..name.len()] == name { return true; }
    }
    false
}

/// 모드 폴더에 시트·fanim 이 다 있을 때만 교체를 켠다(없는 키로 바꾸면 게임 패닉).
pub fn check_assets(mod_dir: &str) {
    let ok = ["#sheet.png", "#anim.fanim"].iter().all(|s| std::path::Path::new(&format!("{}\\s\\cm{}", mod_dir, s)).is_file());
    CANNON_ART.store(ok, Ordering::Relaxed);
    crate::log(&format!("view assets: cannon_minion={}", ok));
}
pub fn art_cannon() -> bool { CANNON_ART.load(Ordering::Relaxed) }

static INSTALLED: AtomicBool = AtomicBool::new(false);
static WAIT: AtomicU64 = AtomicU64::new(0);
/// post_update 에서 매 프레임 호출 — 1회 설치 확정 뒤 no-op.
/// `wait_foreign` = KEYRES 를 체인 비인식으로 거는 모드(serpen)가 로드됨 → 그 훅이 나타날 때까지(최대 600프레임) 기다린다.
pub fn install_tick(wait_foreign: bool) {
    if INSTALLED.load(Ordering::Relaxed) { return; }
    if !CANNON_ART.load(Ordering::Relaxed) {
        INSTALLED.store(true, Ordering::Relaxed);
        crate::status::hook("KEYRES", RVA_KEYRES, 0, "OFF (art files missing in s\\ - cannons look like ranged minions)".into());
        return;
    }
    let w = WAIT.fetch_add(1, Ordering::Relaxed);
    let st = unsafe { crate::hook::entry_state(RVA_KEYRES, &PRO_KEYRES) };
    let go = match st {
        crate::hook::Entry::Foreign(_) => true,
        crate::hook::Entry::Clean => !wait_foreign || w >= 600,
        crate::hook::Entry::Mismatch(cur) => {
            crate::log(&format!("HOOK KEYRES SKIP: prologue mismatch found={:02x?}", cur));
            let (d, owner) = crate::status::describe_entry(crate::hook::exe_base() + RVA_KEYRES);
            crate::status::hook("KEYRES", RVA_KEYRES, 0, format!("SKIP: entry already patched - {} | owner: {}", d, owner));
            INSTALLED.store(true, Ordering::Relaxed);
            return;
        }
    };
    if !go { return; }
    INSTALLED.store(true, Ordering::Relaxed);
    let det = keyres_detour as *const () as usize;
    match unsafe { crate::hook::install(RVA_KEYRES, &PRO_KEYRES[..12], det) } {
        Ok((n, mode)) => {
            NEXT.store(n, Ordering::Release);
            crate::log(&format!("HOOK KEYRES OK mode={} after {} frames", mode, w));
            let how = if mode == "clean" { "OK clean".to_string() } else { format!("OK chained after {}", crate::status::owner_of_target(n)) };
            crate::status::hook("KEYRES", RVA_KEYRES, det, how);
        }
        Err(e) => { crate::log(&format!("HOOK KEYRES FAIL: {}", e)); crate::status::hook("KEYRES", RVA_KEYRES, 0, format!("FAIL: {}", e)); }
    }
}
