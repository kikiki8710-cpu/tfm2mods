use crate::{arena, arena_placement, arena_playback, log, mem, native::{self, Branch}, pin_module};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

const TITLE_UPDATE: usize = 0x973cf0;
const BUILD_DEMO: usize = 0x2de6f0;
// 0.8.0b(2026-12-02 G2 재핀): 타이틀 상태 오프셋 = 신 TITLE_UPDATE 디스어셈 대조(구 lea [r+0x490]/[r+0x2ad0]/[r+0x48e0]·mov [r+0x870]·[r+0x4928]
//   → 신 0x590/0x2c50/0x4a60/0x9b0/0x4aa8) · 장면 enum 0x4940→0x1e630(같은 정리 블록이 3 을 씀: 구 e0d09e ↔ 신 d2001e) · 데모 그리기 상태 0x400→0x440(BUILD_DEMO memcpy)
const DRAW_STATE: usize = 0x4120;
const DRAW_SIZE: usize = 0x458;
// 0.8.0: 데모 출력 안 sim 위치 = +0x460(BUILD_DEMO: mov r8d,0x458 memcpy 뒤 add rcx,0x460 · 0x1e10 memcpy) — 구 = DRAW_SIZE 바로 뒤
const DEMO_SIM: usize = 0x460;
const SIM: usize = 0x30;
const SIM_SIZE: usize = 0x1e10;
const DEMO_MODELS: usize = SIM + SIM_SIZE;
const TITLE_SCENE: usize = 0x267f8;
const PLAYBACK_LIMIT: usize = 0x4100;
const TITLE_VIEW_OPTIONS: usize = 0x4558;
const CAMERA_REQUEST: usize = 0x30;
// 0.8.0b: World 시드·틱 +0x142f8/+0x14300 → +0x143c8/+0x143d0 (World vtable +0x20/+0x28 게터 대조) · GameSetting 0x1538 → 0x1578(Arc 0x1548→0x1588)
// 0.8.0: World 시드·틱 Δ+0x18(moba vt +0x20/+0x28/+0x2c0/+0x2c8 게터 · 0x143e0/0x143e8) · GameSetting 0x1578 그대로(BUILD_DEMO memcpy)
const W_SEED: usize = 0x143e0;
const W_TICK: usize = 0x143e8;
const GAME_SETTING_SIZE: usize = 0x1578;
// 0.8.0b: Player 쿨다운 +0x890 → +0x8f0(EXPERIENCE 함수의 Player 필드 0x828~0x8c0 전부 Δ+0x60 · 0x880→0x8e0·0x8b8→0x918 사이라 균일)
// 0.8.0: Player 필드 Δ+0xc0(EXPERIENCE 9쌍 0x888..0x920 -> 0x948..0x9e0 · SIM_STEP 0x880->0x940·0x910->0x9d0) -> 쿨다운 0x9b0
const PLAYER_COOLDOWN: usize = 0x9b0;
// 0.8.0b: 개체(Entity) 오프셋 — 시전 개시 함수 구 0x1be33f0 ↔ 신 0x1ca75f0 대조(사거리 버프 0x430→0x4a8 · 칸 0x488→0x500(보폭 0x38 그대로) ·
//   레벨 0x5c0→0x648 · 몸집 0x678→0x708 · 몸집 배율 0x468→0x4e0)
const ENT_RANGE_BUFF: usize = 0x4a8;
const ENT_SLOTS: usize = 0x500;
const ENT_LEVEL: usize = 0x648;
const ENT_RADIUS: usize = 0x708;
const ENT_RADIUS_MULT: usize = 0x4e0;
// 0.8.0b: 그리기 상태(view) 안 틱 +0x290→+0x2d0 · 카메라 +0x110→+0x120 (DRAW_UPDATE 구 0xd24e80 ↔ 신 0x98bcb0 의 rsi=view 변위 대조: 5회·3회 그대로 이동)
// 0.8.0: view Δ+0x18(DRAW_UPDATE offsets_shifts 18쌍 · 0x2d0->0x2e8 · 0x120->0x138). 개체(Entity) 오프셋은 그대로(시전 개시 3함수 명령·변위 동일)
const VIEW_TICK: usize = 0x2e8;
const VIEW_CAMERA: usize = 0x138;

