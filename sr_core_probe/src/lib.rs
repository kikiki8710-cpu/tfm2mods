//! sr_core_probe — Summoner's Rift 의 맵 엔진 사본(core-N.dll) 관리를 IAT 가로채기로 **기록만** 하는 시험 모드 (2026-12-02 · 개인 시험용).
//!
//! 1. 「Summoner's Rift.dll」 의 가져오기 표(IAT) 중 kernel32 `LoadLibraryW`·`LoadLibraryA`·`GetProcAddress`·`FreeLibrary` 칸을
//!    우리 함수로 바꾼다. 우리 함수는 원래 함수를 그대로 부르고 결과만 기록한다(동작 변경 없음).
//! 2. 별도 스레드가 30초마다 살아 있는 core 사본들의 쓰기 가능 섹션(.data 22MB)을 4KB 페이지 단위로 비교한다:
//!    0 페이지 · 파일 초기값 그대로인 페이지 · 0 아닌 서로 다른 내용 수 · 모든 사본에서 같은 위치 수.
//!    → 「맵 준비가 끝난 템플릿을 공유하고 바뀐 페이지만 따로」 방식의 효과를 실측으로 가늠한다.
//! 안전: 모든 가로채기 본문은 catch_unwind · 잠금은 poison 무시 · 사본을 읽을 땐 GetModuleHandleExW 로 참조를 잡아 언로드를 막는다.
use mod_api_stable::{declare_stable_mod, LogLevel, StableClient, StableExtension, StableHost, StableMod};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

const MOD_ID: &str = "sr_core_probe";
const SR_DLL: &str = "Summoner's Rift.dll";
const SCAN_SECS: u64 = 30;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, buf: *mut u16, size: u32) -> u32;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FreeLibrary(h: usize) -> i32;
    fn GetCurrentThreadId() -> u32;
    fn GetTickCount64() -> u64;
}

type LoadLibraryWFn = unsafe extern "system" fn(*const u16) -> usize;
type LoadLibraryAFn = unsafe extern "system" fn(*const u8) -> usize;
type GetProcAddressFn = unsafe extern "system" fn(usize, *const u8) -> usize;
type FreeLibraryFn = unsafe extern "system" fn(usize) -> i32;

static ORIG_LLW: AtomicUsize = AtomicUsize::new(0);
static ORIG_LLA: AtomicUsize = AtomicUsize::new(0);
static ORIG_GPA: AtomicUsize = AtomicUsize::new(0);
static ORIG_FREE: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicU64 = AtomicU64::new(0);
static T0: AtomicU64 = AtomicU64::new(0);

struct CoreInfo { path: String, loaded_ms: u64, tid: u32 }
#[derive(Default)]
struct State {
    cores: HashMap<usize, CoreInfo>,
    loads: u64, frees: u64, other_loads: u64, max_live: usize,
    gpa: HashMap<String, u64>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
static LOG_PATH: Mutex<Option<String>> = Mutex::new(None);

fn now_ms() -> u64 { unsafe { GetTickCount64() }.saturating_sub(T0.load(Ordering::Relaxed)) }
fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(State::default))
}
fn log(s: &str) {
    let p = LOG_PATH.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(p) = p {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = writeln!(f, "[{:>9}ms] {}", now_ms(), s);
        }
    }
}
fn wstr(p: *const u16) -> String {
    if p.is_null() { return String::new(); }
    let mut n = 0usize;
    unsafe { while n < 1024 && *p.add(n) != 0 { n += 1; } String::from_utf16_lossy(std::slice::from_raw_parts(p, n)) }
}
fn astr(p: *const u8) -> String {
    if (p as usize) < 0x10000 { return format!("#ord{}", p as usize); }
    let mut n = 0usize;
    unsafe { while n < 256 && *p.add(n) != 0 { n += 1; } String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned() }
}
fn is_core_path(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.rsplit(['\\', '/']).next().map_or(false, |f| f.starts_with("core-") && f.ends_with(".dll"))
}

