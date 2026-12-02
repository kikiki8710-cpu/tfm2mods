//! cap — 일정 넘김 동시 경기 상한(cap) 진단·조정 (2026-12-02 · 게임 0.7.4 전용 · 기본 꺼짐)
//! 근거 = `F:\claude\tfm2mods\_tmp\sr074v2\RE_2026-12-02_일정동시성_exe.md`
//! - 서버 메인 0x27584d0 이 매 루프 cap 을 고른다(0x275fb93~): 구독 맵 3개 items 합 == 0 → cap_idle(max(phys,4)) / 아니면 cap_busy(max(phys-3,3)).
//! - 디스패처 0x2aeb840(rdx = 서버 상태 state) 가 cap − 진행 중 경기 수 만큼 새 경기를 시작한다.
//! `capprobe=1`: 디스패처 진입에 12바이트 훅을 걸어 state 를 잡고 SCAN 마다 cap·구독 맵·진행 중 맵·phys 를 기록(읽기만).
//! `cap_idle_always=1`: 0x275fbb9 `cmove`(0F 44) → `cmovae`(0F 43) 1바이트 — 직전 `or` 가 CF=0 으로 만들므로 항상 cap_idle 선택.
//! 두 패치 모두 원래 바이트를 먼저 대조하고 다르면 손대지 않는다(다른 버전·다른 모드 훅).
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

pub static PROBE: AtomicBool = AtomicBool::new(false);
pub static IDLE_ALWAYS: AtomicBool = AtomicBool::new(false);
static STATE: AtomicUsize = AtomicUsize::new(0);
static STATE_CELL: AtomicUsize = AtomicUsize::new(0); // 스텁이 rdx 를 써 넣는 칸(힙 8바이트)

const RVA_DISPATCH: usize = 0x2aeb840;
const ORIG_DISPATCH: [u8; 17] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0xb8, 0xa8, 0x52, 0x01, 0x00];
const RVA_CMOVE: usize = 0x275fbb9;
const ORIG_CMOVE: [u8; 8] = [0x48, 0x0f, 0x44, 0x8b, 0x78, 0x01, 0x00, 0x00];

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(n: *const u16) -> usize;
    fn VirtualProtect(a: *mut u8, n: usize, p: u32, o: *mut u32) -> i32;
    fn VirtualAlloc(a: *mut u8, n: usize, t: u32, p: u32) -> *mut u8;
    fn FlushInstructionCache(h: isize, a: *const u8, n: usize) -> i32;
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(h: isize, a: *const u8, b: *mut u8, n: usize, r: *mut usize) -> i32;
}

fn exe() -> usize { unsafe { GetModuleHandleW(std::ptr::null()) } }
fn rd(a: usize, n: usize) -> Option<Vec<u8>> {
    let mut v = vec![0u8; n]; let mut got = 0usize;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), a as *const u8, v.as_mut_ptr(), n, &mut got) } != 0;
    if ok && got == n { Some(v) } else { None }
}
fn rd64(a: usize) -> Option<u64> { rd(a, 8).map(|v| u64::from_le_bytes(v.try_into().unwrap_or([0; 8]))) }

/// cap_idle 하한(0 = 원래대로). 원래 `cmp r9,5; mov eax,4; cmovae rax,r9` = max(phys,4) → `cmp r9,N+1; mov eax,N` = max(phys,N)
/// (물리 코어가 N 개 이상인 PC 와 같은 상한 · 서버 시작 때 한 번 계산되므로 세이브를 불러오기 전 init 에서 고친다)
pub static IDLE_MIN: AtomicUsize = AtomicUsize::new(0);
const RVA_IDLE: usize = 0x275baf5;
const ORIG_IDLE: [u8; 13] = [0x49, 0x83, 0xf9, 0x05, 0xb8, 0x04, 0x00, 0x00, 0x00, 0x49, 0x0f, 0x43, 0xc1];

