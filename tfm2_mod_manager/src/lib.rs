//! tfm2_mod_manager — 타이틀 "모드" 버튼을 가로채 폴더형 모드 관리 창(WebView2)을 띄운다.
//! 구성: title.rs(버튼 교체·패널 열기) · web_panel.rs(게임 창 자식 WebView2) · data.rs(목록·폴더 저장·mods.json 쓰기)
//!       · web\index.html(폴더 트리 화면 전부).
//! 게임 함수 후킹·하드코딩 RVA 없음(stable API + Win32 만). 시험 결과 = mods_report/tfm2_mod_manager/02_구현정보.md §5.
use mod_api_stable::{declare_stable_mod, LogLevel, StableClient, StableExtension, StableHost, StableMod};
use std::sync::atomic::{AtomicU64, Ordering};

mod data;
mod title;
mod web_panel;

pub const MOD_ID: &str = "tfm2_mod_manager";
pub const VERSION: &str = "0.1.4";
/// 시험판이라 켜 둔다. 정식판 전 false(/deploy 디버그 OFF 목록).
pub const LOG_ENABLED: bool = false;

static FRAME: AtomicU64 = AtomicU64::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleFileNameW(module: usize, buf: *mut u16, size: u32) -> u32;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, h: *mut usize) -> i32;
}

/// 이 dll 이 있는 폴더(= `<게임>\mods\tfm2_mod_manager`). 설치 경로를 하드코딩하지 않는다.
pub fn mod_dir() -> Option<std::path::PathBuf> {
    let mut h: usize = 0;
    if unsafe { GetModuleHandleExW(0x4 | 0x2, mod_dir as *const () as *const u16, &mut h) } == 0 || h == 0 {
        return None;
    }
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n])).parent().map(|p| p.to_path_buf())
}

pub fn now_text() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:02}:{:02}:{:02}.{:03}", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds)
}

/// 파일 이름용 날짜·시각 `20261210-060630`.
pub fn stamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

pub fn log(s: &str) {
    if !LOG_ENABLED {
        return;
    }
    let Some(dir) = mod_dir() else { return };
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("modmgr_log.txt")) {
        let _ = writeln!(f, "{} [f{}] {}", now_text(), FRAME.load(Ordering::Relaxed), s);
    }
}

struct Ext;
impl StableExtension for Ext {
    fn post_update(&self, ctx: &mut StableClient<'_>, _dt: u64) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            FRAME.fetch_add(1, Ordering::Relaxed);
            title::tick(ctx);
        }));
    }
    fn on_end(&self) {
        let _ = std::panic::catch_unwind(|| {
            log(&format!("on_end 호출 — mods.json 현재 상태: {}", data::mods_json_summary()));
        });
    }
}

fn init(host: &StableHost) -> StableMod {
    host.log(LogLevel::Info, "tfm2_mod_manager 0.1.4");
    let v = host.game_version();
    log(&format!("INIT {} (게임 {}.{}.{} host_abi={})", VERSION, v.major, v.minor, v.patch, host.abi_level()));
    data::init_snapshot((v.major as u32, v.minor as u32, v.patch as u32));
    data::start_watcher();
    let mut m = StableMod::new(MOD_ID);
    m.set_extension(Ext);
    m
}
declare_stable_mod!(init);
