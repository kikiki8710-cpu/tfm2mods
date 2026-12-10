//! 소환사 주문 (2026-12-02 · 1차 = 화면만): 팀전술 화면에서 선수별 주문 2개 선택 · 세이브별 저장 · 경기 화면 구석 표시.
//! 주문 효과(경기 계산)는 아직 없다 — 계산기(tfm2_battle_lab `spells.rs`)에서 다듬은 엔진을 다음 단계에 옮긴다.
//! 모듈: spells(주문 목록·선택 상태) · roster(내 팀 선발) · save(세이브 저장) · ui(전술 화면 버튼·모달·선수 목록 아이콘) · hud(경기 화면) · dump(화면 구조 진단)
#![allow(dead_code)]
mod spells; mod roster; mod ui; mod hud; mod dump; mod picks;
mod lang;
mod spcfg; mod hooks; mod sim; mod engine; mod matchhook; mod wardlink;
#[path = "../../common/log_dir.rs"] mod log_dir;
use mod_api_stable::{declare_stable_mod, LogLevel, SceneKindV1, StableClient, StableExtension, StableHost, StableMod};
/// 전술 화면에서 본 우리 팀 쪽(0 = 파랑 · 1 = 빨강 · 그 밖 = 모름) — 경기 엔진이 「고른 주문」을 그 팀에 쓴다
pub static MY_SIDE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(9);
// 12-02 2차: 주문 배정 = picks.rs((포지션, 챔피언) 표 · 스왑 때 기억 · 다시보기 우리 쪽). ~~picks_for(세이브별 선수 주문)~~ 폐기.
use std::path::PathBuf;
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Mutex, OnceLock};

pub const MOD_ID: &str = "tfm2_summoner_spells";
static LOG: OnceLock<PathBuf> = OnceLock::new();
pub static FRAME: AtomicU64 = AtomicU64::new(0);
pub fn log(s: &str) {
    use std::io::Write;
    if let Some(p) = LOG.get() { if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "[{}] {s}", FRAME.load(Relaxed)); } }
}

#[derive(Default)] struct Runtime { roster: roster::Roster, inside: bool }
struct Extension(Mutex<Runtime>);
impl StableExtension for Extension {
    fn post_update(&self, ctx: &mut StableClient<'_>, _: u64) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let frame = FRAME.fetch_add(1, Relaxed) + 1;
            let mut r = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if ctx.scene_kind() != Some(SceneKindV1::InGame) {
                if r.inside { ui::leave(); hud::leave(); r.roster = roster::Roster::default(); roster::clear(); r.inside = false; }
                return;
            }
            r.inside = true;
            lang::poll(ctx, frame);
            picks::tick_swap(ctx);
            picks::tick_replays(ctx, frame);
            r.roster.tick(ctx, frame);
            dump::tick(ctx, frame);
            ui::tick(ctx, frame);
            hud::tick(ctx, frame);
        })).is_err() { log("post_update panic"); }
    }
}
/// 이 dll 이 있는 폴더(= mods\<MOD_ID>)
fn own_dir() -> Option<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleExW(flags: u32, addr: usize, out: *mut usize) -> i32;
        fn GetModuleFileNameW(h: usize, buf: *mut u16, n: u32) -> u32;
    }
    unsafe {
        let mut h = 0usize;
        if GetModuleHandleExW(0x4 | 0x2, own_dir as usize, &mut h) == 0 { return None; }
        let mut buf = vec![0u16; 1024];
        let n = GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) as usize;
        if n == 0 { return None; }
        PathBuf::from(String::from_utf16_lossy(&buf[..n])).parent().map(|p| p.to_path_buf())
    }
}
fn init(host: &StableHost) -> StableMod {
    if let Some(dir) = own_dir() {
        hooks::set_mod_dir(dir.clone());
        let out = log_dir::log_dir_path(&dir);
        matchhook::set_cast_log(out.join("tfm2_summoner_spells_casts.log"));
        let _ = std::fs::create_dir_all(&out);
        // 12-02 릴리스: 게임을 켤 때마다 지난 기록은 .prev 로 한 벌만 남긴다(계속 이어 쓰면 끝없이 커짐 — 경기 기록은 한 번 켠 사이 ~2MB)
        for n in ["tfm2_summoner_spells.log", "tfm2_summoner_spells_casts.log"] {
            let p = out.join(n);
            if p.exists() { let _ = std::fs::rename(&p, out.join(n.replace(".log", ".prev.log"))); }
        }
        let _ = LOG.set(out.join("tfm2_summoner_spells.log"));
    }
    log("시작: 팀전술 화면의 「소환사 주문」 버튼");
    for l in hooks::install() { log(&l); }
    host.log(LogLevel::Info, "소환사 주문 준비: 팀전술 화면의 소환사 주문 버튼");
    let mut m = StableMod::new(MOD_ID);
    m.set_extension(Extension(Mutex::new(Runtime::default())));
    m.set_match_hook(matchhook::Match);
    m
}
declare_stable_mod!(init);
