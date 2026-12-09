use crate::arena::{Action, Aim, Cast, Scenario};
use std::fmt::Write as _;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const OPEN_FEATURE: u32 = 0x8039;
const CREATE_NO_WINDOW: u32 = 0x08000000;
static STARTED: Mutex<Option<Instant>> = Mutex::new(None);

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> usize;
    fn GetWindowThreadProcessId(window: usize, pid: *mut u32) -> u32;
    fn FindWindowW(class: *const u16, caption: *const u16) -> usize;
    fn PostMessageW(window: usize, message: u32, w: usize, l: isize) -> i32;
    fn AllowSetForegroundWindow(pid: u32) -> i32;
}

fn directory() -> Result<PathBuf, &'static str> {
    let game = std::env::current_exe().map_err(|_| "게임 경로를 찾지 못했습니다.")?;
    let root = game.parent().ok_or("게임 폴더를 찾지 못했습니다.")?;
    let bundled = crate::module_dir().map(|path| path.join("workbench"));
    let Some(bundled) = bundled.filter(|path| path.join("Workbench.exe").is_file()) else {
        return Ok(root.join("workbench"));
    };
    let installed = root.join("tfm2_ingame_lab_workbench");
    let prepare = || -> std::io::Result<()> {
        fs::create_dir_all(&installed)?;
        for name in ["Workbench.exe", "battle_lab.exe", "lab_worker.exe", "Microsoft.Web.WebView2.Core.dll",
            "Microsoft.Web.WebView2.WinForms.dll", "WebView2Loader.dll"]
        {
            let packaged = if name.ends_with(".dll") { format!("{name}.payload") } else { name.to_owned() };
            let source = fs::read(bundled.join(packaged))?;
            let target = installed.join(name);
            if fs::read(&target).as_ref().is_ok_and(|current| *current == source) { continue; }
            let staged = installed.join(format!("{name}.{}.new", std::process::id()));
            fs::write(&staged, source)?;
            fs::rename(staged, target)?;
        }
        Ok(())
    };
    prepare().map_err(|_| "전투 실험실 보조 프로그램을 준비하지 못했습니다.")?;
    Ok(installed)
}

fn json_quote(value: &str) -> String {
    let mut quoted = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\u{0}'..='\u{1f}' => { let _ = write!(quoted, "\\u{:04x}", u32::from(c)); }
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

pub(crate) fn snapshot(scenario: &Scenario, action: Action, dummy: usize) -> String {
    let position = |i: usize| {
        let (x, y) = scenario.units[i].pos;
        format!(r#""x":{x},"y":{y}"#)
    };
    let caster = &scenario.units[0];
    let dummies = scenario.units.iter().enumerate().skip(1).map(|(i, unit)| {
        let pos = position(i);
        format!(r#"{{"champ":{},"team":{},"hp":{},"level":{},{pos}}}"#,
            json_quote(&unit.name), unit.team, unit.hp, unit.level.max(1))
    }).collect::<Vec<_>>().join(",");
    let fallback = [Cast { tick: 120.min(scenario.end_tick.saturating_sub(1)), action, target: dummy, aim: Aim::Auto }];
    let casts = if scenario.casts.is_empty() { &fallback[..] } else { &scenario.casts };
    let min_level = casts.iter().map(|cast| cast.action.level()).max().unwrap_or(1);
    let steps = casts.iter().map(|cast| {
        let slot = cast.action as u8;
        let mode = match cast.aim { Aim::Auto => "auto", Aim::Target => "target", Aim::Position => "pos", Aim::Direction => "dir" };
        format!(r#"{{"t":{},"slot":{slot},"tg":{},"how":"{mode}"}}"#, cast.tick, cast.target)
    }).collect::<Vec<_>>().join(",");
    let level = if caster.level == 0 { min_level } else { caster.level };
    let pos = position(0);
    format!(r#"{{"champ":{},"level":{level},"me":{{{pos},"hp":{}}},"dummies":[{dummies}],"steps":[{steps}],"dist":14000,"end":{},"minion":{}}}"#,
        json_quote(&caster.name), caster.hp, scenario.end_tick, scenario.minions)
}

pub(crate) fn open(feature: usize, snapshot: &str) -> Result<(), &'static str> {
    let pid = std::process::id();
    let mut starting = STARTED.lock().unwrap_or_else(|e| e.into_inner());
    let dir = directory()?;
    let exe = dir.join("Workbench.exe");
    if !exe.is_file() { return Err("리플레이·규칙 도구가 설치되어 있지 않습니다."); }
    let caption: Vec<u16> = format!("TFM2 Battle Lab {pid}").encode_utf16().chain([0]).collect();
    let handle = unsafe { FindWindowW(std::ptr::null(), caption.as_ptr()) };
    if handle == 0 && starting.is_some_and(|last| last.elapsed() < Duration::from_secs(3)) { return Ok(()); }
    let transfer = dir.join(format!("skill-{pid}.json"));
    std::fs::write(&transfer, snapshot).map_err(|_| "스킬 설정을 전달하지 못했습니다.")?;
    if handle != 0 {
        let mut host_pid = 0;
        unsafe {
            GetWindowThreadProcessId(handle, &mut host_pid);
            AllowSetForegroundWindow(host_pid);
            if PostMessageW(handle, OPEN_FEATURE, feature, 0) != 0 { return Ok(()); }
        }
    }
    let mut owner_pid = 0;
    let owner = unsafe { GetForegroundWindow() };
    if owner == 0 || unsafe { GetWindowThreadProcessId(owner, &mut owner_pid) } == 0 || owner_pid != pid {
        return Err("게임 창을 선택한 뒤 다시 열어 주세요.");
    }
    let host = Command::new(exe).args([pid.to_string(), owner.to_string(), feature.to_string()])
        .current_dir(dir).creation_flags(CREATE_NO_WINDOW).spawn().map_err(|_| "전투 실험실을 실행하지 못했습니다.")?;
    unsafe { AllowSetForegroundWindow(host.id()); }
    *starting = Some(Instant::now());
    Ok(())
}
