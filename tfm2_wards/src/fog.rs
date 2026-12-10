//! 화면 안개에 와드 시야 넣기 + 일찍 사라진 와드 그림 끄기(v0.1.4) (v0.1.2 · 12-10 유저: 「시야 밝혀지면 밝아지잖아 — 와드 범위도 밝혀야」)
//! 화면 안개는 시뮬 시야판을 읽지 않는다 — 화면 쪽 격자 함수가 렌더마다 화면 유닛 위치 + 칸 가시표로 30×30 bool 을 새로 만든다
//!   (REPORT tfm2_wards\RE\2026-12-10_경기화면-안개-렌더.md). 그 함수 진입에 걸어 원본을 부른 뒤 out 에 와드 칸 시야를 1 로 OR 한다
//!   → 본화면 안개·이펙트 가림·미니맵 안개 3곳에 함께 적용.
//! 격자 함수 = 정식 0.8.0 RVA 0x3540d00 `fn(out:*mut [u8;900], view:*const GameView, assets, camera:u8)` (0.8.0b 0x2f32820)
//!   camera 0 = 양 팀 · 1 = 블루 · 2 = 레드 · 값은 1 만 쓴다(2 = 「전부 보임」 표시).
//! 시점: 시뮬은 화면보다 먼저 끝까지 돈다 → 화면 경기 시뮬이 남긴 와드 이력(팀·칸·시작 틱·끝 틱)을 화면 재생 틱으로 고른다.
//!   화면 재생 틱 = GameView+0x2E8 u64(정식 0.8.0 · 0.8.0b +0x2D0 · tfm2_inhibitor timer.rs GV_PLAYED 와 같음).
//! 진입부 12B 가 알던 바이트가 아니면 걸지 않는다(안개만 예전처럼 · 게임은 그대로). 이미 다른 모드의 12B 점프(48 b8 .. ff e0)면 그 뒤에 잇는다.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

const RVA_FOG_GRID: usize = 0x3540d00;
const PROLOGUE: [u8; 17] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0xb8, 0x38, 0x3b, 0x01, 0x00];
const GV_PLAYED: usize = 0x2E8;

/// 화면에 보이는 경기(시뮬 출처 2 화면 재생 · 3 관전 · 4 다시보기)의 와드 이력
/// life = 와드 수명(틱) · killed = 화면 그림을 이미 끈 이력 번호(수명 전에 사라진 와드)
pub struct ViewWards { pub key: String, pub cache: Vec<Vec<usize>>, pub hist: Vec<(usize, usize, usize, usize)>, pub life: usize, pub killed: Vec<bool> }
pub static VIEW: Mutex<Option<ViewWards>> = Mutex::new(None);
static ORIG: AtomicUsize = AtomicUsize::new(0);
pub static CALLS: AtomicUsize = AtomicUsize::new(0);
pub static LIT: AtomicUsize = AtomicUsize::new(0);
/// 12-10 진단(유저 「레드만/블루만 보기를 눌러도 와드 시야가 같다」): 마지막으로 본 camera 값(바뀔 때마다 한 줄 기록) · 999 = 아직 없음
static LAST_CAM: AtomicUsize = AtomicUsize::new(999);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn VirtualAlloc(addr: usize, size: usize, t: u32, p: u32) -> usize;
    fn VirtualProtect(addr: usize, size: usize, p: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(h: isize, addr: usize, size: usize) -> i32;
}

type GridFn = unsafe extern "win64" fn(usize, usize, usize, usize) -> usize;

unsafe extern "win64" fn detour(out: usize, view: usize, assets: usize, camera: usize) -> usize {
    let o = ORIG.load(Relaxed);
    let f: GridFn = std::mem::transmute(o);
    let r = f(out, view, assets, camera);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { kill_early(view); add_wards(out, view, (camera & 0xff) as u8) }));
    r
}

