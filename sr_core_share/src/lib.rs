//! sr_core_share — Summoner's Rift 의 맵 엔진 사본(core-N.dll)을 「템플릿 공유 + 쓰기 시 복사 뷰」로 대신 올리는 시험 모드 (2026-12-02 · 개인 시험용).
//!
//! 협곡 dll 의 IAT 중 kernel32 `LoadLibraryW`·`GetProcAddress`·`FreeLibrary`·`VirtualProtect` 칸만 바꾼다(협곡 바이너리는 그대로).
//! - core-N.dll 로드 요청 → (첫 요청 때 템플릿을 만들고) 템플릿의 COW 뷰를 돌려준다. 파일 내용이 템플릿과 다르거나 실패하면 원래 LoadLibraryW.
//! - 뷰 핸들에 대한 GetProcAddress/FreeLibrary 는 우리가 처리, 나머지는 원래 함수.
//! - 뷰 주소에 대한 VirtualProtect 의 RW/RWX 요청은 쓰기 시 복사 보호로 바꿔 준다(COW 뷰는 RW 를 못 받는다).
//! 설정: 모드 폴더 `sr_core_share.cfg` 의 `share=0` 이면 가로채기·기록만(원래 동작). 기록 = `sr_core_share.log`.
//! 안전: 가로채기 본문 catch_unwind · 잠금 poison 무시 · 원래 함수는 우리 잠금 밖에서 부른다.
mod loader;
use mod_api_stable::{declare_stable_mod, LogLevel, StableClient, StableExtension, StableHost, StableMod};
use std::collections::HashMap;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

const MOD_ID: &str = "sr_core_share";
const SR_DLL: &str = "Summoner's Rift.dll";
const SCAN_SECS: u64 = 30;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, buf: *mut u16, size: u32) -> u32;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn GetCurrentThreadId() -> u32;
    fn GetTickCount64() -> u64;
    fn GetCurrentProcess() -> isize;
}
#[link(name = "psapi")]
extern "system" { fn QueryWorkingSetEx(p: isize, buf: *mut u8, cb: u32) -> i32; }

type LoadLibraryWFn = unsafe extern "system" fn(*const u16) -> usize;
type GetProcAddressFn = unsafe extern "system" fn(usize, *const u8) -> usize;
type FreeLibraryFn = unsafe extern "system" fn(usize) -> i32;
type VirtualProtectFn = unsafe extern "system" fn(*mut u8, usize, u32, *mut u32) -> i32;

static ORIG_LLW: AtomicUsize = AtomicUsize::new(0);
static ORIG_GPA: AtomicUsize = AtomicUsize::new(0);
static ORIG_FREE: AtomicUsize = AtomicUsize::new(0);
static ORIG_VP: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static SHARE: AtomicBool = AtomicBool::new(true);
static FRAME: AtomicU64 = AtomicU64::new(0);
static T0: AtomicU64 = AtomicU64::new(0);
static LOG_PATH: Mutex<Option<String>> = Mutex::new(None);

struct View { path: String, refs: u32 }
#[derive(Default)]
struct St {
    tmpl: Option<loader::Template>,
    tmpl_failed: bool,
    by_path: HashMap<String, usize>,
    views: HashMap<usize, View>,
    path_ok: HashMap<String, bool>,  // 경로별 파일 내용 = 템플릿?
    real: HashMap<usize, String>,    // 원래 LoadLibrary 로 올린 core(되돌아간 것)
    n_view: u64, n_real: u64, n_free: u64, n_vp_fix: u64, max_views: usize,
    load_us_view: u64, load_us_real: u64, check_us: u64,
    sample: Vec<(u64, Vec<u8>)>,     // 템플릿 파일의 표본 구간(오프셋, 바이트) + 길이는 tmpl.file_len
}
const SAMPLE_LEN: usize = 0x10000;
fn sample_of(file: &[u8]) -> Vec<(u64, Vec<u8>)> {
    let n = file.len();
    [0usize, n / 3, n * 2 / 3, n.saturating_sub(SAMPLE_LEN)].iter()
        .map(|&o| (o as u64, file[o.min(n)..(o + SAMPLE_LEN).min(n)].to_vec())).collect()
}
/// 길이 + 표본 4구간이 템플릿 파일과 같은가(파일 전체를 읽지 않는다)
fn sample_match(path: &str) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let (len, sample) = st(|s| (s.tmpl.as_ref().map_or(0, |t| t.file_len), s.sample.clone()));
    if sample.is_empty() { return false; }
    let Ok(mut f) = std::fs::File::open(path) else { return false };
    if f.metadata().map(|m| m.len() as usize).ok() != Some(len) { return false; }
    let mut buf = vec![0u8; SAMPLE_LEN];
    for (o, want) in &sample {
        if f.seek(SeekFrom::Start(*o)).is_err() { return false; }
        let b = &mut buf[..want.len()];
        if f.read_exact(b).is_err() || b != &want[..] { return false; }
    }
    true
}
static ST: Mutex<Option<St>> = Mutex::new(None);
fn st<R>(f: impl FnOnce(&mut St) -> R) -> R { let mut g = ST.lock().unwrap_or_else(|e| e.into_inner()); f(g.get_or_insert_with(St::default)) }