/// 설정에 따라 패치. 반환 = 로그 문장
pub fn install() -> String {
    let base = exe();
    let mut out = Vec::new();
    let nmin = IDLE_MIN.load(Relaxed);
    if nmin >= 5 && nmin <= 64 {
        let a = base + RVA_IDLE;
        match rd(a, 13) {
            Some(v) if v == ORIG_IDLE => unsafe {
                let mut old = 0u32;
                if VirtualProtect(a as *mut u8, 13, 0x40, &mut old) != 0 {
                    std::ptr::write_volatile((a + 3) as *mut u8, (nmin + 1) as u8);
                    std::ptr::write_volatile((a + 5) as *mut u8, nmin as u8);
                    VirtualProtect(a as *mut u8, 13, old, &mut old);
                    FlushInstructionCache(GetCurrentProcess(), a as *const u8, 13);
                    out.push(format!("cap_idle_min={} 적용(0x275baf8·0x275bafa)", nmin));
                } else { out.push("cap_idle_min: 보호 변경 실패".into()); }
            },
            Some(v) => out.push(format!("cap_idle_min: 원래 바이트 다름 {:02x?} → 안 함", v)),
            None => out.push("cap_idle_min: 읽기 실패".into()),
        }
    }
    if IDLE_ALWAYS.load(Relaxed) {
        let a = base + RVA_CMOVE;
        match rd(a, 8) {
            Some(v) if v == ORIG_CMOVE => unsafe {
                let mut old = 0u32;
                if VirtualProtect((a + 2) as *mut u8, 1, 0x40, &mut old) != 0 {
                    std::ptr::write_volatile((a + 2) as *mut u8, 0x43); // 1바이트 쓰기 = 원자적
                    VirtualProtect((a + 2) as *mut u8, 1, old, &mut old);
                    FlushInstructionCache(GetCurrentProcess(), a as *const u8, 8);
                    out.push("cap_idle_always 적용(0x275fbbb 44→43)".to_string());
                } else { out.push("cap_idle_always: 보호 변경 실패".into()); }
            },
            Some(v) => out.push(format!("cap_idle_always: 원래 바이트 다름 {:02x?} → 안 함", v)),
            None => out.push("cap_idle_always: 읽기 실패".into()),
        }
    }
    if PROBE.load(Relaxed) {
        let a = base + RVA_DISPATCH;
        match rd(a, 17) {
            Some(v) if v == ORIG_DISPATCH && a % 8 == 0 => unsafe {
                let cell = Box::leak(Box::new(0u64)) as *mut u64 as usize;
                STATE_CELL.store(cell, Relaxed);
                let stub = VirtualAlloc(std::ptr::null_mut(), 0x1000, 0x3000, 0x40) as usize;
                if stub == 0 { out.push("capprobe: 스텁 할당 실패".into()); } else {
                    // mov rax,cell / mov [rax],rdx / (원래 12바이트 push) / mov rax,원래+12 / jmp rax
                    let mut c = Vec::new();
                    c.extend_from_slice(&[0x48, 0xB8]); c.extend_from_slice(&(cell as u64).to_le_bytes());
                    c.extend_from_slice(&[0x48, 0x89, 0x10]);
                    c.extend_from_slice(&ORIG_DISPATCH[..12]);
                    c.extend_from_slice(&[0x48, 0xB8]); c.extend_from_slice(&((a + 12) as u64).to_le_bytes());
                    c.extend_from_slice(&[0xFF, 0xE0]);
                    std::ptr::copy_nonoverlapping(c.as_ptr(), stub as *mut u8, c.len());
                    FlushInstructionCache(GetCurrentProcess(), stub as *const u8, c.len());
                    // 진입 12바이트 = mov rax,stub / jmp rax. 실행 중인 서버 스레드가 반쯤 쓴 코드를 밟지 않게:
                    // ① 첫 8바이트를 「jmp $ (EB FE) + 원래 6바이트」로 원자 쓰기 ② 8..12 쓰기 ③ 첫 8바이트 최종값 원자 쓰기
                    let mut j = [0u8; 12];
                    j[0] = 0x48; j[1] = 0xB8; j[2..10].copy_from_slice(&(stub as u64).to_le_bytes()); j[10] = 0xFF; j[11] = 0xE0;
                    let mut old = 0u32;
                    if VirtualProtect(a as *mut u8, 16, 0x40, &mut old) != 0 {
                        let q0 = a as *mut u64;
                        let mut spin = [0u8; 8]; spin.copy_from_slice(&ORIG_DISPATCH[..8]); spin[0] = 0xEB; spin[1] = 0xFE;
                        std::ptr::write_volatile(q0, u64::from_le_bytes(spin));
                        std::ptr::copy_nonoverlapping(j[8..12].as_ptr(), (a + 8) as *mut u8, 4);
                        std::ptr::write_volatile(q0, u64::from_le_bytes(j[0..8].try_into().unwrap_or([0; 8])));
                        VirtualProtect(a as *mut u8, 16, old, &mut old);
                        FlushInstructionCache(GetCurrentProcess(), a as *const u8, 16);
                        out.push(format!("capprobe 훅 설치(디스패처 0x{:x} → 스텁 {:x})", RVA_DISPATCH, stub));
                    } else { out.push("capprobe: 보호 변경 실패".into()); }
                }
            },
            Some(v) => out.push(format!("capprobe: 원래 바이트 다름 {:02x?} → 안 함", v)),
            None => out.push("capprobe: 읽기 실패".into()),
        }
    }
    out.join(" · ")
}