/// 화면 이펙트 목록(GameView+0x40 Vec<EffectView> · cap/ptr+0x48/len+0x50 · 원소 0x50 · 정식 0.8.0 — RE\2026-12-10_화면-이펙트-재생구조.md)
const GV_FX_PTR: usize = 0x48;
const GV_FX_LEN: usize = 0x50;
const FX_STRIDE: usize = 0x50;
pub static KILLS: AtomicUsize = AtomicUsize::new(0);

/// 수명 전에 사라진 와드(한 사람 한도를 넘어 오래된 것이 지워짐)의 그림을 끈다:
///   화면 재생 틱이 그 와드가 사라진 틱을 지나면, 같은 자리·와드 태그의 AnimationLoop(tag 6) 하나의 max_time(+0x10)을 0 으로 → 게임이 다음 틱에 스스로 지운다.
fn kill_early(view: usize) {
    let Some(played) = crate::mem::word(view + GV_PLAYED) else { return };
    let Ok(mut g) = VIEW.try_lock() else { return };
    let Some(v) = g.as_mut() else { return };
    if v.killed.len() < v.hist.len() { v.killed.resize(v.hist.len(), false); }
    let due: Vec<usize> = (0..v.hist.len()).filter(|&i| {
        let (_, _, start, end) = v.hist[i];
        let early = end < start + v.life;
        if !early || played < end { v.killed[i] = false; return false; } // 되감기면 다시 끌 수 있게
        !v.killed[i] && played < start + v.life
    }).collect();
    if due.is_empty() { return; }
    let (Some(ptr), Some(len)) = (crate::mem::word(view + GV_FX_PTR), crate::mem::word(view + GV_FX_LEN)) else { return };
    if len == 0 || len > 4096 { return; }
    let mut buf = vec![0u8; len * FX_STRIDE];
    if !crate::mem::read_buf(ptr, &mut buf) { return; }
    let f32_at = |e: &[u8], o: usize| f32::from_le_bytes([e[o], e[o + 1], e[o + 2], e[o + 3]]);
    let u64_at = |e: &[u8], o: usize| u64::from_le_bytes(e[o..o + 8].try_into().unwrap_or([0; 8]));
    for i in due {
        let (team, cell, _, _) = v.hist[i];
        let (x, y) = crate::matchhook::fx_pos(team, cell);
        let (fx, fy) = (x as f32 * 0.001, y as f32 * 0.001);
        // 같은 자리 와드 인스턴스 중 가장 오래된 것(time 이 가장 큰 것) 하나
        let mut best: Option<(usize, f32)> = None;
        for k in 0..len {
            let e = &buf[k * FX_STRIDE..(k + 1) * FX_STRIDE];
            if e[0] != 6 || f32_at(e, 0x10) <= 0.0 { continue; }
            if (f32_at(e, 4) - fx).abs() > 0.01 || (f32_at(e, 8) - fy).abs() > 0.01 { continue; }
            let (tp, tl) = (u64_at(e, 0x38) as usize, u64_at(e, 0x40) as usize);
            if tl < 5 || tl > 32 { continue; }
            let mut name = vec![0u8; tl];
            if !crate::mem::read_buf(tp, &mut name) || !name.starts_with(b"ward_") { continue; }
            let age = f32_at(e, 0xC);
            if best.map_or(true, |(_, a)| age > a) { best = Some((k, age)); }
        }
        if let Some((k, _)) = best {
            if crate::mem::write_buf(ptr + k * FX_STRIDE + 0x10, &0f32.to_le_bytes()) {
                buf[k * FX_STRIDE + 0x10..k * FX_STRIDE + 0x14].copy_from_slice(&0f32.to_le_bytes());
                v.killed[i] = true; KILLS.fetch_add(1, Relaxed);
            }
        }
    }
}

