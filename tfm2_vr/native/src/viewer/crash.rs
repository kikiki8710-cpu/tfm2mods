//! 뷰어가 처리 못 한 예외(접근 위반 등)로 죽을 때 미니덤프와 마지막 작업 기록을 남긴다(2026-12-04 · 0.1.2).
//! 1호기 0.8.0b 시험에서 뷰어가 user32(DrawText 안)·GraphicsCapture.dll 에서 두 번 죽었는데 덤프가 없어 원인을 확정하지 못했다.
//! 기록 = 로그 폴더(`_tmp/logs`)의 `crash_<pid>_<시각>.dmp` + 같은 이름 `.txt`(예외 코드·주소·마지막으로 그린 글자).
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex, OnceLock};
use windows::{core::PCWSTR, Win32::{Foundation::{CloseHandle, GENERIC_WRITE, HANDLE}, Storage::FileSystem::{CreateFileW, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ}, System::{Diagnostics::Debug::{MiniDumpWithDataSegs, MiniDumpWithIndirectlyReferencedMemory, MiniDumpWithThreadInfo, MiniDumpWriteDump, SetUnhandledExceptionFilter, EXCEPTION_POINTERS, MINIDUMP_EXCEPTION_INFORMATION, MINIDUMP_TYPE}, Threading::{GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId}}}};

const CONTINUE_SEARCH: i32 = 0; // EXCEPTION_CONTINUE_SEARCH — 기록만 하고 원래대로(WER) 죽게 둔다
static BASE: OnceLock<std::path::PathBuf> = OnceLock::new();
static ONCE: AtomicBool = AtomicBool::new(false);
/// 지금 하는 일 한 줄(예: 그림으로 바꾸던 글자). 죽을 때 함께 적는다.
static NOTE: Mutex<String> = Mutex::new(String::new());

pub fn note(what: &str) {
    if let Ok(mut n) = NOTE.try_lock() { n.clear(); n.push_str(what); }
}

pub fn install() {
    let dir = crate::log::root().join("_tmp").join("logs");
    let _ = std::fs::create_dir_all(&dir);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = BASE.set(dir.join(format!("crash_{}_{stamp}", std::process::id())));
    unsafe { let _ = SetUnhandledExceptionFilter(Some(filter)); }
}

unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
    if ONCE.swap(true, Ordering::SeqCst) { return CONTINUE_SEARCH; }
    let Some(base) = BASE.get() else { return CONTINUE_SEARCH };
    let dump: Vec<u16> = base.with_extension("dmp").as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
    if let Ok(file) = CreateFileW(PCWSTR(dump.as_ptr()), GENERIC_WRITE.0, FILE_SHARE_READ, None, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, None) {
        let exception = MINIDUMP_EXCEPTION_INFORMATION { ThreadId: GetCurrentThreadId(), ExceptionPointers: info as *mut _, ClientPointers: false.into() };
        let kind = MINIDUMP_TYPE(MiniDumpWithIndirectlyReferencedMemory.0 | MiniDumpWithDataSegs.0 | MiniDumpWithThreadInfo.0);
        let _ = MiniDumpWriteDump(GetCurrentProcess(), GetCurrentProcessId(), file, kind, Some(&exception), None, None);
        let _ = CloseHandle(HANDLE(file.0));
    }
    let (code, address) = if info.is_null() || (*info).ExceptionRecord.is_null() { (0, 0) } else { let r = &*(*info).ExceptionRecord; (r.ExceptionCode.0 as u32, r.ExceptionAddress as usize) };
    let module = module_of(address);
    let note = NOTE.try_lock().map(|n| n.clone()).unwrap_or_else(|_| "(기록 잠김)".into());
    let _ = std::fs::write(base.with_extension("txt"), format!("예외 0x{code:08x} 주소 0x{address:x} {module}\n스레드 {}\n마지막 작업: {note}\n", GetCurrentThreadId()));
    CONTINUE_SEARCH
}

/// 주소가 든 모듈 이름과 모듈 안 오프셋.
fn module_of(address: usize) -> String {
    use windows::Win32::{Foundation::HMODULE, System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT}};
    unsafe {
        let mut h = HMODULE::default();
        if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, PCWSTR(address as *const u16), &mut h).is_err() { return "(모듈 없음 — 내려간 DLL 일 수 있음)".into(); }
        let mut name = [0u16; 260];
        let n = GetModuleFileNameW(Some(h), &mut name) as usize;
        let path = String::from_utf16_lossy(&name[..n]);
        format!("{} +0x{:x}", path.rsplit('\\').next().unwrap_or(&path), address.wrapping_sub(h.0 as usize))
    }
}