fn now_ms() -> u64 { unsafe { GetTickCount64() }.saturating_sub(T0.load(Ordering::Relaxed)) }
fn log(s: &str) {
    let p = LOG_PATH.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(p) = p { if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) { let _ = writeln!(f, "[{:>9}ms] {}", now_ms(), s); } }
}
fn wstr(p: *const u16) -> String {
    if p.is_null() { return String::new(); }
    let mut n = 0usize;
    unsafe { while n < 1024 && *p.add(n) != 0 { n += 1; } String::from_utf16_lossy(std::slice::from_raw_parts(p, n)) }
}
fn astr(p: *const u8) -> Option<String> {
    if (p as usize) < 0x10000 { return None; }
    let mut n = 0usize;
    unsafe { while n < 256 && *p.add(n) != 0 { n += 1; } Some(String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()) }
}
fn is_core_path(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.rsplit(['\\', '/']).next().map_or(false, |f| f.starts_with("core-") && f.ends_with(".dll"))
}
fn short(s: &str) -> &str { s.rsplit('\\').next().unwrap_or(s) }

// ───────── 가로채기 ─────────
/// core 경로를 뷰로 올려 본다. None = 원래 LoadLibraryW 로 가라.
fn try_view(path: &str) -> Option<usize> {
    if !SHARE.load(Ordering::Relaxed) { return None; }
    let key = path.to_ascii_lowercase();
    // 이미 올린 같은 경로 = 참조 +1 (LoadLibrary 의미 그대로)
    if let Some(b) = st(|s| { let b = s.by_path.get(&key).copied(); if let Some(b) = b { if let Some(v) = s.views.get_mut(&b) { v.refs += 1; } } b }) { return Some(b); }
    if st(|s| s.tmpl_failed) { return None; }
    let known = st(|s| s.path_ok.get(&key).copied());
    if known == Some(false) { return None; }
    // 빠른 길: 같은 폴더(slots-v1-<엔진 SHA256>)에서 이미 전체 대조를 통과한 파일이 있으면, 이 파일은 길이 + 표본 4구간(64KB씩)만 대조
    if known.is_none() && st(|s| s.tmpl.is_some()) {
        let dir = key.rsplit_once('\\').map(|x| x.0.to_string()).unwrap_or_default();
        let dir_ok = st(|s| s.path_ok.iter().any(|(p, ok)| *ok && p.rsplit_once('\\').map(|x| x.0) == Some(dir.as_str())));
        if dir_ok {
            let t0 = std::time::Instant::now();
            let ok = sample_match(path);
            st(|s| { s.path_ok.insert(key.clone(), ok); s.check_us += t0.elapsed().as_micros() as u64; });
            if !ok { log(&format!("표본 대조 불일치 → 원래 방식: {}", short(path))); return None; }
        }
    }
    let known = st(|s| s.path_ok.get(&key).copied());
    if known.is_none() || st(|s| s.tmpl.is_none()) {
        let file = std::fs::read(path).ok()?;
        st(|s| { if s.sample.is_empty() { s.sample = sample_of(&file); } });
        let made = st(|s| {
            if s.tmpl.is_none() && !s.tmpl_failed {
                match loader::build(&file) {
                    Ok(t) => { let m = format!("템플릿 생성: {} ({}B · 재배치 {} · 내보내기 {})", short(path), file.len(), t.relocs.len(), t.exports.len()); s.tmpl = Some(t); Some(m) }
                    Err(e) => { s.tmpl_failed = true; Some(format!("템플릿 실패 → 원래 방식: {}", e)) }
                }
            } else { None }
        });
        if let Some(m) = made { log(&m); }
        let ok = st(|s| s.tmpl.as_ref().map_or(false, |t| t.file_len == file.len() && t.file_hash == loader::fnv(&file)));
        st(|s| { s.path_ok.insert(key.clone(), ok); });
        if !ok { log(&format!("파일 내용이 템플릿과 다름 → 원래 방식: {}", short(path))); return None; }
    }
    let t0 = std::time::Instant::now();
    let r = st(|s| {
        let t = s.tmpl.as_ref()?;
        match loader::map_view(t) {
            Ok(b) => { s.views.insert(b, View { path: key.clone(), refs: 1 }); s.by_path.insert(key.clone(), b); s.n_view += 1; s.max_views = s.max_views.max(s.views.len()); Some(Ok(b)) }
            Err(e) => Some(Err(e)),
        }
    });
    let us = t0.elapsed().as_micros() as u64;
    match r {
        Some(Ok(b)) => {
            let (n, live) = st(|s| { s.load_us_view += us; (s.n_view, s.views.len()) });
            if n <= 10 || n % 50 == 0 { log(&format!("뷰 #{} live={} base={:x} {}µs tid={} {}", n, live, b, us, unsafe { GetCurrentThreadId() }, short(path))); }
            Some(b)
        }
        Some(Err(e)) => { log(&format!("뷰 실패 → 원래 방식: {} ({})", e, short(path))); None }
        None => None,
    }
}
unsafe extern "system" fn hook_llw(path: *const u16) -> usize {
    let s = wstr(path);
    if is_core_path(&s) {
        if let Ok(Some(b)) = catch_unwind(AssertUnwindSafe(|| try_view(&s))) { return b; }
        let t0 = std::time::Instant::now();
        let orig: LoadLibraryWFn = std::mem::transmute(ORIG_LLW.load(Ordering::Relaxed));
        let h = orig(path);
        let us = t0.elapsed().as_micros() as u64;
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let n = st(|st| { st.real.insert(h, s.clone()); st.n_real += 1; st.load_us_real += us; st.n_real });
            if n <= 10 || n % 50 == 0 { log(&format!("원래 LoadLibrary #{} {}µs {}", n, us, short(&s))); }
        }));
        return h;
    }
    let orig: LoadLibraryWFn = std::mem::transmute(ORIG_LLW.load(Ordering::Relaxed));
    orig(path)
}
unsafe extern "system" fn hook_gpa(module: usize, name: *const u8) -> usize {
    if let Ok(Some(r)) = catch_unwind(AssertUnwindSafe(|| {
        st(|s| {
            if !s.views.contains_key(&module) { return None; }
            let t = s.tmpl.as_ref()?;
            Some(astr(name).map_or(0, |n| loader::export(t, module, &n)))
        })
    })) { return r; }
    let orig: GetProcAddressFn = std::mem::transmute(ORIG_GPA.load(Ordering::Relaxed));
    orig(module, name)
}
unsafe extern "system" fn hook_free(module: usize) -> i32 {
    if let Ok(Some(r)) = catch_unwind(AssertUnwindSafe(|| {
        let out = st(|s| {
            let v = s.views.get_mut(&module)?;
            v.refs = v.refs.saturating_sub(1);
            if v.refs > 0 { return Some((1, None)); }
            let v = s.views.remove(&module)?;
            s.by_path.remove(&v.path);
            s.n_free += 1;
            let ok = s.tmpl.as_ref().map_or(false, |t| loader::unmap_view(t, module));
            Some((ok as i32, Some((s.n_free, s.views.len(), v.path))))
        });
        if let Some((_, Some((n, live, p)))) = &out { if *n <= 10 || n % 50 == 0 { log(&format!("뷰 해제 #{} live={} {}", n, live, short(p))); } }
        out.map(|x| x.0)
    })) { return r; }
    let _ = catch_unwind(AssertUnwindSafe(|| st(|s| { if s.real.remove(&module).is_some() { s.n_free += 1; } })));
    let orig: FreeLibraryFn = std::mem::transmute(ORIG_FREE.load(Ordering::Relaxed));
    orig(module)
}
unsafe extern "system" fn hook_vp(addr: *mut u8, size: usize, prot: u32, old: *mut u32) -> i32 {
    let mut p = prot;
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let a = addr as usize;
        let inside = st(|s| { let sz = s.tmpl.as_ref().map_or(0, |t| t.image_size); s.views.keys().any(|&b| a >= b && a < b + sz) });
        if inside {
            let np = match prot { 0x04 => 0x08, 0x40 => 0x80, x => x };
            if np != prot {
                p = np;
                let n = st(|s| { s.n_vp_fix += 1; s.n_vp_fix });
                if n <= 10 { log(&format!("VirtualProtect 뷰 주소 {:x}+{:x} 보호 {:#x} → {:#x}", a, size, prot, np)); }
            }
        }
    }));
    let orig: VirtualProtectFn = std::mem::transmute(ORIG_VP.load(Ordering::Relaxed));
    orig(addr, size, p, old)
}