fn add_wards(out: usize, view: usize, camera: u8) {
    CALLS.fetch_add(1, Relaxed);
    if camera > 2 { return; }
    let Some(played) = crate::mem::word(view + GV_PLAYED) else { return };
    let Ok(g) = VIEW.try_lock() else { return }; // 시뮬 쪽이 쓰는 중이면 이 프레임은 넘김(렌더를 막지 않게)
    let Some(v) = g.as_ref() else { return };
    let live: Vec<&(usize, usize, usize, usize)> = v.hist.iter()
        .filter(|&&(team, _, start, end)| played >= start && played < end && (camera == 0 || team == camera as usize - 1)).collect();
    if LAST_CAM.swap(camera as usize, Relaxed) != camera as usize {
        let now = |tm: usize| v.hist.iter().filter(|&&(team, _, s, e)| team == tm && played >= s && played < e).count();
        crate::log(&format!("{{\"t\":\"fogcam\",\"camera\":{camera},\"played\":{played},\"wards_now\":[{},{}],\"shown\":{}}}", now(0), now(1), live.len()));
    }
    if live.is_empty() { return; }
    // 격자를 한 번에 읽고 고쳐 한 번에 쓴다(칸마다 쓰면 프레임당 수천 번 시스템 호출)
    let mut grid = [0u8; 900];
    if !crate::mem::read_buf(out, &mut grid) { return; }
    if grid[0] == 2 { return; } // 「전부 보임」 표시면 손대지 않는다
    let mut changed = false;
    for &&(_, cell, _, _) in &live {
        let Some(list) = v.cache.get(cell) else { continue };
        for &c in list { if c < 900 && grid[c] == 0 { grid[c] = 1; changed = true; } }
    }
    if changed && crate::mem::write_buf(out, &grid) { LIT.fetch_add(1, Relaxed); }
}

/// 설치(게임 시작 때 한 번) — 결과 한 줄을 돌려준다
pub fn install() -> String {
    unsafe {
        let base = GetModuleHandleW(std::ptr::null());
        if base == 0 { return "안개 훅: 게임 모듈 없음".into(); }
        let at = base + RVA_FOG_GRID;
        let mut cur = [0u8; 17];
        for (k, b) in cur.iter_mut().enumerate() { match crate::mem::byte(at + k) { Some(x) => *b = x, None => return "안개 훅: 진입부 못 읽음".into() } }
        // 트램폴린: [원래 12B 또는 비움] + jmp [rip] → (원래 함수 +12 또는 앞 모드의 점프 대상)
        let tr = VirtualAlloc(0, 64, 0x3000, 0x40);
        if tr == 0 { return "안개 훅: 트램폴린 할당 실패".into(); }
        let mut code: Vec<u8> = vec![];
        let chained = cur[0] == 0x48 && cur[1] == 0xb8 && cur[10] == 0xff && cur[11] == 0xe0;
        if chained {
            let tgt = usize::from_le_bytes(cur[2..10].try_into().unwrap_or([0; 8]));
            code.extend_from_slice(&[0xff, 0x25, 0, 0, 0, 0]); code.extend_from_slice(&tgt.to_le_bytes());
        } else if cur == PROLOGUE {
            code.extend_from_slice(&cur[..12]);
            code.extend_from_slice(&[0xff, 0x25, 0, 0, 0, 0]); code.extend_from_slice(&(at + 12).to_le_bytes());
        } else {
            return format!("안개 훅: 진입부가 다름(버전이 다름?) {:02x?} — 안 걺", &cur[..12]);
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), tr as *mut u8, code.len());
        ORIG.store(tr, Relaxed);
        // 진입부 12B = movabs rax, detour ; jmp rax (rax 는 인자가 아니고 원래 다음 명령이 eax 를 덮는다)
        let mut patch = vec![0x48u8, 0xb8]; patch.extend_from_slice(&(detour as usize).to_le_bytes()); patch.extend_from_slice(&[0xff, 0xe0]);
        let mut old = 0u32;
        if VirtualProtect(at, 12, 0x40, &mut old) == 0 { return "안개 훅: 보호 해제 실패".into(); }
        std::ptr::copy_nonoverlapping(patch.as_ptr(), at as *mut u8, 12);
        VirtualProtect(at, 12, old, &mut old);
        FlushInstructionCache(-1, at, 12);
        format!("안개 훅: 설치 RVA {RVA_FOG_GRID:#x}{}", if chained { " (앞 모드 훅 뒤에 이음)" } else { "" })
    }
}
