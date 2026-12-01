//! 포인터 접근은 inhibitor의 VEH 보호 복사와 같은 방식으로 제한한다.
use std::cell::Cell;
use std::ffi::c_void;

#[repr(C)]
struct ExceptionPointers {
    record: *const u32,
    context: *mut c_void,
}

type VehHandler = extern "system" fn(*mut ExceptionPointers) -> i32;

#[link(name = "kernel32")]
extern "system" {
    fn AddVectoredExceptionHandler(first: u32, handler: VehHandler) -> usize;
}

thread_local! {
    static COPY: [Cell<usize>; 3] = const { [const { Cell::new(0) }; 3] };
}

extern "system" fn handle_exception(pointers: *mut ExceptionPointers) -> i32 {
    const ACCESS_VIOLATION: u32 = 0xc0000005;
    unsafe {
        let Some(pointers) = pointers.as_ref() else { return 0 };
        if pointers.record.as_ref() != Some(&ACCESS_VIOLATION) || pointers.context.is_null() {
            return 0;
        }
        COPY.try_with(|copy| {
            let [start, end, resume] = copy.each_ref().map(Cell::get);
            // Windows x64 CONTEXT.Rip
            let rip = pointers.context.cast::<u8>().add(0xf8).cast::<usize>();
            if start == 0 || !(start..end).contains(&rip.read()) {
                return 0;
            }
            rip.write(resume);
            -1
        })
    }
    .unwrap_or(0)
}

pub(crate) fn install() -> bool {
    unsafe { AddVectoredExceptionHandler(1, handle_exception) != 0 }
}

pub(crate) fn range_ok(addr: usize, len: usize) -> bool {
    addr >= 0x10000 && addr.checked_add(len).is_some_and(|end| end <= (1usize << 48))
}

// rep movsb 동안 RSP와 RBP는 바뀌지 않는다. AV 처리기는 RIP만 실패 경로로 옮긴다.
#[inline(never)]
unsafe fn copy(dst: *mut u8, src: *const u8, len: usize) -> bool {
    let state = COPY.with(|copy| copy.as_ptr().cast::<usize>());
    let ok: usize;
    core::arch::asm!(
        "lea rax, [rip + 3f]",
        "mov [{state}], rax",
        "lea rax, [rip + 4f]",
        "mov [{state} + 8], rax",
        "lea rax, [rip + 5f]",
        "mov [{state} + 16], rax",
        "cld",
        "3:",
        "rep movsb",
        "4:",
        "mov {ok}, 1",
        "jmp 6f",
        "5:",
        "xor {ok}, {ok}",
        "6:",
        "mov qword ptr [{state}], 0",
        state = in(reg) state,
        ok = out(reg) ok,
        inout("rdi") dst => _,
        inout("rsi") src => _,
        inout("rcx") len => _,
        out("rax") _,
        options(nostack),
    );
    ok != 0
}

pub(crate) fn read(addr: usize, out: &mut [u8]) -> bool {
    range_ok(addr, out.len()) && unsafe { copy(out.as_mut_ptr(), addr as *const u8, out.len()) }
}

pub(crate) fn write(addr: usize, data: &[u8]) -> bool {
    range_ok(addr, data.len()) && unsafe { copy(addr as *mut u8, data.as_ptr(), data.len()) }
}
