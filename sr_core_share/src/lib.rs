//! sr_core_share — Summoner's Rift 의 맵 엔진 사본(core-N.dll)을 「템플릿 공유 + 쓰기 시 복사 뷰」로 대신 올리는 시험 모드 (2026-12-02 · 개인 시험용).
//!
//! 협곡 dll 의 IAT 중 kernel32 `LoadLibraryW`·`GetProcAddress`·`FreeLibrary`·`VirtualProtect` 칸만 바꾼다(협곡 바이너리는 그대로).
//! - core-N.dll 로드 요청 → (첫 요청 때 템플릿을 만들고) 템플릿의 COW 뷰를 돌려준다. 파일 내용이 템플릿과 다르거나 실패하면 원래 LoadLibraryW.
//! - 뷰 핸들에 대한 GetProcAddress/FreeLibrary 는 우리가 처리, 나머지는 원래 함수.
//! - 뷰 주소에 대한 VirtualProtect 의 RW/RWX 요청은 쓰기 시 복사 보호로 바꿔 준다(COW 뷰는 RW 를 못 받는다).
//! 설정: 모드 폴더 `sr_core_share.cfg` 의 `share=0` 이면 가로채기·기록만(원래 동작). 기록 = `sr_core_share.log`.
//! 안전: 가로채기 본문 catch_unwind · 잠금 poison 무시 · 원래 함수는 우리 잠금 밖에서 부른다.
mod loader;
mod park;
mod prof;
mod cap;
mod jobtrace;
mod reserve;
mod loscache;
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