const GAME_LAUNCH: usize = 0x15b71b0;
const BASE_ROSTER: usize = 0x1981710;
const MODDED_ROSTER: usize = 0x1991460;
const CHOOSE_AT_RANDOM: usize = 0x3c30b0;
const REMOVE_PICKED: usize = 0x298fc0;
const DROP_DRAW_STATE: usize = 0x953f70;
const DROP_SIM: usize = 0x9578e0;
const SIM_STEP: usize = 0x15af8d0;
const DRAW_UPDATE: usize = 0xd2f130;
const EXPERIENCE: usize = 0x1bcdf30;
const MOBA_WORLD_VTABLE: usize = 0x48ec848;
const TITLE_PREFETCH_WORLD_VTABLE: usize = 0x49557a8;

static BASE: AtomicUsize = AtomicUsize::new(0);
static BUILD_COUNTS: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(0)];
static SHOW_ARENA: AtomicU8 = AtomicU8::new(0);
static PLAYBACK_ACTIVE: AtomicU8 = AtomicU8::new(0);
static LAST_ATTEMPT: AtomicU64 = AtomicU64::new(0);
static ACTIVE_SEED: AtomicU64 = AtomicU64::new(0);
static BASE_CHAMPIONS: OnceLock<Vec<String>> = OnceLock::new();
static ARENA_CHAMPIONS: OnceLock<Vec<String>> = OnceLock::new();

