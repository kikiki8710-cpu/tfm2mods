//! 진입부 12B 트램폴린 설치 + 외부 훅 체인 (champion_exclude/hook.rs · serpen launcher_install_tick 패턴).
//! detour 는 "다음 함수(next)"를 불러 원본(또는 앞선 외부 훅)을 실행한다.
//!   · 깨끗한 프롤로그: next = 트램폴린(원본 앞 N바이트 + jmp fn+N)
//!   · 외부 훅(`48 b8 <tgt> ff e0`): next = tgt (함수 진입 상태로 들어가는 코드라 그대로 호출 가능)
//! ⛔매 프레임 재검증·재체인 금지(DONE: 상호 체인 사이클 사고) — 설치는 1회 확정.
#![allow(dead_code)]
type BOOL = i32;
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn VirtualProtect(addr: usize, size: usize, new_protect: u32, old: *mut u32) -> BOOL;
    fn VirtualAlloc(addr: usize, size: usize, alloc_type: u32, protect: u32) -> usize;
    fn FlushInstructionCache(proc: usize, addr: usize, sz: usize) -> BOOL;
    fn GetCurrentProcess() -> usize;
}

pub fn exe_base() -> usize { unsafe { GetModuleHandleW(core::ptr::null()) } }

pub fn jmp_abs(target: usize) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0] = 0x48; b[1] = 0xB8; b[2..10].copy_from_slice(&(target as u64).to_le_bytes()); b[10] = 0xFF; b[11] = 0xE0;
    b
}

pub enum Entry { Clean, Foreign(usize), Mismatch([u8; 16]) }

/// 진입부 상태 판정. `prologue` = 원본 바이트(≥12, 재배치 가능한 명령 경계까지).
pub unsafe fn entry_state(rva: usize, prologue: &[u8]) -> Entry {
    let base = exe_base();
    let addr = base + rva;
    let mut cur = [0u8; 16];
    core::ptr::copy_nonoverlapping(addr as *const u8, cur.as_mut_ptr(), 16);
    if &cur[..prologue.len()] == prologue { return Entry::Clean; }
    match foreign_stub(&cur) { Some(t) => Entry::Foreign(t), None => Entry::Mismatch(cur) }
}

/// 진입부가 다른 모드의 **12바이트 이상 절대 점프**면 그 목적지. 이 형태만 우리 12B 스텁으로 덮어도 안전하다
/// (그 모드의 트램폴린은 자기 스텁 길이 이상 뒤로 돌아오므로 앞 12B 는 다시 실행되지 않는다).
///   · `48 b8 <imm64> ff e0` (movabs rax; jmp rax — serpen·우리) · `49 bb <imm64> 41 ff e3` (r11)
///   · `ff 25 00 00 00 00 <abs64>` (jmp [rip+0] — v0.1.9 · Flover 실측 combat_core 3837226352)
///   · `68 <lo32> c7 44 24 04 <hi32> c3` (push/mov/ret)
/// `e9 rel32`·`eb rel8`·`ff 25 <disp≠0>` 같은 짧은 점프는 제외 — 그 모드 트램폴린이 진입부+5 등으로 돌아오면
/// 우리 스텁 중간을 실행하게 된다(크래시).
pub fn foreign_stub(cur: &[u8; 16]) -> Option<usize> {
    let q = |i: usize| u64::from_le_bytes(cur[i..i + 8].try_into().unwrap()) as usize;
    if cur[0] == 0x48 && cur[1] == 0xB8 && cur[10] == 0xFF && cur[11] == 0xE0 { return Some(q(2)); }
    if cur[0] == 0x49 && cur[1] == 0xBB && cur[10] == 0x41 && cur[11] == 0xFF && cur[12] == 0xE3 { return Some(q(2)); }
    if cur[0] == 0xFF && cur[1] == 0x25 && cur[2..6] == [0, 0, 0, 0] { return Some(q(6)); }
    if cur[0] == 0x68 && cur[5] == 0xC7 && cur[6] == 0x44 && cur[7] == 0x24 && cur[8] == 0x04 && cur[13] == 0xC3 {
        let lo = u32::from_le_bytes(cur[1..5].try_into().unwrap()) as usize;
        let hi = u32::from_le_bytes(cur[9..13].try_into().unwrap()) as usize;
        return Some(lo | (hi << 32));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foreign_forms() {
        // Flover 실측(2026-11-28): combat_core 가 MOBATICK 에 건 14B 절대 점프 + nop
        let c: [u8; 16] = [0xff, 0x25, 0, 0, 0, 0, 0x00, 0x00, 0xe2, 0x19, 0x45, 0x02, 0x00, 0x00, 0x90, 0x90];
        assert_eq!(foreign_stub(&c), Some(0x0000_0245_19e2_0000));
        let mut m = [0u8; 16]; m[..12].copy_from_slice(&jmp_abs(0x7ff8_1234_0000));
        assert_eq!(foreign_stub(&m), Some(0x7ff8_1234_0000));
        // 짧은 점프·rip 상대 슬롯은 체인 금지
        let mut e = [0x90u8; 16]; e[0] = 0xe9;
        assert_eq!(foreign_stub(&e), None);
        let s: [u8; 16] = [0xff, 0x25, 0x10, 0, 0, 0, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90];
        assert_eq!(foreign_stub(&s), None);
        // 원래 머리말(push ×8)
        let p: [u8; 16] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0xb8, 0xd8, 0x1b, 0x00];
        assert_eq!(foreign_stub(&p), None);
    }
}