struct View { path: String, refs: u32, seq: u64 }
static DIAG_ON: AtomicBool = AtomicBool::new(false); // 진단(처음 뷰 3개 페이지 추적) — 접힌 뷰를 읽으면 되살아나므로 기본 끔
const DIAG_N: u64 = 3;
/// 접어 두기(커밋 줄이기): 이 시간(ms) 이상 되살린 적 없는 뷰를 접는다 · 접기 검사 간격
static PARK_ON: AtomicBool = AtomicBool::new(true);
static PARK_AGE_MS: AtomicU64 = AtomicU64::new(15_000);
const PARK_EVERY_MS: u64 = 5_000;
#[derive(Default)]
struct St {
    tmpl: Option<&'static loader::Template>,
    api: Option<&'static loader::PhApi>,
    pdata: Vec<u8>,
    park: bool,
    tmpl_failed: bool,
    by_path: HashMap<String, usize>,
    views: HashMap<usize, View>,
    path_ok: HashMap<String, bool>,  // 경로별 파일 내용 = 템플릿?
    real: HashMap<usize, String>,    // 원래 LoadLibrary 로 올린 core(되돌아간 것)
    n_view: u64, n_real: u64, n_free: u64, n_vp_fix: u64, max_views: usize,
    load_us_view: u64, load_us_real: u64, check_us: u64,
    diag_tmpl_view: usize,           // 진단용: 아무도 안 쓰는 템플릿 뷰(내용 비교 기준)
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
    if !INSTALLED.load(Ordering::Acquire) || !SHARE.load(Ordering::Relaxed) { return None; }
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
                    Ok(t) => {
                        let t: &'static loader::Template = Box::leak(Box::new(t));
                        if prof::ON.load(Ordering::Relaxed) {
                            // 열쇠 사양 = 레지스터 사용 4비트 | 스택 인자 수<<4 (디스어셈 추정 · _tmp\sr074v2 2026-12-02)
                            let r = prof::patch_template(t, &[(0x17780, "in:nav_search_entry", 0xF | 1 << 4), (0x1aaa0, "in:nav_search_body", 0xF), (0x10390, "in:nav_motion_step", 0xE | 3 << 4),
                                (0x24d20, "in:vision_24d20", 0xF | 1 << 4), (0x25240, "in:vision_25240", 0x7)]);
                            log(&r);
                        }
                        let tview = loader::map_readonly(t);
                        s.diag_tmpl_view = tview;
                        // 접어 두기: 예약 자리 API(Win10 1803+) + 비교 기준 뷰가 있으면 켠다
                        let mut pm = String::from("접어 두기 끔(설정)");
                        if PARK_ON.load(Ordering::Relaxed) {
                            match (loader::ph_api(), tview) {
                                (Some(a), tv) if tv != 0 => {
                                    let a: &'static loader::PhApi = Box::leak(Box::new(a));
                                    park::init(t, a, tv);
                                    s.api = Some(a); s.pdata = loader::pdata_bytes(t, &file); s.park = !s.pdata.is_empty() || t.pdata.1 == 0;
                                    pm = format!("접어 두기 켬(나이 {}ms · 예외표 {}B)", PARK_AGE_MS.load(Ordering::Relaxed), s.pdata.len());
                                }
                                (None, _) => pm = "접어 두기 불가: VirtualAlloc2/MapViewOfFile3 없음 → 쓰기 시 복사 뷰만".into(),
                                _ => pm = "접어 두기 불가: 비교 기준 뷰 실패 → 쓰기 시 복사 뷰만".into(),
                            }
                        }
                        let m = format!("템플릿 생성: {} ({}B · 재배치 {} · 내보내기 {}) · {}", short(path), file.len(), t.relocs.len(), t.exports.len(), pm);
                        s.tmpl = Some(t); Some(m)
                    }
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
        let t = s.tmpl?;
        // 접어 두기 켜짐 → 예약 자리 뷰(park 에 등록) · 아니면/실패하면 쓰기 시 복사 뷰
        let made: Result<usize, String> = match (s.park, s.api) {
            (true, Some(a)) => match loader::ph_create(t, a, &s.pdata) {
                Ok(v) => { let b = v.base; match park::add(v) { Some(_) => Ok(b), None => Err("park 칸 없음".into()) } }
                Err(e) => Err(e),
            },
            _ => loader::map_view(t),
        }.or_else(|_| loader::map_view(t));
        match made {
            Ok(b) => { s.n_view += 1; s.views.insert(b, View { path: key.clone(), refs: 1, seq: s.n_view }); s.by_path.insert(key.clone(), b); s.max_views = s.max_views.max(s.views.len()); Some(Ok(b)) }
            Err(e) => Some(Err(e)),
        }
    });
    let us = t0.elapsed().as_micros() as u64;
    match r {
        Some(Ok(b)) => {
            let (n, live) = st(|s| { s.load_us_view += us; (s.n_view, s.views.len()) });
            if n <= 10 || n % 50 == 0 { log(&format!("뷰 #{} live={} base={:x} {}µs tid={} {}", n, live, b, us, unsafe { GetCurrentThreadId() }, short(path))); }
            if DIAG_ON.load(Ordering::Relaxed) && n <= DIAG_N {
                // 진단: 만든 직후부터 5초 동안 50ms 마다 사본 고유 페이지 수 변화를 기록(언제 22MB 가 쓰이는지)
                std::thread::spawn(move || {
                    let _ = catch_unwind(AssertUnwindSafe(|| {
                        let mut last = usize::MAX;
                        for i in 0..100 {
                            match private_pages(b) {
                                Some((pr, same)) => { if pr != last { log(&format!("DIAG 뷰#{} +{}ms: 사본고유 {}쪽(템플릿과 내용 같음 {})", n, i * 50, pr, same)); last = pr; } }
                                None => { log(&format!("DIAG 뷰#{} +{}ms: 뷰 해제됨", n, i * 50)); break; }
                            }
                            std::thread::sleep(std::time::Duration::from_millis(50));
                        }
                    }));
                });
            }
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
/// 진단: 뷰 `.data` 중 사본 고유(쓰기로 사적 복사가 된) 페이지 수와, 그중 내용이 템플릿과 같은 수
fn private_pages(base: usize) -> Option<(usize, usize)> {
    // 잠금을 쥔 채 계산(그동안 FreeLibrary 가 뷰를 못 내린다 → 내린 뷰를 읽는 일 없음)
    st(|s| if s.views.contains_key(&base) { private_pages_in(s, base) } else { None })
}
fn private_pages_in(s: &St, base: usize) -> Option<(usize, usize)> {
    let (dva, dsz, tview) = { let t = s.tmpl.as_ref()?; let (a, b) = loader::data_range(t)?; (a, b, s.diag_tmpl_view) };
    let n = (dsz + 0xfff) / 0x1000;
    let mut buf = vec![0u64; n * 2];
    for k in 0..n { buf[k * 2] = (base + dva + k * 0x1000) as u64; }
    unsafe { QueryWorkingSetEx(GetCurrentProcess(), buf.as_mut_ptr() as *mut u8, (buf.len() * 8) as u32); }
    let (mut pr, mut same) = (0, 0);
    for k in 0..n {
        let a = buf[k * 2 + 1];
        if a & 1 != 0 && (a >> 15) & 1 == 0 {
            pr += 1;
            if tview != 0 {
                let len = (dsz - k * 0x1000).min(0x1000);
                let x = unsafe { std::slice::from_raw_parts((base + dva + k * 0x1000) as *const u8, len) };
                let y = unsafe { std::slice::from_raw_parts((tview + dva + k * 0x1000) as *const u8, len) };
                if x == y { same += 1; }
            }
        }
    }
    Some((pr, same))
}
static DIAG_VIEWS: AtomicU64 = AtomicU64::new(0);
unsafe extern "system" fn hook_gpa(module: usize, name: *const u8) -> usize {
    if let Ok(Some(r)) = catch_unwind(AssertUnwindSafe(|| {
        let r = st(|s| {
            if !s.views.contains_key(&module) { return None; }
            let t = s.tmpl.as_ref()?;
            Some(astr(name).map_or(0, |n| { let a = loader::export(t, module, &n); if prof::ON.load(Ordering::Relaxed) { prof::wrap(&n, a) } else { a } }))
        });
        // 진단(처음 몇 개 뷰): 바깥 dll 이 엔진 함수를 받을 때마다 지금까지 쓰인 페이지 수 — 앞에서 부른 함수가 쓴 양이 드러난다
        if r.is_some() && DIAG_ON.load(Ordering::Relaxed) {
            let seq = st(|s| s.views.get(&module).map(|v| v.seq)).unwrap_or(u64::MAX);
            if seq <= DIAG_N {
                if let Some((pr, same)) = private_pages(module) {
                    log(&format!("DIAG 뷰#{} GPA {} 시점: 사본고유 {}쪽(그중 템플릿과 내용 같음 {}) tid={}", seq, astr(name).unwrap_or_default(), pr, same, GetCurrentThreadId()));
                }
            }
        }
        r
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
            let ok = if s.park && park::is_view(module) { park::remove(module) } else { s.tmpl.map_or(false, |t| loader::unmap_view(t, module)) };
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
        park::ensure_range(a, size); // 접힌 뷰면 먼저 되살린다(VirtualProtect 는 예외 없이 실패하므로)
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

// ───────── 큰 쓰기 가로채기: 같은 내용 페이지는 건너뛴다(공유 유지) ─────────
// 실측(12-02 진단): 바깥 dll 이 세계를 묶을 때(extra_bind 뒤 · nav_clone_caches 전) 엔진 `.data` 22MB 를 통째로 다시 쓴다.
// 그중 5,653/5,670쪽은 내용이 템플릿과 같다 → 같은 값 쓰기 때문에 COW 공유가 전부 깨졌다. 다른 쪽만 쓰면 결과는 같고 공유는 남는다.
type MemcpyFn = unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8;
type MemsetFn = unsafe extern "C" fn(*mut u8, i32, usize) -> *mut u8;
type WpmFn = unsafe extern "system" fn(isize, *mut u8, *const u8, usize, *mut usize) -> i32;
static ORIG_MEMCPY: AtomicUsize = AtomicUsize::new(0);
static ORIG_MEMMOVE: AtomicUsize = AtomicUsize::new(0);
static ORIG_MEMSET: AtomicUsize = AtomicUsize::new(0);
static ORIG_WPM: AtomicUsize = AtomicUsize::new(0);
const BIG: usize = 0x10000;
static BIG_LOGS: AtomicU64 = AtomicU64::new(0);
static SKIPPED_PAGES: AtomicU64 = AtomicU64::new(0);
static WRITTEN_PAGES: AtomicU64 = AtomicU64::new(0);
/// dst..dst+n 이 어떤 뷰의 `.data` 와 겹치나
fn in_view_data(dst: usize, n: usize) -> bool {
    st(|s| {
        let Some(t) = s.tmpl.as_ref() else { return false };
        let Some((dva, dsz)) = loader::data_range(t) else { return false };
        s.views.keys().any(|&b| dst < b + dva + dsz && dst + n > b + dva)
    })
}
/// 페이지 경계로 잘라, 내용이 다른 조각만 원래 함수로 쓴다. kind 0=memcpy 1=memset
unsafe fn diff_write(dst: *mut u8, src: *const u8, val: u8, n: usize, kind: u8) -> (u64, u64) {
    let (mut skip, mut wrote) = (0u64, 0u64);
    let mut off = 0usize;
    let cpy: MemcpyFn = std::mem::transmute(ORIG_MEMCPY.load(Ordering::Relaxed));
    let set: MemsetFn = std::mem::transmute(ORIG_MEMSET.load(Ordering::Relaxed));
    while off < n {
        let a = dst as usize + off;
        let chunk = (0x1000 - (a & 0xfff)).min(n - off);
        let d = std::slice::from_raw_parts(a as *const u8, chunk);
        let same = if kind == 0 { d == std::slice::from_raw_parts(src.add(off), chunk) } else { d.iter().all(|&x| x == val) };
        if same { skip += 1; } else {
            wrote += 1;
            if kind == 0 { cpy(a as *mut u8, src.add(off), chunk); } else { set(a as *mut u8, val as i32, chunk); }
        }
        off += chunk;
    }
    (skip, wrote)
}
fn note_big(what: &str, dst: usize, n: usize, skip: u64, wrote: u64) {
    SKIPPED_PAGES.fetch_add(skip, Ordering::Relaxed); WRITTEN_PAGES.fetch_add(wrote, Ordering::Relaxed);
    let k = BIG_LOGS.fetch_add(1, Ordering::Relaxed);
    if k < 20 || k % 200 == 0 { log(&format!("큰 쓰기 #{} {} dst={:x} {}B → 같은 쪽 건너뜀 {} · 씀 {} tid={}", k + 1, what, dst, n, skip, wrote, unsafe { GetCurrentThreadId() })); }
}
unsafe extern "C" fn hook_memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if n >= BIG && SHARE.load(Ordering::Relaxed) {
        if let Ok(true) = catch_unwind(AssertUnwindSafe(|| in_view_data(dst as usize, n))) {
            if let Ok((s, w)) = catch_unwind(AssertUnwindSafe(|| diff_write(dst, src, 0, n, 0))) { note_big("memcpy", dst as usize, n, s, w); return dst; }
        }
    }
    let f: MemcpyFn = std::mem::transmute(ORIG_MEMCPY.load(Ordering::Relaxed));
    f(dst, src, n)
}
unsafe extern "C" fn hook_memmove(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let (d, s_) = (dst as usize, src as usize);
    let overlap = d < s_ + n && s_ < d + n;
    if n >= BIG && !overlap && SHARE.load(Ordering::Relaxed) {
        if let Ok(true) = catch_unwind(AssertUnwindSafe(|| in_view_data(d, n))) {
            if let Ok((s, w)) = catch_unwind(AssertUnwindSafe(|| diff_write(dst, src, 0, n, 0))) { note_big("memmove", d, n, s, w); return dst; }
        }
    }
    let f: MemcpyFn = std::mem::transmute(ORIG_MEMMOVE.load(Ordering::Relaxed));
    f(dst, src, n)
}
unsafe extern "C" fn hook_memset(dst: *mut u8, c: i32, n: usize) -> *mut u8 {
    if n >= BIG && SHARE.load(Ordering::Relaxed) {
        if let Ok(true) = catch_unwind(AssertUnwindSafe(|| in_view_data(dst as usize, n))) {
            if let Ok((s, w)) = catch_unwind(AssertUnwindSafe(|| diff_write(dst, std::ptr::null(), c as u8, n, 1))) { note_big("memset", dst as usize, n, s, w); return dst; }
        }
    }
    let f: MemsetFn = std::mem::transmute(ORIG_MEMSET.load(Ordering::Relaxed));
    f(dst, c, n)
}
// 접힌 뷰를 예외 없이 만지는 경로(실패만 돌려줌) — 먼저 되살린다
type RpmFn = unsafe extern "system" fn(isize, *const u8, *mut u8, usize, *mut usize) -> i32;
type VqFn = unsafe extern "system" fn(*const u8, *mut u8, usize) -> usize;
static ORIG_RPM: AtomicUsize = AtomicUsize::new(0);
static ORIG_VQ: AtomicUsize = AtomicUsize::new(0);
unsafe extern "system" fn hook_rpm(proc_: isize, addr: *const u8, buf: *mut u8, n: usize, read: *mut usize) -> i32 {
    if proc_ == -1 { let _ = catch_unwind(AssertUnwindSafe(|| park::ensure_range(addr as usize, n))); }
    let f: RpmFn = std::mem::transmute(ORIG_RPM.load(Ordering::Relaxed));
    f(proc_, addr, buf, n, read)
}
unsafe extern "system" fn hook_vq(addr: *const u8, mbi: *mut u8, len: usize) -> usize {
    let _ = catch_unwind(AssertUnwindSafe(|| park::ensure_range(addr as usize, 1)));
    let f: VqFn = std::mem::transmute(ORIG_VQ.load(Ordering::Relaxed));
    f(addr, mbi, len)
}
unsafe extern "system" fn hook_wpm(proc_: isize, addr: *mut u8, buf: *const u8, n: usize, written: *mut usize) -> i32 {
    if proc_ == -1 { let _ = catch_unwind(AssertUnwindSafe(|| park::ensure_range(addr as usize, n))); }
    // 자기 프로세스(-1)에 대한 큰 쓰기만 — 우리 뷰 .data 면 다른 쪽만 쓴다
    if proc_ == -1 && n >= BIG && SHARE.load(Ordering::Relaxed) && ORIG_MEMCPY.load(Ordering::Relaxed) != 0 {
        if let Ok(true) = catch_unwind(AssertUnwindSafe(|| in_view_data(addr as usize, n))) {
            if let Ok((s, w)) = catch_unwind(AssertUnwindSafe(|| diff_write(addr, buf, 0, n, 0))) {
                note_big("WriteProcessMemory", addr as usize, n, s, w);
                if !written.is_null() { *written = n; }
                return 1;
            }
        }
    }
    let f: WpmFn = std::mem::transmute(ORIG_WPM.load(Ordering::Relaxed));
    f(proc_, addr, buf, n, written)
}

// ───────── 협곡 dll 힙 회계(진단 · cfg heapacct=1) ─────────
// 협곡 dll 이 HeapAlloc/HeapReAlloc/HeapFree · VirtualAlloc/VirtualFree 로 쥔 양을 센다(설치 뒤부터 · 해제 크기는 HeapSize/VirtualQuery).
// 설치 전 할당분이 나중에 해제되면 순증이 그만큼 작게 나온다 — 구간 차이로만 본다.
static HEAPACCT: AtomicBool = AtomicBool::new(false);
static ORIG_HA: AtomicUsize = AtomicUsize::new(0);
static ORIG_HRA: AtomicUsize = AtomicUsize::new(0);
static ORIG_HF: AtomicUsize = AtomicUsize::new(0);
static ORIG_VA: AtomicUsize = AtomicUsize::new(0);
static ORIG_VF: AtomicUsize = AtomicUsize::new(0);
static H_ALLOC_N: AtomicU64 = AtomicU64::new(0);
static H_FREE_N: AtomicU64 = AtomicU64::new(0);
static H_PLUS: AtomicU64 = AtomicU64::new(0);
static H_MINUS: AtomicU64 = AtomicU64::new(0);
static H_BIG_PLUS: AtomicU64 = AtomicU64::new(0);  // 1MB 이상 블록
static H_BIG_MINUS: AtomicU64 = AtomicU64::new(0);
static V_PLUS: AtomicU64 = AtomicU64::new(0);
static V_MINUS: AtomicU64 = AtomicU64::new(0);
const HBIG: usize = 1 << 20;
#[link(name = "kernel32")]
extern "system" {
    fn HeapSize(heap: isize, flags: u32, p: *const u8) -> usize;
    fn VirtualQuery(addr: *const u8, mbi: *mut u8, len: usize) -> usize;
}
type HeapAllocFn = unsafe extern "system" fn(isize, u32, usize) -> *mut u8;
type HeapReAllocFn = unsafe extern "system" fn(isize, u32, *mut u8, usize) -> *mut u8;
type HeapFreeFn = unsafe extern "system" fn(isize, u32, *mut u8) -> i32;
type VirtualAllocFn = unsafe extern "system" fn(*mut u8, usize, u32, u32) -> *mut u8;
type VirtualFreeFn = unsafe extern "system" fn(*mut u8, usize, u32) -> i32;
#[inline]
fn acct_plus(n: usize) { H_PLUS.fetch_add(n as u64, Ordering::Relaxed); if n >= HBIG { H_BIG_PLUS.fetch_add(n as u64, Ordering::Relaxed); } }
#[inline]
fn acct_minus(n: usize) { H_MINUS.fetch_add(n as u64, Ordering::Relaxed); if n >= HBIG { H_BIG_MINUS.fetch_add(n as u64, Ordering::Relaxed); } }
unsafe extern "system" fn hook_ha(heap: isize, flags: u32, size: usize) -> *mut u8 {
    let f: HeapAllocFn = std::mem::transmute(ORIG_HA.load(Ordering::Relaxed));
    let p = f(heap, flags, size);
    if !p.is_null() { H_ALLOC_N.fetch_add(1, Ordering::Relaxed); acct_plus(size); }
    p
}
unsafe extern "system" fn hook_hra(heap: isize, flags: u32, old: *mut u8, size: usize) -> *mut u8 {
    let os = if old.is_null() { 0 } else { HeapSize(heap, 0, old) };
    let f: HeapReAllocFn = std::mem::transmute(ORIG_HRA.load(Ordering::Relaxed));
    let p = f(heap, flags, old, size);
    if !p.is_null() { if os != usize::MAX { acct_minus(os); } acct_plus(size); }
    p
}
unsafe extern "system" fn hook_hf(heap: isize, flags: u32, p: *mut u8) -> i32 {
    let s = if p.is_null() { 0 } else { HeapSize(heap, 0, p) };
    let f: HeapFreeFn = std::mem::transmute(ORIG_HF.load(Ordering::Relaxed));
    let r = f(heap, flags, p);
    if r != 0 && !p.is_null() && s != usize::MAX { H_FREE_N.fetch_add(1, Ordering::Relaxed); acct_minus(s); }
    r
}
unsafe extern "system" fn hook_va(addr: *mut u8, size: usize, ty: u32, prot: u32) -> *mut u8 {
    let f: VirtualAllocFn = std::mem::transmute(ORIG_VA.load(Ordering::Relaxed));
    let p = f(addr, size, ty, prot);
    if !p.is_null() && ty & 0x1000 != 0 { V_PLUS.fetch_add(((size + 0xfff) & !0xfff) as u64, Ordering::Relaxed); }
    p
}
/// [addr, addr+len) 안의 커밋된 바이트(len=0 이면 할당 단위 전체)
unsafe fn committed_in(addr: usize, len: usize) -> u64 {
    let mut mbi = [0u8; 48];
    if VirtualQuery(addr as *const u8, mbi.as_mut_ptr(), 48) == 0 { return 0; }
    let ab = usize::from_le_bytes(mbi[8..16].try_into().unwrap_or([0; 8]));
    let end = if len == 0 { usize::MAX } else { addr + len };
    let (mut a, mut sum) = (addr, 0u64);
    for _ in 0..4096 {
        if a >= end || VirtualQuery(a as *const u8, mbi.as_mut_ptr(), 48) == 0 { break; }
        let b = usize::from_le_bytes(mbi[0..8].try_into().unwrap_or([0; 8]));
        let ab2 = usize::from_le_bytes(mbi[8..16].try_into().unwrap_or([0; 8]));
        let rs = usize::from_le_bytes(mbi[24..32].try_into().unwrap_or([0; 8]));
        let state = u32::from_le_bytes(mbi[32..36].try_into().unwrap_or([0; 4]));
        if ab2 != ab || rs == 0 { break; }
        let hi = (b + rs).min(end);
        if state == 0x1000 { sum += (hi - a) as u64; }
        a = b + rs;
    }
    sum
}
unsafe extern "system" fn hook_vf(addr: *mut u8, size: usize, ty: u32) -> i32 {
    let c = if addr.is_null() { 0 } else if ty & 0x8000 != 0 { committed_in(addr as usize, 0) } else { committed_in(addr as usize, size) };
    let f: VirtualFreeFn = std::mem::transmute(ORIG_VF.load(Ordering::Relaxed));
    let r = f(addr, size, ty);
    if r != 0 { V_MINUS.fetch_add(c, Ordering::Relaxed); }
    r
}
fn heapacct_line() -> String {
    if !HEAPACCT.load(Ordering::Relaxed) { return String::new(); }
    let mb = |a: &AtomicU64, b: &AtomicU64| (a.load(Ordering::Relaxed) as f64 - b.load(Ordering::Relaxed) as f64) / 1048576.0;
    format!(" | 협곡힙 순증 {:.1}MB (1MB 이상 블록 {:.1}MB · 할당 {} · 해제 {}) · 협곡 VirtualAlloc 순증 {:.1}MB",
        mb(&H_PLUS, &H_MINUS), mb(&H_BIG_PLUS, &H_BIG_MINUS), H_ALLOC_N.load(Ordering::Relaxed), H_FREE_N.load(Ordering::Relaxed), mb(&V_PLUS, &V_MINUS))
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
        let is_k32 = dll.starts_with("kernel32");
        let is_vc = dll.starts_with("vcruntime140");
        if is_k32 || is_vc {
            let mut k = 0usize;
            loop {
                let ent = rd64(base + if oft != 0 { oft } else { ft } + k * 8);
                if ent == 0 { break; }
                if ent >> 63 == 0 {
                    let fname = cstr_at(base + (ent as usize & 0x7fff_ffff) + 2);
                    let sel: Option<(usize, &AtomicUsize)> = match (is_k32, fname.as_str()) {
                        (true, "LoadLibraryW") => Some((hook_llw as usize, &ORIG_LLW)),
                        (true, "GetProcAddress") => Some((hook_gpa as usize, &ORIG_GPA)),
                        (true, "FreeLibrary") => Some((hook_free as usize, &ORIG_FREE)),
                        (true, "VirtualProtect") => Some((hook_vp as usize, &ORIG_VP)),
                        (true, "WriteProcessMemory") => Some((hook_wpm as usize, &ORIG_WPM)),
                        (true, "ReadProcessMemory") => Some((hook_rpm as usize, &ORIG_RPM)),
                        (true, "VirtualQuery") => Some((hook_vq as usize, &ORIG_VQ)),
                        (true, "HeapAlloc") if HEAPACCT.load(Ordering::Relaxed) => Some((hook_ha as usize, &ORIG_HA)),
                        (true, "HeapReAlloc") if HEAPACCT.load(Ordering::Relaxed) => Some((hook_hra as usize, &ORIG_HRA)),
                        (true, "HeapFree") if HEAPACCT.load(Ordering::Relaxed) => Some((hook_hf as usize, &ORIG_HF)),
                        (true, "VirtualAlloc") if HEAPACCT.load(Ordering::Relaxed) => Some((hook_va as usize, &ORIG_VA)),
                        (true, "VirtualFree") if HEAPACCT.load(Ordering::Relaxed) => Some((hook_vf as usize, &ORIG_VF)),
                        (false, "memcpy") => Some((hook_memcpy as usize, &ORIG_MEMCPY)),
                        (false, "memmove") => Some((hook_memmove as usize, &ORIG_MEMMOVE)),
                        (false, "memset") => Some((hook_memset as usize, &ORIG_MEMSET)),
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
    { let m = catch_unwind(AssertUnwindSafe(|| reserve::install(base))).unwrap_or_else(|_| "reserve 패닉".into()); if !m.is_empty() { log(&m); } }
    { let m = catch_unwind(AssertUnwindSafe(|| loscache::install(base))).unwrap_or_else(|_| "loscache 패닉".into()); if !m.is_empty() { log(&m); } }
    if jobtrace::ON.load(Ordering::Relaxed) { let m = catch_unwind(AssertUnwindSafe(|| jobtrace::install(base, mod_dir()))).unwrap_or_else(|_| "jobtrace 패닉".into()); log(&m); }
    std::thread::Builder::new().name("sr_core_share_scan".into()).spawn(scanner).ok();
    true
}

// ───────── 주기 통계(실제 메모리) ─────────
fn scanner() {
    // 5초마다 접기 · 30초마다 통계
    let mut since_scan = 0u64;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(PARK_EVERY_MS));
        if PARK_ON.load(Ordering::Relaxed) && st(|s| s.park) {
            let age = PARK_AGE_MS.load(Ordering::Relaxed);
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let t0 = std::time::Instant::now();
                let (n, bytes) = park::park_idle(age); // ⚠ St 잠금 밖에서
                let k = PARK_LOGS.fetch_add(1, Ordering::Relaxed);
                if n > 0 && (k < 20 || k % 50 == 0) { log(&format!("접기: {}개 · 남긴 {}KB · {}ms", n, bytes / 1024, t0.elapsed().as_millis())); }
            }));
        }
        if let Ok(Some(l)) = catch_unwind(AssertUnwindSafe(cap::brief)) { log(&l); }
        since_scan += PARK_EVERY_MS;
        if since_scan >= SCAN_SECS * 1000 { since_scan = 0; let _ = catch_unwind(AssertUnwindSafe(scan_once)); }
    }
}
static PARK_LOGS: AtomicU64 = AtomicU64::new(0);
fn commit_mb() -> f64 {
    #[link(name = "psapi")]
    extern "system" { fn GetProcessMemoryInfo(p: isize, c: *mut u8, cb: u32) -> i32; }
    let mut b = [0u8; 80];
    b[0..4].copy_from_slice(&80u32.to_le_bytes());
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), b.as_mut_ptr(), 80); }
    u64::from_le_bytes(b[72..80].try_into().unwrap_or([0; 8])) as f64 / 1048576.0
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
        format!("SCAN 뷰 live={} (누적 {} · 해제 {} · 최대 {}) 원래방식 {} | .data 상주 {} · 공유 {} · 사본고유 {} = {:.1}MB (원래 방식이면 약 {:.0}MB) | 큰쓰기 {}회 · 같은쪽 건너뜀 {} · 씀 {} | 로드 평균 뷰 {}µs(+파일대조 {}µs) / 원래 {}µs | VP보정 {}",
            nv, s.n_view, s.n_free, s.max_views, s.n_real, v, sh, pr, pr as f64 * 4.0 / 1024.0, nv as f64 * dsz as f64 / 1048576.0,
            BIG_LOGS.load(Ordering::Relaxed), SKIPPED_PAGES.load(Ordering::Relaxed), WRITTEN_PAGES.load(Ordering::Relaxed),
            if s.n_view > 0 { s.load_us_view / s.n_view } else { 0 }, if s.n_view > 0 { s.check_us / s.n_view } else { 0 },
            if s.n_real > 0 { s.load_us_real / s.n_real } else { 0 }, s.n_vp_fix)
    });
    let (a, p, o) = park::counts();
    log(&format!("{} | 접어두기 사용중 {} · 접힘 {} · 이동중 {} | 접음 누적 {} · 되살림 {} (실패 {} · 스레드멈춤 {}) · 예외처리 {} (재시도 {}) · 저장분 {:.1}MB | 프로세스 커밋 {:.0}MB{}",
        line, a, p, o, park::N_PARK.load(Ordering::Relaxed), park::N_RESTORE.load(Ordering::Relaxed), park::N_RESTORE_FAIL.load(Ordering::Relaxed),
        park::N_STOP_WORLD.load(Ordering::Relaxed), park::N_VEH.load(Ordering::Relaxed), park::N_VEH_RETRY.load(Ordering::Relaxed),
        park::N_STORE_BYTES.load(Ordering::Relaxed) as f64 / 1048576.0, commit_mb(), heapacct_line() + &prof::report(18) + &cap::report() + &loscache::report()));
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
fn own_base() -> usize {
    let mut h = 0usize;
    unsafe { GetModuleHandleExW(0x4 | 0x2, mod_dir as *const u16, &mut h); }
    h
}
/// 한 프로세스에 sr_core_share 가 둘(별도 모드 폴더 + 협곡 폴더 내장 `.dat`) 올라와도 IAT 는 한 사본만 바꾼다.
/// 먼저 설치하는 사본이 자기 모듈 주소를 환경 변수에 적고, 나중 사본은 쉰다(체인 후킹 금지).
const OWNER_ENV: &str = "SR_CORE_SHARE_OWNER";
fn claim_owner() -> bool {
    let me = format!("{:x}", own_base());
    match std::env::var(OWNER_ENV) {
        Ok(v) if v != me => { log(&format!("다른 sr_core_share 사본({})이 이미 설치됨 → 이 사본({})은 쉰다", v, me)); false }
        Ok(_) => true,
        Err(_) => { std::env::set_var(OWNER_ENV, &me); true }
    }
}
fn load_cfg() {
    T0.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    if let Some(d) = mod_dir() {
        *LOG_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(r"{}\sr_core_share.log", d));
        if let Ok(c) = std::fs::read_to_string(format!(r"{}\sr_core_share.cfg", d)) {
            for l in c.lines() {
                let l = l.trim();
                let (k, val) = match l.split_once('=') { Some((a, b)) => (a.trim(), b.trim()), None => continue };
                match k {
                    "share" => SHARE.store(val != "0", Ordering::SeqCst),
                    "diag" => DIAG_ON.store(val == "1", Ordering::SeqCst),
                    "park" => PARK_ON.store(val != "0", Ordering::SeqCst),
                    "heapacct" => HEAPACCT.store(val == "1", Ordering::SeqCst),
                    "prof" => prof::ON.store(val == "1", Ordering::SeqCst),
                    "capprobe" => cap::PROBE.store(val == "1", Ordering::SeqCst),
                    "jobtrace" => jobtrace::ON.store(val == "1", Ordering::SeqCst),
                    "loscache" => if let Ok(n) = val.parse::<usize>() { loscache::MODE.store(n.min(2), Ordering::SeqCst); },
                    "sr_reserve_workers" => if let Ok(n) = val.parse::<usize>() { reserve::N.store(n, Ordering::SeqCst); },
                    "cap_idle_always" => cap::IDLE_ALWAYS.store(val == "1", Ordering::SeqCst),
                    "cap_idle_min" => if let Ok(n) = val.parse::<usize>() { cap::IDLE_MIN.store(n, Ordering::SeqCst); },
                    "park_age_ms" => if let Ok(n) = val.parse::<u64>() { PARK_AGE_MS.store(n.max(1000), Ordering::SeqCst); },
                    _ => {}
                }
            }
        }
    }
}
/// cfg 읽은 뒤 공통 시작(진단 패치·기록). `who` = 기록용 진입 경로 설명.
fn start_common(who: &str) {
    if prof::ON.load(Ordering::Relaxed) { prof::init(); }
    let cap_msg = if cap::PROBE.load(Ordering::Relaxed) || cap::IDLE_ALWAYS.load(Ordering::Relaxed) || cap::IDLE_MIN.load(Ordering::Relaxed) >= 5 { catch_unwind(AssertUnwindSafe(cap::install)).unwrap_or_else(|_| "cap 패치 패닉".into()) } else { String::new() };
    let version = env!("CARGO_PKG_VERSION");
    log(&format!("INIT sr_core_share {} · {} · 공유={} · 접어두기={} (나이 {}ms) · 진단={} · 힙회계={} · 내보내기감시={}", version, who,
        SHARE.load(Ordering::Relaxed), PARK_ON.load(Ordering::Relaxed), PARK_AGE_MS.load(Ordering::Relaxed), DIAG_ON.load(Ordering::Relaxed), HEAPACCT.load(Ordering::Relaxed), prof::ON.load(Ordering::Relaxed)));
    if !cap_msg.is_empty() { log(&cap_msg); }
    if let Some(d) = mod_dir() { cap::start_dump(format!(r"{}\cap_dump.log", d)); }
}
static EMBED_STARTED: AtomicBool = AtomicBool::new(false);
/// 협곡 폴더 내장판 진입: 협곡 dll 진입(`tfm2_mod_entry_stable`) 앞에 붙인 코드가 같은 폴더의 `sr_core_share.dat` 를
/// LoadLibraryW 한 뒤 이 함수를 부른다(모드 폴더에 .dll 이 둘이면 게임이 그 모드를 통째로 거부하므로 확장자 .dat).
/// 호스트 없이 돈다 — 협곡 dll 은 이미 올라와 있으니 바로 설치한다. 여러 번 불려도 한 번만.
#[no_mangle]
pub extern "C" fn sr_core_share_start() {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if EMBED_STARTED.swap(true, Ordering::SeqCst) { return; }
        load_cfg();
        start_common("협곡 폴더 내장(.dat)");
        if !claim_owner() { INSTALLED.store(true, Ordering::SeqCst); return; }
        if !try_install() { log("내장 시작: 협곡 dll 을 못 찾음 → 설치 안 함"); }
    }));
}
fn init(host: &StableHost) -> StableMod {
    load_cfg();
    let v = host.game_version();
    start_common(&format!("별도 모드 · game {}.{}.{} abi={}", v.major, v.minor, v.patch, host.abi_level()));
    host.log(LogLevel::Info, &format!("sr_core_share {} (시험)", env!("CARGO_PKG_VERSION")));
    if !claim_owner() { INSTALLED.store(true, Ordering::SeqCst); }
    let _ = catch_unwind(AssertUnwindSafe(try_install));
    let mut d = StableMod::new(MOD_ID);
    d.set_extension(Ext);
    d
}
declare_stable_mod!(init);