thread_local! {
    static BUILD: RefCell<Option<Arc<arena::Run>>> = const { RefCell::new(None) };
    static BUILD_ASSETS: Cell<usize> = const { Cell::new(0) };
    static EXPERIENCE_SIM: Cell<Option<Simulation>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Simulation {
    world: usize,
    vtable: usize,
    setting: usize,
    seed: u64,
}

impl Simulation {
    fn from_controller(base: usize, controller: usize) -> Option<Self> {
        let world = native::word(controller + 0x1b40)?;
        let vtable = native::word(controller + 0x1b48)?;
        // The controller owns Arc<GameSetting>. The native tick context
        // borrows the payload at ArcInner + 0x10, past its reference counts.
        let setting = native::word(controller + 0x1dd0)?.checked_add(0x10)?;
        if vtable != base + MOBA_WORLD_VTABLE || !mem::range_ok(setting, GAME_SETTING_SIZE) {
            return None;
        }
        Some(Self { world, vtable, setting, seed: native::word(world + W_SEED)? as u64 })
    }
}

fn early_exit(base: usize, rva: usize, original: &'static [u8], repeat: usize, team: usize) -> Branch {
    // Both native loop tails have already incremented r12. A zero count
    // identifies a stock demo, whose loops always create five players.
    let mut stub = vec![0x50, 0x48, 0xb8];
    stub.extend_from_slice(&((&BUILD_COUNTS[team] as *const AtomicU8) as usize).to_le_bytes());
    stub.extend_from_slice(&[0x0f, 0xb6, 0x00, 0x85, 0xc0, 0x75, 6, 0x49, 0x83, 0xfc, 5,
        0xeb, 3, 0x49, 0x39, 0xc4, 0x58, 0x73, 14]);
    stub.extend_from_slice(&native::indirect_jump(base + repeat));
    stub.extend_from_slice(&native::indirect_jump(base + rva + original.len()));
    Branch { rva, expected: original, opcode: 0xe9, stub }
}

fn skip_empty_team(base: usize) -> Branch {
    const RVA: usize = 0x2dfa96;
    const ORIGINAL: &[u8] = b"\x45\x31\xe4\x49\x83\xfc\x04";
    let mut stub = vec![0x50, 0x48, 0xb8];
    stub.extend_from_slice(&((&BUILD_COUNTS[1] as *const AtomicU8) as usize).to_le_bytes());
    stub.extend_from_slice(&[0x80, 0x38, 0xff, 0x58, 0x75, 17, 0x45, 0x31, 0xe4]);
    stub.extend_from_slice(&native::indirect_jump(base + 0x2dfef7));
    stub.extend_from_slice(ORIGINAL);
    stub.extend_from_slice(&native::indirect_jump(base + RVA + ORIGINAL.len()));
    Branch { rva: RVA, expected: ORIGINAL, opcode: 0xe9, stub }
}

fn keep_arena_view(base: usize) -> Branch {
    const RVA: usize = 0x979517;
    const ORIGINAL: &[u8] = b"\x49\x8b\x84\x24\x00\x41\x00\x00"; // 0.8.0: mov rax,[r12+0x4100](재생 한도 · 8B SIB · 0.8.0b = 49 8b 86 a8 4a 00 00)
    // This call site reads the playback limit before swapping to a prefetched
    // title demo. Let the renderer finish its buffered frames and keep the
    // arena controller until the player starts another test or opens the menu.
    let mut stub = vec![0x50, 0x48, 0xb8];
    stub.extend_from_slice(&((&SHOW_ARENA as *const AtomicU8) as usize).to_le_bytes());
    stub.extend_from_slice(&[0x80, 0x38, 0, 0x58, 0x74, 14]);
    stub.extend_from_slice(&native::indirect_jump(base + 0x97e506));
    stub.extend_from_slice(ORIGINAL);
    stub.extend_from_slice(&native::indirect_jump(base + RVA + ORIGINAL.len()));
    Branch { rva: RVA, expected: ORIGINAL, opcode: 0xe9, stub }
}

pub(crate) fn install() -> Result<(), &'static str> {
    let base = native::image_base();
    if base == 0 || !pin_module() || !mem::install() {
        return Err("game image or memory guard");
    }
    for (rva, bytes) in [
        // 0.8.0 입구 바이트(신 exe 실측 · G2 guards.py): BUILD_DEMO 스택 0x1c2a8->0x1c378 · DROP_DRAW_STATE sub rsp 0x48->0x58 · MODDED_ROSTER 0x1d88->0x1dc8 · DROP_SIM·EXPERIENCE 그대로
        // (이전) 0.8.0b 입구 바이트(신 exe 실측): BUILD_DEMO 스택 0x1c208→0x1c2a8 · DROP_DRAW_STATE sub rsp 0x58→0x48 · EXPERIENCE 0xb8→0x98 · MODDED_ROSTER 0x1558→0x1d88
        (BUILD_DEMO, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\x78\xc3\x01\x00"[..]),
        (DROP_DRAW_STATE, &b"\x55\x41\x57\x41\x56\x56\x57\x53\x48\x83\xec\x58"[..]),
        (DROP_SIM, &b"\x55\x41\x57\x41\x56\x41\x54\x56\x57\x53\x48\x83\xec\x50"[..]),
        (EXPERIENCE, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\x48\x81\xec\x98\x00\x00\x00"[..]),
        (MODDED_ROSTER, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\xc8\x1d\x00\x00"[..]),
    ] {
        if !native::matches(base + rva, bytes) {
            return Err("arena function signature");
        }
    }
    BASE.store(base, Ordering::Release);
    native::install_branches(base, &[
        // 0.8.0: 기대 바이트 = 0.8.0 exe 호출부 실측(G2 guards.py · 분기 2개·skip 7B 는 그대로). (이전) 0.8.0b: 기대 바이트 = 신 exe 호출부 실측(call rel32 · 대상 = 신 TITLE_UPDATE·GAME_LAUNCH·BASE_ROSTER·CHOOSE_AT_RANDOM·REMOVE_PICKED·SIM_STEP·DRAW_UPDATE)
        Branch::call(0x9f8fe0, b"\xe8\x0b\xad\xf7\xff", title_update as *const () as usize),
        Branch::call(0x2deda6, b"\xe8\x05\x84\x2d\x01", launch as *const () as usize),
        Branch::call(0x2defa7, b"\xe8\x64\x27\x6a\x01", roster as *const () as usize),
        Branch::call(0x2df65e, b"\xe8\x4d\x3a\x0e\x00", choose_blue as *const () as usize),
        Branch::call(0x2dfade, b"\xe8\xcd\x35\x0e\x00", choose_red as *const () as usize),
        Branch::call(0x2df747, b"\xe8\x74\x98\xfb\xff", remove_picked as *const () as usize),
        Branch::call(0x2dfb9d, b"\xe8\x1e\x94\xfb\xff", remove_picked as *const () as usize),
        early_exit(base, 0x2dfa42, b"\x49\x83\xfc\x04\x0f\x86\xd7\xfb\xff\xff", 0x2df623, 0),
        early_exit(base, 0x2dfea3, b"\x49\x83\xfc\x04\x0f\x86\xf6\xfb\xff\xff", 0x2dfaa3, 1),
        skip_empty_team(base),
        Branch::call(0x979297, b"\xe8\x34\x66\xc3\x00", step as *const () as usize),
        Branch::call(0x979506, b"\xe8\x25\x5c\x3b\x00", draw_update as *const () as usize),
        keep_arena_view(base),
    ])
}

#[repr(align(16))]
struct Demo([u8; DEMO_SIM + SIM_SIZE]);

type DropNative = unsafe extern "C-unwind" fn(usize);

fn build_demo(base: usize, host: usize, assets: usize) -> Box<Demo> {
    let mut demo = Box::new(Demo([0; DEMO_SIM + SIM_SIZE]));
    type Build = unsafe extern "C-unwind" fn(*mut u8, usize, usize);
    let build: Build = unsafe { std::mem::transmute(base + BUILD_DEMO) };
    unsafe { build(demo.0.as_mut_ptr(), assets, host + DEMO_MODELS) };
    demo
}

fn drop_title_pair(base: usize, view: usize, controller: usize) {
    let drop_view: DropNative = unsafe { std::mem::transmute(base + DROP_DRAW_STATE) };
    let drop_sim: DropNative = unsafe { std::mem::transmute(base + DROP_SIM) };
    unsafe { drop_view(view); drop_sim(controller); }
}

fn replace_demo(base: usize, host: usize, demo: &Demo, limit: usize) {
    let (view, controller) = (host + DRAW_STATE, host + SIM);
    drop_title_pair(base, view, controller);
    // Move the game's own allocations into its existing renderer and controller.
    unsafe {
        std::ptr::copy_nonoverlapping(demo.0.as_ptr(), view as *mut u8, DRAW_SIZE);
        std::ptr::copy_nonoverlapping(demo.0.as_ptr().add(DEMO_SIM), controller as *mut u8, SIM_SIZE);
    }
    mem::write(host + PLAYBACK_LIMIT, &limit.to_le_bytes());
}

fn prepare_title(base: usize, host: usize, assets: usize, run: Arc<arena::Run>) -> bool {
    let view = host + DRAW_STATE;
    let controller = host + SIM;
    let scene = native::word(host + TITLE_SCENE);
    let vtable = native::word(controller + 0x1b48).map(|ptr| ptr.wrapping_sub(base));
    let world = native::word(controller + 0x1b40);
    let first = LAST_ATTEMPT.swap(run.seed, Ordering::Relaxed) != run.seed;
    if first {
        log(format_args!("arena title entry scene={scene:?} vtable={vtable:x?} world_ok={} view_tag={:x?}",
            world.is_some_and(|ptr| mem::range_ok(ptr, 8)), native::word(view)));
    }
    let has_view = native::word(view).is_some_and(|tag| tag as u32 != u32::MAX);
    let ready = scene == Some(3) && has_view && mem::range_ok(assets, 8)
        && matches!(vtable, Some(MOBA_WORLD_VTABLE | TITLE_PREFETCH_WORLD_VTABLE))
        && world.is_some_and(|ptr| mem::range_ok(ptr, 8));
    if !ready {
        arena::reject("타이틀에서 시험 전투를 열 수 없습니다.");
        return true;
    }
    struct ResetBuild;
    impl Drop for ResetBuild {
        fn drop(&mut self) {
            for count in &BUILD_COUNTS { count.store(0, Ordering::Release); }
            BUILD_ASSETS.set(0);
            BUILD.with(|state| state.replace(None));
        }
    }
    BUILD.with(|state| state.replace(Some(run.clone())));
    BUILD_ASSETS.set(assets);
    for (team, count) in BUILD_COUNTS.iter().enumerate() {
        let size = run.team_size(team) as u8;
        count.store(if size == 0 { u8::MAX } else { size }, Ordering::Release);
    }
    let scope = ResetBuild;
    let demo = build_demo(base, host, assets);
    drop(scope);
    let demo_view = demo.0.as_ptr() as usize;
    if !Simulation::from_controller(base, demo_view + DEMO_SIM).is_some_and(|sim| sim.seed == run.seed)
        || !run.selection_ready()
    {
        drop_title_pair(base, demo_view, demo_view + DEMO_SIM);
        arena::reject("선택한 챔피언을 이 경기에서 불러오지 못했습니다.");
        return true;
    }
    replace_demo(base, host, &demo, run.last_tick() + 1);
    ACTIVE_SEED.store(run.seed, Ordering::Relaxed);
    log(format_args!("arena installed seed={} scene=title", run.seed));
    true
}

pub(crate) fn building() -> bool { BUILD.with(|state| state.borrow().is_some()) }

type TitleUpdate = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, f32);

fn point_camera(state: usize) {
    let Some(options) = native::word(state + TITLE_VIEW_OPTIONS) else { return };
    if native::word(options + 0x10) != Some(0) { return; }
    let camera = arena_placement::requested_camera();
    let (cx, cy) = camera.center;
    let mut request = [0; 20];
    // Title renderer's manual camera position, in map units.
    request[0] = 1;
    request[4..8].copy_from_slice(&camera.zoom.to_le_bytes());
    request[8..12].copy_from_slice(&1u32.to_le_bytes());
    request[12..16].copy_from_slice(&cx.to_le_bytes());
    request[16..].copy_from_slice(&cy.to_le_bytes());
    mem::write(options + CAMERA_REQUEST, &request);
}

unsafe extern "C-unwind" fn title_update(
    state: usize, assets: usize, window: usize, events: usize, options: usize, input: usize, dt: f32,
) {
    let base = BASE.load(Ordering::Acquire);
    let result = catch_unwind(AssertUnwindSafe(|| {
        if let Some(run) = arena::current().filter(|run| !run.preview) {
            if let Some((_, true)) = arena_playback::take_request() {
                arena::enqueue(run.scenario.clone(), false, run.seed);
            }
        }
        if arena::take_restore() {
            let seed = ACTIVE_SEED.swap(0, Ordering::Relaxed);
            if native::word(state + TITLE_SCENE) == Some(3) && mem::range_ok(assets, 8)
                && Simulation::from_controller(base, state + SIM).is_some_and(|sim| sim.seed == seed)
                && seed != 0
            {
                let demo = build_demo(base, state, assets);
                replace_demo(base, state, &demo, 0);
                log(format_args!("arena restored title demo"));
            }
        }
        if let Some(run) = arena::pending() {
            if prepare_title(base, state, assets, run) {
                arena::consume_pending();
            }
        }
    }));
    if result.is_err() {
        arena::consume_pending();
        arena::reject("시험 장면을 준비하지 못했습니다.");
        log(format_args!("arena title setup panic"));
    }
    let sim = Simulation::from_controller(base, state + SIM);
    let run = arena::current().filter(|run| sim.is_some_and(|sim| sim.seed == run.seed));
    if let (Some(run), Some(sim)) = (&run, sim) {
        point_camera(state);
        if !run.preview {
            mem::write(state + PLAYBACK_LIMIT, &arena_playback::limit().to_le_bytes());
        } else if run.take_preview_change() {
            if let Some(tick) = native::word(sim.world + W_TICK) {
                let limit = (tick + 1).max(run.last_tick() + 1);
                mem::write(state + PLAYBACK_LIMIT, &limit.to_le_bytes());
            }
        }
    }
    let playback = run.as_ref().is_some_and(|run| !run.preview);
    PLAYBACK_ACTIVE.store(u8::from(playback), Ordering::Release);
    SHOW_ARENA.store(u8::from(run.is_some()), Ordering::Release);
    struct ResetView;
    impl Drop for ResetView {
        fn drop(&mut self) {
            SHOW_ARENA.store(0, Ordering::Release);
            PLAYBACK_ACTIVE.store(0, Ordering::Release);
        }
    }
    let _scope = ResetView;
    let original: TitleUpdate = std::mem::transmute(base + TITLE_UPDATE);
    original(state, assets, window, events, options, input, dt);
    if let Some(run) = run {
        if playback {
            if let Some(tick) = native::word(state + DRAW_STATE + VIEW_TICK) {
                arena_playback::report(tick, run.scenario.units.len());
            }
        }
        let mut bytes = [0; 12];
        if mem::read(state + DRAW_STATE + VIEW_CAMERA, &mut bytes) {
            let read = |at| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
            let camera = arena_placement::Camera { zoom: read(0), center: (read(4), read(8)) };
            if (0.5..=3.0).contains(&camera.zoom) && camera.center.0.is_finite() && camera.center.1.is_finite() {
                arena_placement::observe_camera(camera);
            }
        }
    }
}

type DrawUpdate = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, usize, usize, f32);

unsafe extern "C-unwind" fn draw_update(
    view: usize, graphics: usize, scenes: usize, options: usize, assets: usize,
    context: usize, audio: usize, extra: usize, dt: f32,
) {
    let original: DrawUpdate = std::mem::transmute(BASE.load(Ordering::Acquire) + DRAW_UPDATE);
    let dt = if PLAYBACK_ACTIVE.load(Ordering::Acquire) != 0 {
        arena_playback::render_dt(native::word(view + VIEW_TICK).unwrap_or(0), dt)
    } else { dt };
    original(view, graphics, scenes, options, assets, context, audio, extra, dt);
}

type Launch = unsafe extern "C-unwind" fn(usize, u8, u64, u8, usize, usize, usize, usize) -> usize;

unsafe extern "C-unwind" fn launch(
    destination: usize, mode: u8, seed: u64, flag: u8,
    settings: usize, map: usize, items: usize, champions: usize,
) -> usize {
    let original: Launch = std::mem::transmute(BASE.load(Ordering::Acquire) + GAME_LAUNCH);
    let seed = BUILD.with(|state| {
        let state = state.borrow();
        let Some(run) = state.as_ref() else { return seed };
        if run.preview || !run.scenario.minions { disable_minions(settings + 0x10); }
        run.seed
    });
    original(destination, mode, seed, flag, settings, map, items, champions)
}

fn disable_minions(setting: usize) {
    let mut bytes = [0; GAME_SETTING_SIZE];
    if !mem::read(setting, &mut bytes) { return; }
    let pattern = [660u64, 2, 1, 30, 1800, 1800, 400, 800, 24_000, 30_000]
        .into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>();
    let matches: Vec<_> = bytes.windows(pattern.len()).enumerate()
        .filter_map(|(i, data)| (i >= 8 && i % 8 == 0 && data == pattern).then_some(i - 8)).collect();
    if let [offset] = matches.as_slice() {
        mem::write(setting + offset, &900_000_000u64.to_le_bytes());
        log(format_args!("arena minion waves disabled gs+{offset:x}"));
    } else {
        log(format_args!("arena minion setting unavailable"));
    }
}

type Pick = unsafe extern "C-unwind" fn(usize, usize, usize) -> usize;

pub(crate) fn known_champions() -> &'static [String] {
    ARENA_CHAMPIONS.get().or_else(|| BASE_CHAMPIONS.get()).map_or(&[], Vec::as_slice)
}