// ───────── IAT 교체 ─────────
unsafe fn rd32(a: usize) -> u32 { std::ptr::read_unaligned(a as *const u32) }
unsafe fn rd64(a: usize) -> u64 { std::ptr::read_unaligned(a as *const u64) }
unsafe fn cstr_at(a: usize) -> String { astr(a as *const u8).unwrap_or_default() }
unsafe fn patch_iat(base: usize) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let pe = base + rd32(base + 0x3c) as usize;
    let imp_rva = rd32(pe + 0x18 + 0x70 + 8) as usize;
    if imp_rva == 0 { return out; }
    let mut d = base + imp_rva;
    loop {
        let oft = rd32(d) as usize; let name = rd32(d + 12) as usize; let ft = rd32(d + 16) as usize;
        if name == 0 && ft == 0 { break; }
        let dll = cstr_at(base + name).to_ascii_lowercase();
        if dll.starts_with("kernel32") {
            let mut k = 0usize;
            loop {
                let ent = rd64(base + if oft != 0 { oft } else { ft } + k * 8);
                if ent == 0 { break; }
                if ent >> 63 == 0 {
                    let fname = cstr_at(base + (ent as usize & 0x7fff_ffff) + 2);
                    let sel: Option<(usize, &AtomicUsize)> = match fname.as_str() {
                        "LoadLibraryW" => Some((hook_llw as usize, &ORIG_LLW)),
                        "GetProcAddress" => Some((hook_gpa as usize, &ORIG_GPA)),
                        "FreeLibrary" => Some((hook_free as usize, &ORIG_FREE)),
                        "VirtualProtect" => Some((hook_vp as usize, &ORIG_VP)),
                        _ => None,
                    };
                    if let Some((hook, slot)) = sel {
                        let cell = (base + ft + k * 8) as *mut u64;
                        let cur = std::ptr::read_volatile(cell) as usize;
                        if cur != hook {
                            slot.store(cur, Ordering::SeqCst);
                            let mut old = 0u32;
                            let ok = VirtualProtect(cell as *mut u8, 8, 0x04, &mut old) != 0;
                            if ok { std::ptr::write_volatile(cell, hook as u64); VirtualProtect(cell as *mut u8, 8, old, &mut old); }
                            out.push((fname, ok));
                        }
                    }
                }
                k += 1;
            }
        }
        d += 20;
    }
    out
}
fn try_install() -> bool {
    if INSTALLED.load(Ordering::Relaxed) { return true; }
    let name: Vec<u16> = SR_DLL.encode_utf16().chain(Some(0)).collect();
    let base = unsafe { GetModuleHandleW(name.as_ptr()) };
    if base == 0 { return false; }
    let r = unsafe { patch_iat(base) };
    let all = ["LoadLibraryW", "GetProcAddress", "FreeLibrary", "VirtualProtect"].iter().all(|n| r.iter().any(|(f, ok)| f == n && *ok));
    if !all {
        // 일부만 바뀌면 뷰 핸들이 원래 GetProcAddress/FreeLibrary 로 새어 나갈 수 있다 → 공유 끔(기록만)
        SHARE.store(false, Ordering::SeqCst);
    }
    INSTALLED.store(true, Ordering::SeqCst);
    log(&format!("설치: {} base={:x} IAT {:?} → 공유={}", SR_DLL, base, r, SHARE.load(Ordering::Relaxed)));
    std::thread::Builder::new().name("sr_core_share_scan".into()).spawn(scanner).ok();
    true
}