// ───────── 가로채기 함수(원래 함수 그대로 부르고 기록만) ─────────
unsafe extern "system" fn hook_llw(path: *const u16) -> usize {
    let orig: LoadLibraryWFn = std::mem::transmute(ORIG_LLW.load(Ordering::Relaxed));
    let h = orig(path);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let s = wstr(path);
        if is_core_path(&s) {
            let (n, live) = with_state(|st| {
                st.loads += 1;
                st.cores.insert(h, CoreInfo { path: s.clone(), loaded_ms: now_ms(), tid: GetCurrentThreadId() });
                st.max_live = st.max_live.max(st.cores.len());
                (st.loads, st.cores.len())
            });
            if n <= 20 || n % 50 == 0 { log(&format!("LOAD #{} live={} h={:x} tid={} {}", n, live, h, GetCurrentThreadId(), s.rsplit('\\').next().unwrap_or(""))); }
        } else {
            with_state(|st| st.other_loads += 1);
            log(&format!("LoadLibraryW(기타) {} -> {:x}", s, h));
        }
    }));
    h
}
unsafe extern "system" fn hook_lla(path: *const u8) -> usize {
    let orig: LoadLibraryAFn = std::mem::transmute(ORIG_LLA.load(Ordering::Relaxed));
    let h = orig(path);
    let _ = catch_unwind(AssertUnwindSafe(|| log(&format!("LoadLibraryA {} -> {:x}", astr(path), h))));
    h
}
unsafe extern "system" fn hook_gpa(module: usize, name: *const u8) -> usize {
    let orig: GetProcAddressFn = std::mem::transmute(ORIG_GPA.load(Ordering::Relaxed));
    let r = orig(module, name);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let is_core = with_state(|st| st.cores.contains_key(&module));
        if is_core {
            let nm = astr(name);
            with_state(|st| *st.gpa.entry(nm).or_insert(0) += 1);
        }
    }));
    r
}
unsafe extern "system" fn hook_free(module: usize) -> i32 {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let info = with_state(|st| {
            st.cores.remove(&module).map(|c| { st.frees += 1; (st.frees, st.cores.len(), c) })
        });
        if let Some((n, live, c)) = info {
            if n <= 20 || n % 50 == 0 {
                log(&format!("FREE #{} live={} h={:x} 수명={}ms 로드tid={} {}", n, live, module, now_ms().saturating_sub(c.loaded_ms), c.tid, c.path.rsplit('\\').next().unwrap_or("")));
            }
        }
    }));
    let orig: FreeLibraryFn = std::mem::transmute(ORIG_FREE.load(Ordering::Relaxed));
    orig(module)
}

// ───────── IAT 교체 ─────────
unsafe fn rd32(a: usize) -> u32 { std::ptr::read_unaligned(a as *const u32) }
unsafe fn rd64(a: usize) -> u64 { std::ptr::read_unaligned(a as *const u64) }
unsafe fn cstr_at(a: usize) -> String { astr(a as *const u8) }