pub(crate) fn base_champions() -> &'static [String] {
    BASE_CHAMPIONS.get().map_or(&[], Vec::as_slice)
}

unsafe extern "C-unwind" fn roster(out: usize, sheet: usize) {
    let base = BASE.load(Ordering::Acquire);
    let assets = BUILD_ASSETS.get();
    if assets == 0 {
        let original: unsafe extern "C-unwind" fn(usize, usize) = std::mem::transmute(base + BASE_ROSTER);
        original(out, sheet);
    } else {
        // The regular game-creation menu uses the same constructor and
        // iteration layout to combine native and enabled data champions.
        let with_mods: unsafe extern "C-unwind" fn(usize, usize, usize) = std::mem::transmute(base + MODDED_ROSTER);
        with_mods(out, sheet, assets);
    }
}

fn entry_key(entry: usize) -> Option<String> {
    let len = native::word(entry + 0x10)?;
    if !(1..=100).contains(&len) { return None; }
    let mut bytes = vec![0; len];
    mem::read(native::word(entry + 8)?, &mut bytes).then_some(())?;
    String::from_utf8(bytes).ok()
}

unsafe fn choose(team: usize, entries: usize, count: usize, rng: usize) -> usize {
    let original: Pick = std::mem::transmute(BASE.load(Ordering::Acquire) + CHOOSE_AT_RANDOM);
    let in_arena = building();
    let roster = if in_arena { &ARENA_CHAMPIONS } else { &BASE_CHAMPIONS };
    if (1..=512).contains(&count) {
        roster.get_or_init(|| {
            let keys: Vec<_> = (0..count).filter_map(|idx| entry_key(entries + 0x28 * idx)).collect();
            log(format_args!("arena native roster count={} with_mods={in_arena}", keys.len()));
            keys
        });
    }
    let requested = BUILD.with(|state| state.borrow().clone());
    if let Some((run, name)) = requested.as_ref().filter(|_| count <= 512)
        .and_then(|run| Some((run, run.next_champion(team)?)))
    {
        let key = name.as_bytes();
        for index in 0..count {
            let entry = entries + 0x28 * index;
            if native::word(entry + 0x10) == Some(key.len())
                && native::word(entry + 8).is_some_and(|addr| native::matches(addr, key))
            {
                run.confirm_selection(team);
                return entry;
            }
        }
        log(format_args!("arena missing choice team={team} count={count} key={name:?}"));
    }
    original(entries, count, rng)
}

