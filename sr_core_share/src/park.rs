//! park — 안 쓰는 엔진 뷰를 접어 두고(뷰를 내려 커밋 반환 · 주소 자리는 예약 유지), 다시 쓰이면 예외 처리기에서 되살린다 (2026-12-02).
//!
//! 왜: 쓰기 시 복사 뷰는 올라가 있는 동안 뷰 크기(22.5MB)만큼 커밋을 잡는다. 판단용 스냅숏 세계 수백 개가 이걸 쥐고 있어
//!     실제 RAM 은 줄었어도 커밋(할당 한도)은 원래 방식과 같았다(§3x). 접힌 뷰는 「템플릿과 다른 페이지」만 우리 힙에 남긴다.
//! 상태: FREE → ACTIVE ⇄ (PARKING → PARKED → RESTORING) → ACTIVE.
//! ⚠ 예외 처리기(veh·handle·restore)는 힙 할당·std 잠금·format!·패닉 금지 — 원자 변수·커널 호출·메모리 복사만.
#![allow(dead_code)]
use crate::loader::{self, PhApi, PhView, Template};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::*};

pub const FREE: u32 = 0;
pub const ACTIVE: u32 = 1;
pub const PARKING: u32 = 2;
pub const PARKED: u32 = 3;
pub const RESTORING: u32 = 4;
const MAXV: usize = 8192;
const PG: usize = 0x1000;

pub struct Slot {
    pub base: AtomicUsize,
    pub state: AtomicU32,
    pub last_ms: AtomicU64,
    store: AtomicUsize,      // 접을 때 남긴 페이지: [u32 이미지 RVA][4096B] 반복 (Box<[u8]> 를 leak 한 포인터)
    store_len: AtomicUsize,
    store_used: AtomicBool,  // 되살릴 때 다 썼다 → 다음 정리 때 해제
    pdata: AtomicUsize,      // 뷰별 예외표 사본(Box<[u8]> leak)
    pdata_len: AtomicUsize,
}
#[allow(clippy::declare_interior_mutable_const)]
const SLOT0: Slot = Slot { base: AtomicUsize::new(0), state: AtomicU32::new(FREE), last_ms: AtomicU64::new(0), store: AtomicUsize::new(0), store_len: AtomicUsize::new(0), store_used: AtomicBool::new(false), pdata: AtomicUsize::new(0), pdata_len: AtomicUsize::new(0) };
pub static SLOTS: [Slot; MAXV] = [SLOT0; MAXV];
static HIGH: AtomicUsize = AtomicUsize::new(0);

static TMPL: AtomicUsize = AtomicUsize::new(0);   // &'static Template
static API: AtomicUsize = AtomicUsize::new(0);    // &'static PhApi
static TVIEW: AtomicUsize = AtomicUsize::new(0);  // 읽기 전용 템플릿 뷰(비교 기준)
static SIZE: AtomicUsize = AtomicUsize::new(0);
static VEH_ON: AtomicBool = AtomicBool::new(false);

pub static N_PARK: AtomicU64 = AtomicU64::new(0);
pub static N_RESTORE: AtomicU64 = AtomicU64::new(0);
pub static N_RESTORE_FAIL: AtomicU64 = AtomicU64::new(0);
pub static N_VEH: AtomicU64 = AtomicU64::new(0);
pub static N_VEH_RETRY: AtomicU64 = AtomicU64::new(0);
pub static N_STORE_BYTES: AtomicU64 = AtomicU64::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn SwitchToThread() -> i32;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn AddVectoredExceptionHandler(first: u32, h: usize) -> usize;
    fn GetCurrentProcessId() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn OpenThread(access: u32, inherit: i32, tid: u32) -> isize;
    fn SuspendThread(h: isize) -> u32;
    fn ResumeThread(h: isize) -> u32;
    fn GetThreadContext(h: isize, ctx: *mut u8) -> i32;
    fn CloseHandle(h: isize) -> i32;
}
#[link(name = "ntdll")]
extern "system" {
    fn NtGetNextThread(process: isize, thread: isize, access: u32, attrs: u32, flags: u32, new: *mut isize) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetThreadId(h: isize) -> u32; }