/// 모듈 IAT 에서 kernel32 의 지정 함수 칸을 찾아 교체. 반환 = (이름, 교체 여부) 목록.
unsafe fn patch_iat(base: usize) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let pe = base + rd32(base + 0x3c) as usize;
    let imp_rva = rd32(pe + 0x18 + 0x70 + 8) as usize; // OptionalHeader64 DataDirectory[1].VirtualAddress
    if imp_rva == 0 { return out; }
    let mut d = base + imp_rva;
    loop {
        let oft = rd32(d) as usize; let name = rd32(d + 12) as usize; let ft = rd32(d + 16) as usize;
        if name == 0 && ft == 0 { break; }
        let dll = cstr_at(base + name).to_ascii_lowercase();
        if dll.starts_with("kernel32") || dll.contains("libraryloader") {
            let mut k = 0usize;
            loop {
                let ent = rd64(base + if oft != 0 { oft } else { ft } + k * 8);
                if ent == 0 { break; }
                if ent >> 63 == 0 {
                    let fname = cstr_at(base + (ent as usize & 0x7fff_ffff) + 2);
                    let (hook, slot): (usize, &AtomicUsize) = match fname.as_str() {
                        "LoadLibraryW" => (hook_llw as usize, &ORIG_LLW),
                        "LoadLibraryA" => (hook_lla as usize, &ORIG_LLA),
                        "GetProcAddress" => (hook_gpa as usize, &ORIG_GPA),
                        "FreeLibrary" => (hook_free as usize, &ORIG_FREE),
                        _ => { k += 1; continue; }
                    };
                    let cell = (base + ft + k * 8) as *mut u64;
                    let cur = std::ptr::read_volatile(cell) as usize;
                    if cur == hook { out.push((fname, true)); k += 1; continue; }
                    slot.store(cur, Ordering::SeqCst); // 원래 주소를 먼저 저장한 뒤 칸을 바꾼다
                    let mut old = 0u32;
                    let ok = VirtualProtect(cell as *mut u8, 8, 0x04, &mut old) != 0;
                    if ok {
                        std::ptr::write_volatile(cell, hook as u64);
                        VirtualProtect(cell as *mut u8, 8, old, &mut old);
                    }
                    out.push((format!("{}@{}", fname, dll), ok));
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
    INSTALLED.store(true, Ordering::SeqCst);
    log(&format!("설치: {} base={:x} IAT 교체 {:?}", SR_DLL, base, r));
    // 이미 올라와 있던 core 사본(우리보다 먼저 로드된 것)도 목록에 넣는다
    let pre = existing_cores();
    let n = pre.len();
    with_state(|st| { for (h, p) in pre { st.cores.entry(h).or_insert(CoreInfo { path: p, loaded_ms: 0, tid: 0 }); } st.max_live = st.max_live.max(st.cores.len()); });
    log(&format!("설치 시점에 이미 올라온 core 사본 {}개", n));
    std::thread::Builder::new().name("sr_core_probe_scan".into()).spawn(scanner).ok();
    true
}

/// 프로세스에 올라온 core-N.dll 목록(경로). psapi 없이 PEB 대신 EnumProcessModules 를 쓴다.
fn existing_cores() -> Vec<(usize, String)> {
    #[link(name = "psapi")]
    extern "system" { fn EnumProcessModules(p: isize, m: *mut usize, cb: u32, need: *mut u32) -> i32; }
    #[link(name = "kernel32")]
    extern "system" { fn GetCurrentProcess() -> isize; }
    let mut v = vec![0usize; 8192]; let mut need = 0u32;
    unsafe { EnumProcessModules(GetCurrentProcess(), v.as_mut_ptr(), (v.len() * 8) as u32, &mut need); }
    let n = (need as usize / 8).min(v.len());
    let mut out = Vec::new();
    for &h in &v[..n] {
        let mut buf = [0u16; 520];
        let k = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), 520) } as usize;
        let p = String::from_utf16_lossy(&buf[..k.min(520)]);
        if is_core_path(&p) { out.push((h, p)); }
    }
    out
}