unsafe extern "C-unwind" fn choose_blue(entries: usize, count: usize, rng: usize) -> usize {
    choose(0, entries, count, rng)
}

unsafe extern "C-unwind" fn choose_red(entries: usize, count: usize, rng: usize) -> usize {
    choose(1, entries, count, rng)
}

unsafe extern "C-unwind" fn remove_picked(entries: usize, key: usize) {
    if !building() {
        let original: unsafe extern "C-unwind" fn(usize, usize) = std::mem::transmute(BASE.load(Ordering::Acquire) + REMOVE_PICKED);
        original(entries, key);
    }
}

type Step = unsafe extern "C-unwind" fn(usize, usize, usize, u8, u8) -> usize;

unsafe extern "C-unwind" fn step(out: usize, controller: usize, info: usize, record: u8, view: u8) -> usize {
    let base = BASE.load(Ordering::Acquire);
    let original: Step = std::mem::transmute(base + SIM_STEP);
    let sim = Simulation::from_controller(base, controller);
    let run = arena::current().filter(|run| sim.is_some_and(|sim| sim.seed == run.seed));
    let sim = run.as_ref().and(sim);
    struct ResetStep;
    impl Drop for ResetStep {
        fn drop(&mut self) { EXPERIENCE_SIM.set(None); }
    }
    EXPERIENCE_SIM.set(sim);
    let _scope = ResetStep;
    let result = original(out, controller, info, record, view);
    if let (Some(run), Some(sim)) = (run.filter(|run| !run.preview), sim) {
        if let Some(tick) = native::word(sim.world + W_TICK) {
            read_casts(&run, tick, out);
        }
        run.show_result();
    }
    result
}

