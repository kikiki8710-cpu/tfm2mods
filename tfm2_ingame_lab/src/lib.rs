use mod_api_stable::{declare_stable_mod, StableClient, StableExtension, StableHost, StableMod};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

mod arena;
mod arena_checkpoint;
mod arena_detail;
mod arena_native;
mod arena_placement;
mod arena_playback;
mod arena_range;
mod arena_ui;
mod hook;
mod mem;
mod native;
mod native_replay;
mod replay;
mod skill;
mod symbols;
mod ui;
mod workbench;

const MOD_ID: &str = "tfm2_ingame_lab";
static LOG: OnceLock<Mutex<File>> = OnceLock::new();
static REPLAYS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn log(args: std::fmt::Arguments<'_>) {
    if let Some(file) = LOG.get() {
        let mut file = file.lock().unwrap_or_else(|err| err.into_inner());
        let _ = writeln!(file, "{args}");
        let _ = file.flush();
    }
}

pub(crate) fn handle_replay(src: usize, dst: usize) {
    let hit = REPLAYS.fetch_add(1, Ordering::Relaxed) + 1;
    let (Some(original), Some(clone)) = (replay::read(src), replay::read(dst)) else {
        log(format_args!("A hit={hit} read=failed"));
        return;
    };
    let owners_separate = src != dst && original.owns_separate_rosters(&clone);
    log(format_args!(
        "A hit={hit} id={} seed={} tick={} brief={} version={:?} blue_team={} red_team={} blue={:?} red={:?} equal={} separate_rosters={owners_separate}",
        clone.id, clone.seed, clone.tick, clone.brief, clone.version, clone.blue_team,
        clone.red_team, clone.blue, clone.red, original.same_input(&clone),
    ));
    if owners_separate && original.same_input(&clone) && clone.is_playable() {
        skill::clear();
        match ui::take_request() {
            Some(ui::Request::Seed(seed)) => {
                let applied = replay::write_seed(dst, seed);
                log(format_args!(
                    "B hit={hit} id={} original_seed={} requested_seed={seed} applied={applied}",
                    clone.id, original.seed,
                ));
            }
            Some(ui::Request::Skill(settings)) => skill::start(&clone, dst, settings),
            None => {}
        }
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, buffer: *mut u16, len: u32) -> u32;
}

fn module_dir() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;

    let mut module = 0;
    let mut buffer = [0u16; 1024];
    unsafe {
        if GetModuleHandleExW(0x06, module_dir as *const () as *const u16, &mut module) == 0 {
            return None;
        }
        let len = GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) as usize;
        if len == 0 || len >= buffer.len() {
            return None;
        }
        PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len])).parent().map(Into::into)
    }
}

fn pin_module() -> bool {
    let mut module = 0;
    unsafe { GetModuleHandleExW(0x05, pin_module as *const () as *const u16, &mut module) != 0 }
}

struct Ext { show_controls: bool, enable_skill: bool, arena: bool }

impl StableExtension for Ext {
    fn post_update(&self, ctx: &mut StableClient<'_>, _dt: u64) {
        static FRAMES: AtomicU64 = AtomicU64::new(0);
        static INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        // UI 경로 전용 위치에 post_update에서 한 번만 설치한다.
        if FRAMES.fetch_add(1, Ordering::Relaxed) == 4 {
            if self.arena {
                let result = catch_unwind(AssertUnwindSafe(arena_native::install));
                match result {
                    Ok(Ok(())) => {
                        INSTALLED.store(true, Ordering::Release);
                        log(format_args!("arena hooks installed"));
                    }
                    Ok(Err(reason)) => log(format_args!("arena hook failure: {reason}")),
                    Err(_) => log(format_args!("arena hook panic")),
                }
            } else {
            let result = catch_unwind(AssertUnwindSafe(hook::install));
            match result {
                Ok(Ok(mode)) => {
                    INSTALLED.store(true, Ordering::Release);
                    log(format_args!("A hook=installed mode={mode}"));
                }
                Ok(Err(reason)) => log(format_args!("A hook=failed reason={reason}")),
                Err(_) => log(format_args!("A hook=failed reason=panic")),
            }
            }
        }
        if INSTALLED.load(Ordering::Acquire) {
            if self.arena {
                arena_ui::update(ctx);
                native_replay::update(ctx);
            } else if self.show_controls {
                ui::update(ctx, self.enable_skill);
            }
        }
    }
}

fn open_log(dir: &std::path::Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(dir.join("ingame_lab.log"))
}

// cfg = 첫 단어가 모드(`Arena` | `A` | `Lab` | `Skill`), 뒤에 `log` 가 있으면 기록을 켠다.
// 배포 기본값 `Arena` 는 기록하지 않는다. 시험 모드(A·Lab·Skill)는 기록이 목적이라 항상 켠다.
// 기록 파일을 못 열어도 기능 등록은 그대로 한다(v0.7.1 까지는 기록 실패 = 기능 전체 꺼짐).
fn init(_host: &StableHost) -> StableMod {
    let mut module = StableMod::new(MOD_ID);
    let Some(dir) = module_dir() else { return module };
    let settings = fs::read_to_string(dir.join("config").join("ingame_lab.cfg")).unwrap_or_default();
    let mut words = settings.split_whitespace();
    let (show_controls, enable_skill, arena) = match words.next() {
        Some("A") => (false, false, false),
        Some("Lab") => (true, false, false),
        Some("Skill") => (true, true, false),
        Some("Arena") => (false, false, true),
        _ => return module,
    };
    let want_log = !arena || words.any(|word| word.eq_ignore_ascii_case("log"));
    if want_log {
        if let Ok(file) = open_log(&dir) {
            let _ = LOG.set(Mutex::new(file));
        }
    }
    log(format_args!("A start pid={} mod={} controls={show_controls} skill={enable_skill} arena={arena}", std::process::id(), env!("CARGO_PKG_VERSION")));
    module.set_extension(Ext { show_controls, enable_skill, arena });
    if arena {
        module.add_player_input_ai(arena::Input);
        module.set_match_hook(arena::Match);
    } else if enable_skill {
        module.add_player_input_ai(skill::Input);
        module.set_match_hook(skill::Match);
    }
    module
}

declare_stable_mod!(init);