fn map_items(state: usize, off: usize) -> i64 { rd64(state + off).map(|v| v as i64).unwrap_or(-1) }

/// hashbrown 맵(state+off: ctrl·bucket_mask·growth_left·items)에서 원소(크기 0x208)+0x200 bool == 0(미종료) 개수.
/// 원소 i = ctrl − (i+1)×0x208 · ctrl 바이트 최상위 비트 0 = 찬 칸. 읽기만(ReadProcessMemory).
fn unfinished(state: usize, off: usize) -> (i64, i64) { let (o, f, _) = unfinished_ids(state, off); (o, f) }
/// 미종료 원소의 앞 8바이트(열쇠 추정) 목록도 돌려준다 — 같은 항목이 오래 남는지(정체) 보려고
fn unfinished_ids(state: usize, off: usize) -> (i64, i64, Vec<u64>) {
    let (Some(ctrl), Some(mask)) = (rd64(state + off), rd64(state + off + 8)) else { return (-1, -1, vec![]) };
    let (ctrl, n) = (ctrl as usize, mask as usize + 1);
    if ctrl < 0x10000 || n > 1 << 20 { return (-1, -1, vec![]); }
    let Some(cb) = rd(ctrl, n) else { return (-1, -1, vec![]) };
    let (mut full, mut open, mut ids) = (0i64, 0i64, Vec::new());
    for (i, &c) in cb.iter().enumerate() {
        if c & 0x80 != 0 { continue; }
        full += 1;
        let e = ctrl.wrapping_sub((i + 1) * 0x208);
        if let Some(f) = rd(e + 0x200, 1) { if f[0] == 0 { open += 1; if let Some(k) = rd64(e) { ids.push(k); } } }
    }
    (open, full, ids)
}
/// 짧은 기록(5초마다): cap · 미종료 수 · 미종료 리그 경기 열쇠
pub fn brief() -> Option<String> {
    if !PROBE.load(Relaxed) { return None; }
    let cell = STATE_CELL.load(Relaxed);
    if cell == 0 { return None; }
    let st = unsafe { std::ptr::read_volatile(cell as *const u64) } as usize;
    if st == 0 { return None; }
    let cap = map_items(st, 0x1318);
    let (o1, _, k1) = unfinished_ids(st, 0xa70); let (o2, _, k2) = unfinished_ids(st, 0xad0); let (o3, _, k3) = unfinished_ids(st, 0xb00);
    let ks = |v: &Vec<u64>| v.iter().map(|k| format!("{:x}", k)).collect::<Vec<_>>().join(",");
    Some(format!("CAPS cap={} 미종료 {}/{}/{} · 리그[{}] 대회[{}] 솔랭[{}]", cap, o1, o2, o3, ks(&k1), ks(&k2), ks(&k3)))
}