fn read_casts(run: &arena::Run, tick: usize, frame: usize) {
    let Some(caster) = run.caster_entity() else { return };
    if native::word(frame).is_none_or(|tag| tag == usize::MAX) { return; }
    let Some(events) = native::word(frame + 8) else { return };
    let Some(len) = native::word(frame + 16).filter(|len| (1..=4096).contains(len)) else { return };
    for index in 0..len {
        let event = events + index * 0x90;
        if !native::word(event).is_some_and(|tag| tag as u8 == 0) { continue; }
        let Some(payload) = native::word(event + 8) else { continue };
        if native::word(payload + 16) == Some(caster) {
            if let Some(code) = native::word(payload).filter(|code| (16..=19).contains(code)) {
                run.confirm_cast(tick, code - 16);
            }
        }
    }
}

pub(crate) fn reset_cooldown(seed: u64, player: usize, slot: usize) -> bool {
    let Some(sim) = EXPERIENCE_SIM.get().filter(|sim| sim.seed == seed && slot < 4) else { return false };
    let Some(getter) = native::word(sim.vtable + 0x180) else { return false };
    type GetPlayer = unsafe extern "C-unwind" fn(usize, usize) -> usize;
    let get_player: GetPlayer = unsafe { std::mem::transmute(getter) };
    let player = unsafe { get_player(sim.world, player) };
    player != 0 && mem::write(player + PLAYER_COOLDOWN + slot * 8, &0usize.to_le_bytes())
}