// ───────── 되살리는 동안 다른 스레드 멈추기 ─────────
// 왜(park_test 12-02 실측): 뷰를 다시 올린 뒤 저장 페이지를 되돌리기 전 틈에 다른 스레드가 오류 없이 템플릿 값(옛 값)을 읽었다(20건).
// 게임도 한 세계를 여러 작업 스레드가 같이 만질 수 있다 → 되살리는 동안만 이 프로세스의 다른 스레드를 모두 멈춘다(드묾 · ~1ms).
// 예외 처리기 안에서 돌므로 할당 없음: 스레드 목록 버퍼·핸들 배열을 미리 잡아 둔다. 한 번에 하나만(WORLD_LOCK).
static WORLD_LOCK: AtomicBool = AtomicBool::new(false);
static SYSINFO: AtomicUsize = AtomicUsize::new(0);      // NtQuerySystemInformation 버퍼(8MB leak)
const SYSINFO_LEN: usize = 8 << 20;
const MAXT: usize = 2048;
#[allow(clippy::declare_interior_mutable_const)]
const H0: AtomicUsize = AtomicUsize::new(0);
static HANDLES: [AtomicUsize; MAXT] = [H0; MAXT];
pub static N_STOP_WORLD: AtomicU64 = AtomicU64::new(0);
pub static N_STOP_FAIL: AtomicU64 = AtomicU64::new(0);

#[repr(C, align(16))]
struct Ctx64([u8; 1232]);

/// 다른 스레드를 모두 멈춘다 → 멈춘 수. (NtGetNextThread 로 이 프로세스 스레드만 훑는다 — 시스템 전체 목록 조회보다 훨씬 빠름)
fn stop_world() -> Option<usize> {
    let me = unsafe { GetCurrentThreadId() };
    let mut n = 0usize;
    let mut cur: isize = 0;
    loop {
        let mut next: isize = 0;
        // ACCESS = SUSPEND_RESUME(0x2) | GET_CONTEXT(0x8) | QUERY_LIMITED_INFORMATION(0x800)
        let st = unsafe { NtGetNextThread(-1, cur, 0x0002 | 0x0008 | 0x0800, 0, 0, &mut next) };
        if cur != 0 && (n == 0 || HANDLES[n - 1].load(Relaxed) as isize != cur) { unsafe { CloseHandle(cur); } }
        if st < 0 || next == 0 { break; }
        cur = next;
        if unsafe { GetThreadId(next) } == me || n >= MAXT { continue; }
        if unsafe { SuspendThread(next) } == u32::MAX { continue; }
        // SuspendThread 는 비동기 → 컨텍스트를 읽어 실제로 멈췄는지 동기화
        let mut c = Ctx64([0u8; 1232]);
        unsafe { std::ptr::write_unaligned(c.0.as_mut_ptr().add(0x30) as *mut u32, 0x0010_0001); GetThreadContext(next, c.0.as_mut_ptr()); }
        HANDLES[n].store(next as usize, Relaxed);
        n += 1;
    }
    Some(n)
}
fn resume_world(n: usize) {
    for k in 0..n {
        let h = HANDLES[k].swap(0, Relaxed) as isize;
        if h != 0 { unsafe { ResumeThread(h); CloseHandle(h); } }
    }
}
fn now() -> u64 { unsafe { GetTickCount64() } }
fn tmpl() -> Option<&'static Template> { let p = TMPL.load(Acquire); if p == 0 { None } else { Some(unsafe { &*(p as *const Template) }) } }
fn api() -> Option<&'static PhApi> { let p = API.load(Acquire); if p == 0 { None } else { Some(unsafe { &*(p as *const PhApi) }) } }