// ───────── 페이지 비교 스레드 ─────────
fn fx(data: &[u8]) -> (u64, bool) {
    let mut h: u64 = 0xcbf29ce484222325; let mut any = 0u64;
    for c in data.chunks_exact(8) {
        let w = u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
        any |= w;
        h = (h.rotate_left(5) ^ w).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    (h, any == 0)
}
/// 쓰기 가능 섹션 중 가장 큰 것(= .data) (RVA, 가상 크기, 파일 원본 크기, 파일 오프셋)
unsafe fn data_section(base: usize) -> Option<(usize, usize, usize, usize)> {
    let pe = base + rd32(base + 0x3c) as usize;
    let nsec = std::ptr::read_unaligned((pe + 6) as *const u16) as usize;
    let opt = std::ptr::read_unaligned((pe + 20) as *const u16) as usize;
    let mut best = None;
    for s in 0..nsec {
        let o = pe + 24 + opt + s * 40;
        let vsz = rd32(o + 8) as usize; let va = rd32(o + 12) as usize; let rsz = rd32(o + 16) as usize; let rptr = rd32(o + 20) as usize;
        let ch = rd32(o + 36);
        if ch & 0x8000_0000 != 0 && best.map_or(true, |(_, b, _, _): (usize, usize, usize, usize)| vsz > b) { best = Some((va, vsz, rsz, rptr)); }
    }
    best
}
fn scanner() {
    let mut init_cache: Option<(String, Vec<u64>)> = None; // 파일 초기값 페이지 해시(0 은 0 페이지)
    loop {
        std::thread::sleep(std::time::Duration::from_secs(SCAN_SECS));
        let _ = catch_unwind(AssertUnwindSafe(|| scan_once(&mut init_cache)));
    }
}
fn scan_once(init_cache: &mut Option<(String, Vec<u64>)>) {
    let t = now_ms();
    let list: Vec<(usize, String)> = with_state(|st| st.cores.iter().map(|(h, c)| (*h, c.path.clone())).collect());
    let (loads, frees, max_live, gpa_n) = with_state(|st| (st.loads, st.frees, st.max_live, st.gpa.len()));
    if list.is_empty() { log(&format!("SCAN live=0 loads={} frees={}", loads, frees)); return; }
    let mut per_pos: Vec<(u64, bool)> = Vec::new(); // (첫 해시, 모두 같음)
    let mut distinct: HashSet<u64> = HashSet::new();
    let (mut pages, mut zero, mut unchanged, mut scanned) = (0u64, 0u64, 0u64, 0usize);
    for (h, path) in &list {
        // 참조를 잡아 언로드 방지(주소로 모듈 찾기 · 참조 +1)
        let mut pin = 0usize;
        if unsafe { GetModuleHandleExW(0x4, *h as *const u16, &mut pin) } == 0 || pin != *h { continue; }
        unsafe {
            if let Some((va, vsz, rsz, rptr)) = data_section(*h) {
                // 파일 초기값(첫 사본에서 1회): 같은 이미지라 모든 사본에 공통
                if init_cache.as_ref().map_or(true, |(p, _)| p.is_empty()) {
                    if let Ok(file) = std::fs::read(path) {
                        let npg = (vsz + 0xfff) / 0x1000;
                        let mut v = Vec::with_capacity(npg);
                        for p in 0..npg {
                            let mut pg = [0u8; 0x1000];
                            let o = p * 0x1000;
                            if o < rsz { let n = (rsz - o).min(0x1000); if rptr + o + n <= file.len() { pg[..n].copy_from_slice(&file[rptr + o..rptr + o + n]); } }
                            let (hh, z) = fx(&pg); v.push(if z { 0 } else { hh });
                        }
                        *init_cache = Some((path.clone(), v));
                    }
                }
                let npg = (vsz + 0xfff) / 0x1000;
                if per_pos.is_empty() { per_pos = vec![(0, true); npg]; }
                for p in 0..npg.min(per_pos.len()) {
                    let len = (vsz - p * 0x1000).min(0x1000);
                    let sl = std::slice::from_raw_parts((*h + va + p * 0x1000) as *const u8, len - len % 8);
                    let (hh, z) = fx(sl);
                    let key = if z { 0 } else { hh };
                    pages += 1;
                    if z { zero += 1; } else { distinct.insert(hh); }
                    if init_cache.as_ref().map_or(false, |(_, v)| v.get(p) == Some(&key)) { unchanged += 1; }
                    if scanned == 0 { per_pos[p].0 = key; } else if per_pos[p].0 != key { per_pos[p].1 = false; }
                }
                scanned += 1;
            }
            FreeLibrary(pin);
        }
    }
    let same_pos = per_pos.iter().filter(|x| x.1).count();
    let npg = per_pos.len().max(1);
    log(&format!("SCAN live={} scanned={} loads={} frees={} max_live={} gpa_names={} | pages={} zero={:.1}% 파일초기값그대로={:.1}% 0아닌서로다른내용={}쪽({:.1}MB · 지금방식 {:.0}MB) 모든사본같은위치={}/{}({:.1}MB) | {}ms",
        list.len(), scanned, loads, frees, max_live, gpa_n, pages,
        100.0 * zero as f64 / pages.max(1) as f64, 100.0 * unchanged as f64 / pages.max(1) as f64,
        distinct.len(), distinct.len() as f64 * 4.0 / 1024.0, pages as f64 * 4.0 / 1024.0,
        same_pos, npg, same_pos as f64 * 4.0 / 1024.0, now_ms().saturating_sub(t)));
    // GetProcAddress 이름별 횟수(처음 몇 번만 전체)
    static GPA_DUMPS: AtomicU64 = AtomicU64::new(0);
    if GPA_DUMPS.fetch_add(1, Ordering::Relaxed) < 3 {
        let mut v: Vec<(String, u64)> = with_state(|st| st.gpa.iter().map(|(k, v)| (k.clone(), *v)).collect());
        v.sort_by(|a, b| b.1.cmp(&a.1));
        log(&format!("GPA 상위 {:?}", &v[..v.len().min(40)]));
    }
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
    if let Some(d) = mod_dir() { *LOG_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(r"{}\sr_core_probe.log", d)); }
    let v = host.game_version();
    log(&format!("INIT sr_core_probe 0.0.1 · game {}.{}.{} abi={}", v.major, v.minor, v.patch, host.abi_level()));
    host.log(LogLevel::Info, "sr_core_probe 0.0.1 (기록 전용 시험)");
    let _ = catch_unwind(AssertUnwindSafe(try_install));
    let mut d = StableMod::new(MOD_ID);
    d.set_extension(Ext);
    d
}
declare_stable_mod!(init);