pub(crate) fn action_ranges(seed: u64, entity: usize) -> [Option<(usize, usize)>; 4] {
    let Some(sim) = EXPERIENCE_SIM.get().filter(|sim| sim.seed == seed) else { return [None; 4] };
    let Some(getter) = native::word(sim.vtable + 0x208) else { return [None; 4] };
    type Get = unsafe extern "C-unwind" fn(usize, usize) -> usize;
    let get: Get = unsafe { std::mem::transmute(getter) };
    let entity = unsafe { get(sim.world, entity) };
    const BLOCK: usize = ENT_RADIUS + 8 - ENT_RANGE_BUFF; // 0.8.0b: 0x4a8..0x710
    let mut bytes = [0; BLOCK];
    if entity == 0 || !mem::read(entity + ENT_RANGE_BUFF, &mut bytes) { return [None; 4] }
    let get = |offset| usize::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    let level = get(ENT_LEVEL - ENT_RANGE_BUFF).clamp(1, 60);
    let buff = get(0) as i64;
    let radius = get(ENT_RADIUS - ENT_RANGE_BUFF).saturating_mul((100 + get(ENT_RADIUS_MULT - ENT_RANGE_BUFF) as i32 as i64).max(0) as usize) / 100;
    std::array::from_fn(|slot| {
        let field = ENT_SLOTS - ENT_RANGE_BUFF + slot * 0x38;
        let casting = get(field + 0x30) as u32;
        let target = get(field + 0x28) as u32;
        if casting > 3 || target == 4 { return None; }
        let range = (get(field + 0x10).saturating_add(get(field + 0x18).saturating_mul(level - 1)) as i64 + buff).max(0) as usize;
        let reach = range.saturating_add(if casting == 0 { radius } else { 0 }).saturating_add(10_000);
        Some((range, reach))
    })
}