/// 한 번: 템플릿·API·비교 기준 뷰를 등록하고 예외 처리기를 맨 앞에 건다.
pub fn init(t: &'static Template, a: &'static PhApi, tview: usize) {
    SIZE.store(t.image_size, Relaxed);
    TVIEW.store(tview, Relaxed);
    API.store(a as *const PhApi as usize, Release);
    TMPL.store(t as *const Template as usize, Release);
    if !VEH_ON.swap(true, SeqCst) { unsafe { AddVectoredExceptionHandler(1, veh as usize); } }
}

/// 새 뷰 등록 → 칸 번호
pub fn add(v: PhView) -> Option<usize> {
    let PhView { base, pdata } = v;
    let plen = pdata.len();
    let pptr = Box::into_raw(pdata) as *mut u8 as usize;
    for i in 0..MAXV {
        let s = &SLOTS[i];
        if s.state.load(Acquire) == FREE && s.base.compare_exchange(0, usize::MAX, AcqRel, Acquire).is_ok() {
            s.pdata.store(pptr, Relaxed); s.pdata_len.store(plen, Relaxed);
            s.store.store(0, Relaxed); s.store_len.store(0, Relaxed); s.store_used.store(false, Relaxed);
            s.last_ms.store(now(), Relaxed);
            s.state.store(ACTIVE, Release);
            s.base.store(base, Release);
            HIGH.fetch_max(i + 1, AcqRel);
            return Some(i);
        }
    }
    // 칸이 없다 → 뷰를 완전히 내리고 실패
    let pdata: Box<[u8]> = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pptr as *mut u8, plen)) };
    if let Some(a) = api() { loader::ph_release(a, &PhView { base, pdata }, true); }
    None
}

fn slot_of(base: usize) -> Option<usize> { (0..HIGH.load(Acquire)).find(|&i| SLOTS[i].base.load(Acquire) == base) }

fn free_store(s: &Slot) {
    let p = s.store.swap(0, AcqRel); let n = s.store_len.swap(0, AcqRel);
    if p != 0 { unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p as *mut u8, n))); } N_STORE_BYTES.fetch_sub(n as u64, Relaxed); }
    s.store_used.store(false, Relaxed);
}

/// 완전 해제(FreeLibrary). 접는/되살리는 중이면 끝날 때까지 기다린다.
pub fn remove(base: usize) -> bool {
    let (Some(i), Some(a)) = (slot_of(base), api()) else { return false };
    let s = &SLOTS[i];
    let was = loop {
        let st = s.state.load(Acquire);
        if (st == ACTIVE || st == PARKED) && s.state.compare_exchange(st, PARKING, AcqRel, Acquire).is_ok() { break st; }
        if st == FREE { return false; }
        std::hint::spin_loop();
    };
    let pptr = s.pdata.swap(0, AcqRel); let plen = s.pdata_len.swap(0, AcqRel);
    let pdata: Box<[u8]> = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pptr as *mut u8, plen)) };
    let v = PhView { base, pdata };
    loader::ph_release(a, &v, was == ACTIVE);
    drop(v);
    free_store(s);
    s.base.store(0, Release);
    s.state.store(FREE, Release);
    true
}

/// 되살리기 — ⚠ 예외 처리기에서도 불린다(할당·잠금·패닉 없음).
fn restore(i: usize) -> bool {
    let s = &SLOTS[i];
    let (Some(t), Some(a)) = (tmpl(), api()) else { return false };
    let b = s.base.load(Acquire);
    if !loader::ph_attach(t, a, b) { N_RESTORE_FAIL.fetch_add(1, Relaxed); return false; }
    let p = s.store.load(Acquire); let n = s.store_len.load(Acquire);
    if p != 0 {
        let mut o = 0usize;
        while o + 4 + PG <= n {
            let rva = unsafe { std::ptr::read_unaligned((p + o) as *const u32) } as usize;
            unsafe { std::ptr::copy_nonoverlapping((p + o + 4) as *const u8, (b + rva) as *mut u8, PG); }
            o += 4 + PG;
        }
        s.store_used.store(true, Release);
    }
    s.last_ms.store(now(), Relaxed);
    N_RESTORE.fetch_add(1, Relaxed);
    true
}

