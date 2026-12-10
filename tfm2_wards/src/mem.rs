//! 게임 메모리 읽기·쓰기 — 잘못된 주소여도 죽지 않게 Read/WriteProcessMemory(자기 프로세스)로만.
#[link(name = "kernel32")]
extern "system" {
    fn ReadProcessMemory(h: isize, a: usize, b: *mut u8, n: usize, r: *mut usize) -> i32;
    fn WriteProcessMemory(h: isize, a: usize, b: *const u8, n: usize, r: *mut usize) -> i32;
}
fn ok(a: usize) -> bool { (0x10000..(1usize << 47)).contains(&a) }
pub fn word(a: usize) -> Option<usize> {
    if !ok(a) { return None; }
    let (mut v, mut n) = (0usize, 0usize);
    if unsafe { ReadProcessMemory(-1, a, &mut v as *mut usize as *mut u8, 8, &mut n) } != 0 && n == 8 { Some(v) } else { None }
}
pub fn i32_at(a: usize) -> Option<i32> {
    if !ok(a) { return None; }
    let (mut v, mut n) = (0i32, 0usize);
    if unsafe { ReadProcessMemory(-1, a, &mut v as *mut i32 as *mut u8, 4, &mut n) } != 0 && n == 4 { Some(v) } else { None }
}
pub fn byte(a: usize) -> Option<u8> {
    if !ok(a) { return None; }
    let (mut v, mut n) = (0u8, 0usize);
    if unsafe { ReadProcessMemory(-1, a, &mut v, 1, &mut n) } != 0 && n == 1 { Some(v) } else { None }
}
pub fn set_byte(a: usize, v: u8) -> bool {
    if !ok(a) { return false; }
    let mut n = 0usize;
    unsafe { WriteProcessMemory(-1, a, &v, 1, &mut n) != 0 && n == 1 }
}
pub fn read_buf(a: usize, b: &mut [u8]) -> bool {
    if !ok(a) || !ok(a + b.len()) { return false; }
    let mut n = 0usize;
    unsafe { ReadProcessMemory(-1, a, b.as_mut_ptr(), b.len(), &mut n) != 0 && n == b.len() }
}
pub fn write_buf(a: usize, b: &[u8]) -> bool {
    if !ok(a) || !ok(a + b.len()) { return false; }
    let mut n = 0usize;
    unsafe { WriteProcessMemory(-1, a, b.as_ptr(), b.len(), &mut n) != 0 && n == b.len() }
}
pub fn set_i32(a: usize, v: i32) -> bool {
    if !ok(a) { return false; }
    let mut n = 0usize;
    unsafe { WriteProcessMemory(-1, a, &v as *const i32 as *const u8, 4, &mut n) != 0 && n == 4 }
}