/// 코드 바이트 덮어쓰기(실행 권한 유지 = 0x40 — 다른 스레드가 그 페이지를 실행 중이어도 안전).
pub unsafe fn patch_code(addr: usize, data: &[u8]) -> bool {
    let mut old = 0u32;
    if VirtualProtect(addr, data.len(), 0x40, &mut old) == 0 { return false; }
    core::ptr::copy_nonoverlapping(data.as_ptr(), addr as *mut u8, data.len());
    let mut o2 = 0u32;
    VirtualProtect(addr, data.len(), old, &mut o2);
    FlushInstructionCache(GetCurrentProcess(), addr, data.len());
    true
}

/// 설치. 성공 시 next(호출할 원본/외부 훅 주소) 반환.
pub unsafe fn install(rva: usize, prologue: &[u8], detour: usize) -> Result<(usize, String), String> {
    if prologue.len() < 12 { return Err("prologue < 12".into()); }
    let base = exe_base();
    if base == 0 { return Err("exe base 0".into()); }
    let addr = base + rva;
    let (next, mode) = match entry_state(rva, prologue) {
        Entry::Clean => {
            let tramp = VirtualAlloc(0, 0x100, 0x3000, 0x40);
            if tramp == 0 { return Err("VirtualAlloc".into()); }
            core::ptr::copy_nonoverlapping(addr as *const u8, tramp as *mut u8, prologue.len());
            let j = jmp_abs(addr + prologue.len());
            core::ptr::copy_nonoverlapping(j.as_ptr(), (tramp + prologue.len()) as *mut u8, 12);
            (tramp, "clean".to_string())
        }
        Entry::Foreign(tgt) => (tgt, format!("chain(ext={:#x})", tgt)),
        Entry::Mismatch(cur) => return Err(format!("prologue mismatch rva={:#x} found={:02x?}", rva, cur)),
    };
    // 외부 훅이면 그 12B 만 덮는다(뒤 바이트는 외부 패치 잔여일 수 있음). 깨끗하면 프롤로그 길이만큼(나머지 nop).
    let plen = if mode == "clean" { prologue.len() } else { 12 };
    let mut patch = vec![0x90u8; plen];
    patch[..12].copy_from_slice(&jmp_abs(detour));
    let mut old = 0u32;
    if VirtualProtect(addr, plen, 0x40, &mut old) == 0 { return Err("VirtualProtect".into()); }
    core::ptr::copy_nonoverlapping(patch.as_ptr(), addr as *mut u8, plen);
    let mut o2 = 0u32;
    VirtualProtect(addr, plen, old, &mut o2);
    FlushInstructionCache(GetCurrentProcess(), addr, plen);
    Ok((next, mode))
}