/// 이 칸을 쓸 수 있는 상태로(접혀 있으면 되살림). 예외 처리기·RPM 가로채기 공용.
fn ensure_active(i: usize) -> bool {
    let s = &SLOTS[i];
    let mut spins = 0u32;
    loop {
        match s.state.load(Acquire) {
            ACTIVE => return true,
            PARKED => {
                // 전역 잠금(한 번에 한 스레드만 세상을 멈춘다) — 못 잡으면 잠깐 양보 후 다시
                if WORLD_LOCK.compare_exchange(false, true, AcqRel, Acquire).is_err() {
                    spins += 1; if spins % 64 == 0 { unsafe { SwitchToThread(); } } else { std::hint::spin_loop(); }
                    continue;
                }
                if s.state.compare_exchange(PARKED, RESTORING, AcqRel, Acquire).is_ok() {
                    let stopped = stop_world();
                    if stopped.is_none() { N_STOP_FAIL.fetch_add(1, Relaxed); }
                    N_STOP_WORLD.fetch_add(1, Relaxed);
                    let ok = restore(i);
                    s.state.store(if ok { ACTIVE } else { PARKED }, Release);
                    if let Some(n) = stopped { resume_world(n); }
                    WORLD_LOCK.store(false, Release);
                    return ok;
                }
                WORLD_LOCK.store(false, Release);
            }
            PARKING | RESTORING => { spins += 1; if spins % 64 == 0 { unsafe { SwitchToThread(); } } else { std::hint::spin_loop(); } }
            _ => return false,
        }
    }
}

/// addr..addr+len 과 겹치는 뷰를 모두 쓸 수 있는 상태로(바깥 dll 의 ReadProcessMemory·VirtualQuery 등 예외를 안 내는 경로용).
pub fn ensure_range(addr: usize, len: usize) {
    let size = SIZE.load(Relaxed);
    if size == 0 { return; }
    for i in 0..HIGH.load(Acquire) {
        let b = SLOTS[i].base.load(Acquire);
        if b != 0 && b != usize::MAX && addr < b + size && addr + len.max(1) > b {
            let st = SLOTS[i].state.load(Acquire);
            if st != ACTIVE { ensure_active(i); }
        }
    }
}

#[repr(C)]
struct ExcRecord { code: u32, flags: u32, rec: usize, addr: usize, nparams: u32, _pad: u32, info: [usize; 15] }
#[repr(C)]
struct ExcPointers { rec: *const ExcRecord, ctx: usize }

/// 예외 처리기: 접힌 뷰 주소에 대한 접근 오류만 처리.
unsafe extern "system" fn veh(ep: *mut ExcPointers) -> i32 {
    if ep.is_null() || (*ep).rec.is_null() { return 0; }
    let r = &*(*ep).rec;
    if r.code != 0xC000_0005 || r.nparams < 2 { return 0; }
    let kind = r.info[0]; let addr = r.info[1];
    let size = SIZE.load(Relaxed);
    if size == 0 { return 0; }
    let hi = HIGH.load(Acquire);
    for i in 0..hi {
        let b = SLOTS[i].base.load(Acquire);
        if b != 0 && b != usize::MAX && addr >= b && addr < b + size {
            N_VEH.fetch_add(1, Relaxed);
            let s = &SLOTS[i];
            if s.state.load(Acquire) == ACTIVE {
                // 다른 스레드가 이미 되살렸거나(재시도) 진짜 오류
                if loader::access_ok(addr, kind == 1) { N_VEH_RETRY.fetch_add(1, Relaxed); return -1; }
                return 0;
            }
            return if ensure_active(i) { -1 } else { 0 };
        }
    }
    0
}