/// 원소 덤프: 미종료 원소 전체 바이트(0x208)를 2초마다 별도 파일에 — 바닐라·협곡 비교로 「무엇을 기다리는지」 필드 찾기용.
/// 협곡 없이도(바닐라) 돌도록 init 에서 따로 시작한다. 읽기만.
pub fn start_dump(path: String) {
    if !PROBE.load(Relaxed) { return; }
    let _ = std::thread::Builder::new().name("sr_cap_dump".into()).spawn(move || {
        let t0 = std::time::Instant::now();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(2000));
            let _ = std::panic::catch_unwind(|| {
                let cell = STATE_CELL.load(Relaxed);
                if cell == 0 { return; }
                let st = unsafe { std::ptr::read_volatile(cell as *const u64) } as usize;
                if st == 0 { return; }
                let mut s = String::new();
                let cap = map_items(st, 0x1318);
                s.push_str(&format!("T {} cap {}\n", t0.elapsed().as_millis(), cap));
                for (tag, off) in [("L", 0xa70usize), ("T", 0xad0), ("S", 0xb00)] {
                    let (Some(ctrl), Some(mask)) = (rd64(st + off), rd64(st + off + 8)) else { continue };
                    let (ctrl, n) = (ctrl as usize, mask as usize + 1);
                    if ctrl < 0x10000 || n > 1 << 16 { continue; }
                    let Some(cb) = rd(ctrl, n) else { continue };
                    for (i, &c) in cb.iter().enumerate() {
                        if c & 0x80 != 0 { continue; }
                        let e = ctrl.wrapping_sub((i + 1) * 0x208);
                        let Some(b) = rd(e, 0x208) else { continue };
                        if b[0x200] != 0 { continue; }
                        let hex: String = b.iter().map(|x| format!("{:02x}", x)).collect();
                        s.push_str(&format!("E {} {}\n", tag, hex));
                    }
                }
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) { use std::io::Write; let _ = f.write_all(s.as_bytes()); }
            });
        }
    });
}

/// SCAN 줄에 붙일 기록
pub fn report() -> String {
    if !PROBE.load(Relaxed) { return String::new(); }
    let cell = STATE_CELL.load(Relaxed);
    if cell == 0 { return " | CAP 훅 없음".into(); }
    let st = unsafe { std::ptr::read_volatile(cell as *const u64) } as usize;
    if st == 0 { return " | CAP 디스패처 아직 안 불림".into(); }
    STATE.store(st, Relaxed);
    let cap = map_items(st, 0x1318);
    let (s1, s2, s3) = (map_items(st, 0xe28), map_items(st, 0xe58), map_items(st, 0xeb8));
    let (r1, r2, r3) = (map_items(st, 0xa88), map_items(st, 0xae8), map_items(st, 0xb18));
    let phys = rd64(st.wrapping_sub(0xc00)).map(|v| v as i64).unwrap_or(-1);
    let n = rd64(st.wrapping_sub(0x5f0)).map(|v| v as i64).unwrap_or(-1);
    let ci = rd64(st.wrapping_sub(0xb68)).map(|v| v as i64).unwrap_or(-1);
    let cb = rd64(st.wrapping_sub(0xa88)).map(|v| v as i64).unwrap_or(-1);
    let (o1, f1) = unfinished(st, 0xa70); let (o2, f2) = unfinished(st, 0xad0); let (o3, f3) = unfinished(st, 0xb00);
    // 서버 결과 큐 Q1/Q2/Q3 = 서버 프레임 +0x1f0/+0x208/+0x220 의 Vec(24B) — 필드 순서 미확정이라 3칸 그대로(len 은 작은 수일 것)
    let frame = st.wrapping_sub(0xce0);
    let q = |o: usize| -> String { (0..3).map(|k| rd64(frame + o + k * 8).map(|v| if v < 1 << 20 { v.to_string() } else { "p".into() }).unwrap_or("?".into())).collect::<Vec<_>>().join(",") };
    format!(" | CAP cap={} (idle {} · busy {} · 워커 {}) · 구독맵 items {}/{}/{} · 진행중맵 items {}/{}/{} · ★미종료 {}/{}/{} (합 {} · 찬칸 {}/{}/{}) · 결과큐 Q1[{}] Q2[{}] Q3[{}]",
        cap, ci, cb, n, s1, s2, s3, r1, r2, r3, o1, o2, o3, o1.max(0) + o2.max(0) + o3.max(0), f1, f2, f3, q(0x1f0), q(0x208), q(0x220))
}