// ───────── 주기 통계(실제 메모리) ─────────
fn scanner() {
    loop {
        std::thread::sleep(std::time::Duration::from_secs(SCAN_SECS));
        let _ = catch_unwind(AssertUnwindSafe(scan_once));
    }
}
fn scan_once() {
    // 뷰 목록을 잡은 채로 조회(해제와 겹치지 않게) — QueryWorkingSetEx 는 빠르다
    let line = st(|s| {
        let Some(t) = s.tmpl.as_ref() else { return format!("SCAN 뷰 없음 · 원래 방식 로드 {}", s.n_real) };
        let Some((dva, dsz)) = loader::data_range(t) else { return "SCAN data 없음".into() };
        let n = (dsz + 0xfff) / 0x1000;
        let (mut v, mut sh, mut pr) = (0u64, 0u64, 0u64);
        let mut buf = vec![0u64; n * 2];
        for &b in s.views.keys() {
            for k in 0..n { buf[k * 2] = (b + dva + k * 0x1000) as u64; buf[k * 2 + 1] = 0; }
            unsafe { QueryWorkingSetEx(GetCurrentProcess(), buf.as_mut_ptr() as *mut u8, (buf.len() * 8) as u32); }
            for k in 0..n { let a = buf[k * 2 + 1]; if a & 1 != 0 { v += 1; if (a >> 15) & 1 != 0 { sh += 1 } else { pr += 1 } } }
        }
        let nv = s.views.len() as u64;
        format!("SCAN 뷰 live={} (누적 {} · 해제 {} · 최대 {}) 원래방식 {} | .data 상주 {} · 공유 {} · 사본고유 {} = {:.1}MB (원래 방식이면 약 {:.0}MB) | 로드 평균 뷰 {}µs(+파일대조 {}µs) / 원래 {}µs | VP보정 {}",
            nv, s.n_view, s.n_free, s.max_views, s.n_real, v, sh, pr, pr as f64 * 4.0 / 1024.0, nv as f64 * dsz as f64 / 1048576.0,
            if s.n_view > 0 { s.load_us_view / s.n_view } else { 0 }, if s.n_view > 0 { s.check_us / s.n_view } else { 0 },
            if s.n_real > 0 { s.load_us_real / s.n_real } else { 0 }, s.n_vp_fix)
    });
    log(&line);
}