pub(crate) fn grant_level(seed: u64, player: usize, level: usize) -> bool {
    let Some(sim) = EXPERIENCE_SIM.get().filter(|sim| sim.seed == seed) else {
        log(format_args!("arena experience context unavailable seed={seed}"));
        return false;
    };
    let tick = native::word(sim.world + W_TICK);
    if !(2..=18).contains(&level) || tick != Some(1) {
        log(format_args!("arena experience rejected tick={tick:?} level={level}"));
        return false;
    }
    let Some(table) = native::word(sim.setting + 0xd08) else { return false };
    let len = native::word(sim.setting + 0xd10);
    if !len.is_some_and(|len| len > 0 && len <= 128) {
        log(format_args!("arena experience table length={len:?} level={level}"));
        return false;
    }
    let thresholds = (level - 1).min(len.unwrap_or(0));
    let Some(total) = (0..thresholds).try_fold(0usize, |sum, index| {
        let next = native::word(table + index * 8)?;
        (next > 0 && next <= 100_000).then_some(sum + next)
    }) else {
        log(format_args!("arena experience table has invalid thresholds level={level}"));
        return false;
    };
    // 0.8.0b: 경험치 함수 인자가 바뀜 — 구 (world, vt, &Context{+8 GameSetting, +0x38 mode}, player, exp, 4u8, &events)
    //   → 신 (world, vt, &GameSetting, mode u8, player, exp, 4u8, events_ptr). 근거 = 신 0x1b68d60 머리(r8 직접 [r8+0xd08] · r9d=mode)
    //   + 신 MOBATICK 0x1ba2ab0 호출부(@1ba6f37~1ba6f5e: [rsp+0x20]=선수 · +0x28=경험치 · +0x30=byte 4 · +0x38=이벤트).
    type Grant = unsafe extern "C-unwind" fn(usize, usize, usize, u8, usize, usize, u8, *const usize);
    let grant: Grant = unsafe { std::mem::transmute(BASE.load(Ordering::Acquire) + EXPERIENCE) };
    let no_events = std::ptr::null();
    // The game processes one level per award, including accumulated experience.
    for step in 0..thresholds {
        unsafe { grant(sim.world, sim.vtable, sim.setting, 0, player,
            if step == 0 { total } else { 0 }, 4, no_events); }
    }
    log(format_args!("arena experience awarded player={player} target_level={level} exp={total}"));
    true
}
