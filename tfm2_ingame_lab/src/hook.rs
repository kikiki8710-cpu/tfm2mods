use crate::{handle_replay, log, mem, pin_module, symbols};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

const PATCH_LEN: usize = 12;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const MEM_RESERVE_COMMIT: u32 = 0x3000;
const MEM_RELEASE: u32 = 0x8000;

static NEXT: AtomicUsize = AtomicUsize::new(0);
static REPLAY_RETURN: AtomicUsize = AtomicUsize::new(0);

type CloneReplay = unsafe extern "C-unwind" fn(usize, usize);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> usize;
    fn VirtualProtect(addr: usize, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: usize, size: usize, ty: u32, protect: u32) -> usize;
    fn VirtualFree(addr: usize, size: usize, ty: u32) -> i32;
    fn FlushInstructionCache(process: usize, addr: usize, size: usize) -> i32;
}

// 복제의 두 인자를 유지하고 원래 call의 반환 주소를 세 번째 인자로 넘긴다.
#[unsafe(naked)]
unsafe extern "C-unwind" fn entry(_dst: usize, _src: usize) {
    core::arch::naked_asm!("mov r8, qword ptr [rsp]", "jmp {}", sym detour);
}

unsafe extern "C-unwind" fn detour(dst: usize, src: usize, caller: usize) {
    // 원본의 unwind는 게임에 전파하고, 모드의 판독·로그만 격리한다.
    let next: CloneReplay = core::mem::transmute(NEXT.load(Ordering::Acquire));
    next(dst, src);
    let result = catch_unwind(AssertUnwindSafe(|| {
        if caller == REPLAY_RETURN.load(Ordering::Relaxed) {
            handle_replay(src, dst);
        }
    }));
    if result.is_err() {
        let _ = catch_unwind(|| log(format_args!("A probe=panic")));
    }
}

fn flush(addr: usize, len: usize) -> bool {
    unsafe { FlushInstructionCache(GetCurrentProcess(), addr, len) != 0 }
}

fn protect(addr: usize, len: usize, protection: u32) -> Option<u32> {
    let mut old = 0;
    (unsafe { VirtualProtect(addr, len, protection, &mut old) } != 0).then_some(old)
}

fn create_trampoline(addr: usize, original: &[u8; PATCH_LEN]) -> Option<usize> {
    // RIP 간접 점프로 복제 함수의 나머지 프롤로그에 복귀한다.
    let mut bytes = [0; PATCH_LEN + 14];
    bytes[..PATCH_LEN].copy_from_slice(original);
    bytes[PATCH_LEN..PATCH_LEN + 6].copy_from_slice(&[0xff, 0x25, 0, 0, 0, 0]);
    bytes[PATCH_LEN + 6..].copy_from_slice(&addr.wrapping_add(PATCH_LEN).to_le_bytes());
    let len = bytes.len();
    let trampoline = unsafe { VirtualAlloc(0, len, MEM_RESERVE_COMMIT, PAGE_READWRITE) };
    if trampoline == 0 {
        return None;
    }
    if mem::write(trampoline, &bytes)
        && protect(trampoline, len, PAGE_EXECUTE_READ).is_some()
        && flush(trampoline, len)
    {
        return Some(trampoline);
    }
    unsafe { VirtualFree(trampoline, 0, MEM_RELEASE) };
    None
}

pub(crate) fn install() -> Result<&'static str, &'static str> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    if base == 0 || !pin_module() || !mem::install() {
        return Err("module or VEH");
    }
    let call = base.wrapping_add(symbols::REPLAY_PLAY_HANDLER_RVA + symbols::CLONE_CALL_OFFSET);
    let mut call_site = [0; symbols::CLONE_CALL_SITE.len()];
    if !mem::read(call, &mut call_site) || call_site != symbols::CLONE_CALL_SITE {
        return Err("replay clone call signature");
    }
    let return_address = call.wrapping_add(5);
    let displacement = i32::from_le_bytes(call_site[1..5].try_into().unwrap());
    let addr = return_address.wrapping_add_signed(displacement as isize);
    let mut current = [0; symbols::CLONE_PROLOGUE.len()];
    if !mem::read(addr, &mut current) {
        return Err("clone entry unreadable");
    }
    let (next, mode) = if current == symbols::CLONE_PROLOGUE {
        let saved = current[..PATCH_LEN].try_into().unwrap();
        (create_trampoline(addr, &saved).ok_or("trampoline")?, "clean")
    } else if current[..2] == [0x48, 0xb8] && current[10..PATCH_LEN] == [0xff, 0xe0] {
        let target = usize::from_le_bytes(current[2..10].try_into().unwrap());
        if !mem::range_ok(target, 1) || target == addr || target == entry as *const () as usize {
            return Err("invalid chain target");
        }
        (target, "chain")
    } else {
        return Err("clone entry signature");
    };
    let mut patch = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0];
    patch[2..10].copy_from_slice(&(entry as *const () as usize).to_le_bytes());

    let Some(old) = protect(addr, PATCH_LEN, PAGE_EXECUTE_READWRITE) else {
        if mode == "clean" {
            unsafe { VirtualFree(next, 0, MEM_RELEASE) };
        }
        return Err("protect clone entry");
    };
    REPLAY_RETURN.store(return_address, Ordering::Relaxed);
    NEXT.store(next, Ordering::Release);
    let written = mem::write(addr, &patch);
    if !written && !mem::write(addr, &current[..PATCH_LEN]) {
        log(format_args!("A hook=failed reason=restore entry bytes"));
    }
    let restored = protect(addr, PATCH_LEN, old).is_some();
    let flushed = flush(addr, PATCH_LEN);
    if !written || !restored || !flushed {
        return Err("write, protect or flush clone entry");
    }
    Ok(mode)
}