// ───────── 모드 진입 ─────────
struct Ext;
impl StableExtension for Ext {
    fn post_update(&self, _ctx: &mut StableClient<'_>, _dt: u64) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let f = FRAME.fetch_add(1, Ordering::Relaxed);
            if !INSTALLED.load(Ordering::Relaxed) && f % 30 == 0 { try_install(); }
        }));
    }
}
fn mod_dir() -> Option<String> {
    let mut h = 0usize;
    unsafe {
        if GetModuleHandleExW(0x4 | 0x2, mod_dir as *const u16, &mut h) == 0 { return None; }
        let mut buf = [0u16; 520];
        let n = GetModuleFileNameW(h, buf.as_mut_ptr(), 520) as usize;
        let p = String::from_utf16_lossy(&buf[..n.min(520)]);
        p.rfind('\\').map(|i| p[..i].to_string())
    }
}
fn init(host: &StableHost) -> StableMod {
    T0.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    if let Some(d) = mod_dir() {
        *LOG_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(r"{}\sr_core_share.log", d));
        if let Ok(c) = std::fs::read_to_string(format!(r"{}\sr_core_share.cfg", d)) {
            for l in c.lines() { let l = l.trim(); if l.starts_with("share") && l.ends_with('0') { SHARE.store(false, Ordering::SeqCst); } }
        }
    }
    let v = host.game_version();
    log(&format!("INIT sr_core_share 0.1.0 · game {}.{}.{} abi={} · 공유={}", v.major, v.minor, v.patch, host.abi_level(), SHARE.load(Ordering::Relaxed)));
    host.log(LogLevel::Info, "sr_core_share 0.1.0 (시험)");
    let _ = catch_unwind(AssertUnwindSafe(try_install));
    let mut d = StableMod::new(MOD_ID);
    d.set_extension(Ext);
    d
}
declare_stable_mod!(init);
