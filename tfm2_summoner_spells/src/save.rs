//! 세이브별 저장(stable mod save data) — 선례 = tfm2_detail_tactics save.rs 를 단순화.
//! 쓰기: 모달 「확인」 → request → save_can_write 될 때 기록(안 되면 다음 프레임 재시도).
//! 읽기: 세이브에 들어온 뒤. 로드 직후엔 None 일 수 있어 240프레임까지 기다리고, 그 뒤에도 확인 전까지 60프레임마다 늦은 로드를 본다.
use crate::spells;
use mod_api_stable::StableClient;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

const KEY: &str = "summoner_spells";
const VER: usize = 1;
static LOADED: AtomicBool = AtomicBool::new(false);
static LATE: AtomicBool = AtomicBool::new(false);
static MISS: AtomicUsize = AtomicUsize::new(0);
static PENDING: Mutex<Option<String>> = Mutex::new(None);

pub fn loaded() -> bool { LOADED.load(Relaxed) }
pub fn request(body: String) { LATE.store(false, Relaxed); *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(body); }

pub fn tick(ctx: &mut StableClient<'_>) {
    if let Some(body) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() {
        if ctx.save_can_write() {
            ctx.save_set_version(VER);
            let ok = ctx.save_set_string(KEY, &body);
            crate::log(&format!("세이브 기록 {}: {}", if ok { "OK" } else { "거부" }, body.replace('\n', " | ")));
            if ok { LOADED.store(true, Relaxed); } else { *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(body); }
        } else { *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(body); }
    }
    if LOADED.load(Relaxed) {
        if !LATE.load(Relaxed) { return; }
        let n = MISS.fetch_add(1, Relaxed) + 1;
        if n % 60 != 0 { return; }
        if let Some(t) = ctx.save_get_string(KEY) { if LATE.swap(false, Relaxed) { spells::set_all(spells::from_text(&t)); crate::log(&format!("세이브 늦은 로드 ({n}프레임 뒤): {}", t.replace('\n', " | "))); } }
        return;
    }
    match ctx.save_get_string(KEY) {
        Some(t) => { spells::set_all(spells::from_text(&t)); LOADED.store(true, Relaxed); crate::log(&format!("세이브 로드: {}", t.replace('\n', " | "))); }
        None => {
            if !ctx.save_can_write() { return; }
            if MISS.fetch_add(1, Relaxed) + 1 >= 240 { spells::clear(); LATE.store(true, Relaxed); LOADED.store(true, Relaxed); crate::log("이 세이브엔 저장된 주문 없음 → 포지션 기본값"); }
        }
    }
}
pub fn leave() {
    MISS.store(0, Relaxed); LATE.store(false, Relaxed);
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if LOADED.swap(false, Relaxed) { spells::clear(); crate::roster::clear(); crate::log("세이브 밖으로 나감 → 선택 비움"); }
}