/// age_ms 이상 되살린 적 없는 ACTIVE 뷰를 접는다. 반환 = (이번에 접은 수, 남긴 바이트). 정리 스레드에서만 부른다.
pub fn park_idle(age_ms: u64) -> (usize, usize) {
    let (Some(t), Some(a)) = (tmpl(), api()) else { return (0, 0) };
    let tv = TVIEW.load(Relaxed);
    if tv == 0 || loader::writable_sections(t).next().is_none() { return (0, 0); }
    let t_now = now();
    let (mut n, mut bytes) = (0usize, 0usize);
    for i in 0..HIGH.load(Acquire) {
        let s = &SLOTS[i];
        // 다 쓴 저장분 정리
        if s.store_used.load(Acquire) && s.state.load(Acquire) == ACTIVE { free_store(s); }
        if s.state.load(Acquire) != ACTIVE || t_now.saturating_sub(s.last_ms.load(Relaxed)) < age_ms { continue; }
        if s.state.compare_exchange(ACTIVE, PARKING, AcqRel, Acquire).is_err() { continue; }
        let b = s.base.load(Acquire);
        let mut old = 0u32;
        // 모든 쓰기 섹션을 보호한 다음 비교한다. 쓰기 예외는 접기가 끝날 때까지 기다린다.
        let mut frozen = 0;
        for sec in loader::writable_sections(t) {
            if unsafe { VirtualProtect((b + sec.va) as *mut u8, sec.vsize, 0x02, &mut old) } == 0 { break; }
            frozen += 1;
        }
        if frozen != loader::writable_sections(t).count() {
            for sec in loader::writable_sections(t).take(frozen) {
                unsafe { VirtualProtect((b + sec.va) as *mut u8, sec.vsize, 0x08, &mut old); }
            }
            s.state.store(ACTIVE, Release);
            continue;
        }
        // 2) 템플릿과 다른 쪽만 남긴다
        if s.store_used.load(Acquire) { free_store(s); }
        let mut buf: Vec<u8> = Vec::new();
        for sec in loader::writable_sections(t) {
            for off in (0..sec.vsize).step_by(PG) {
                let rva = sec.va + off;
                let len = (sec.vsize - off).min(PG);
                let x = unsafe { std::slice::from_raw_parts((b + rva) as *const u8, len) };
                let y = unsafe { std::slice::from_raw_parts((tv + rva) as *const u8, len) };
                if x != y {
                    buf.extend_from_slice(&(rva as u32).to_le_bytes());
                    buf.extend_from_slice(x);
                    buf.resize(buf.len() + PG - len, 0);
                }
            }
        }
        let blen = buf.len();
        // 3) 뷰를 내린다(주소 자리 유지)
        if !loader::ph_detach(a, b) {
            for sec in loader::writable_sections(t) {
                unsafe { VirtualProtect((b + sec.va) as *mut u8, sec.vsize, 0x08, &mut old); }
            }
            s.state.store(ACTIVE, Release);
            continue;
        }
        if blen > 0 {
            let bx = buf.into_boxed_slice();
            s.store_len.store(blen, Release);
            s.store.store(Box::into_raw(bx) as *mut u8 as usize, Release);
            N_STORE_BYTES.fetch_add(blen as u64, Relaxed);
        }
        s.store_used.store(false, Release);
        s.state.store(PARKED, Release);
        N_PARK.fetch_add(1, Relaxed);
        n += 1; bytes += blen;
    }
    (n, bytes)
}

/// (ACTIVE, PARKED, 기타) 칸 수
pub fn counts() -> (usize, usize, usize) {
    let (mut a, mut p, mut o) = (0, 0, 0);
    for i in 0..HIGH.load(Acquire) { match SLOTS[i].state.load(Acquire) { ACTIVE => a += 1, PARKED => p += 1, FREE => {}, _ => o += 1 } }
    (a, p, o)
}
pub fn is_view(base: usize) -> bool { slot_of(base).is_some() }
