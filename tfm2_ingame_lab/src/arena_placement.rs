use crate::arena::{Position, CAMERA_CENTER, WORLD_SIZE};
use mod_api_stable::StableClient;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

pub(crate) const ROOT: &str = "body.tfm2_placement";
const VIEW_CENTER: (f32, f32) = (495.0, 540.0);
pub(crate) const PIXELS_PER_UNIT: f32 = 2.0;
const MARKER_OFFSET: f32 = 20.0;
pub(crate) const LEFT: f32 = 60.0;
pub(crate) const TOP: f32 = 60.0;
pub(crate) const WIDTH: f32 = 870.0;
pub(crate) const HEIGHT: f32 = 960.0;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Camera { pub center: (f32, f32), pub zoom: f32 }

const DEFAULT_CAMERA: Camera = Camera { center: CAMERA_CENTER, zoom: 1.0 };
static CAMERA: Mutex<Camera> = Mutex::new(DEFAULT_CAMERA);
static CURRENT_CAMERA: Mutex<Camera> = Mutex::new(DEFAULT_CAMERA);
static WHEEL: AtomicI32 = AtomicI32::new(0);
static WINDOW: AtomicUsize = AtomicUsize::new(0);
static MAP_ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) fn reset_camera() {
    frame(DEFAULT_CAMERA);
}

pub(crate) fn frame(camera: Camera) {
    *CAMERA.lock().unwrap_or_else(|err| err.into_inner()) = camera;
    WHEEL.store(0, Ordering::Relaxed);
}

pub(crate) fn map_active(active: bool) { MAP_ACTIVE.store(active, Ordering::Relaxed); }
pub(crate) fn requested_camera() -> Camera { *CAMERA.lock().unwrap_or_else(|err| err.into_inner()) }
pub(crate) fn camera() -> Camera { *CURRENT_CAMERA.lock().unwrap_or_else(|err| err.into_inner()) }
pub(crate) fn observe_camera(camera: Camera) {
    *CURRENT_CAMERA.lock().unwrap_or_else(|err| err.into_inner()) = camera;
}

pub(crate) fn focus((x, y): Position) {
    CAMERA.lock().unwrap_or_else(|err| err.into_inner()).center = (x as f32 / 1000.0, y as f32 / 1000.0);
}

fn contains((x, y): (f32, f32)) -> bool {
    (LEFT..LEFT + WIDTH).contains(&x) && (TOP..TOP + HEIGHT).contains(&y)
}

#[repr(C)]
#[derive(Default)]
struct Point { x: i32, y: i32 }

#[repr(C)]
#[derive(Default)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> usize;
    fn GetWindowThreadProcessId(hwnd: usize, process: *mut u32) -> u32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn ScreenToClient(hwnd: usize, point: *mut Point) -> i32;
    fn GetClientRect(hwnd: usize, rect: *mut Rect) -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
}

type Subclass = unsafe extern "system" fn(usize, u32, usize, isize, usize, usize) -> isize;

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: usize, procedure: Subclass, id: usize, data: usize) -> i32;
    fn RemoveWindowSubclass(hwnd: usize, procedure: Subclass, id: usize) -> i32;
    fn DefSubclassProc(hwnd: usize, message: u32, wparam: usize, lparam: isize) -> isize;
}

unsafe extern "system" fn map_wheel(hwnd: usize, message: u32, wparam: usize, lparam: isize, id: usize, _: usize) -> isize {
    if message == 0x82 {
        RemoveWindowSubclass(hwnd, map_wheel, id);
        WINDOW.compare_exchange(hwnd, 0, Ordering::Relaxed, Ordering::Relaxed).ok();
    }
    if message == 0x20a && MAP_ACTIVE.load(Ordering::Relaxed) {
        let point = Point { x: lparam as i16 as i32, y: (lparam >> 16) as i16 as i32 };
        if client_point(hwnd, point).is_some_and(contains) {
            WHEEL.fetch_add((wparam >> 16) as i16 as i32, Ordering::Relaxed);
            return 0;
        }
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

fn client_point(window: usize, mut point: Point) -> Option<(f32, f32)> {
    let mut rect = Rect::default();
    if unsafe { ScreenToClient(window, &mut point) == 0 || GetClientRect(window, &mut rect) == 0 } { return None; }
    let width = (rect.right - rect.left) as f32;
    let height = (rect.bottom - rect.top) as f32;
    let scale = (width / 1920.0).min(height / 1080.0);
    if scale <= 0.0 { return None; }
    Some(((point.x as f32 - (width - 1920.0 * scale) / 2.0) / scale,
          (point.y as f32 - (height - 1080.0 * scale) / 2.0) / scale))
}

pub(crate) fn pointer() -> Option<((f32, f32), bool)> {
    let mut process = 0;
    let mut point = Point::default();
    unsafe {
        let window = GetForegroundWindow();
        if window == 0 || GetWindowThreadProcessId(window, &mut process) == 0
            || process != std::process::id() || GetCursorPos(&mut point) == 0
        {
            return None;
        }
        if MAP_ACTIVE.load(Ordering::Relaxed) && WINDOW.load(Ordering::Relaxed) != window
            && SetWindowSubclass(window, map_wheel, 1, 0) != 0
        {
            WINDOW.store(window, Ordering::Relaxed);
        }
        Some((client_point(window, point)?, GetAsyncKeyState(1) < 0))
    }
}

pub(crate) fn shift_held() -> bool { unsafe { GetAsyncKeyState(0x10) < 0 } }

pub(crate) fn project(camera: Camera, (x, y): Position) -> (f32, f32) {
    let scale = PIXELS_PER_UNIT * camera.zoom;
    (VIEW_CENTER.0 + (x as f32 / 1000.0 - camera.center.0) * scale,
     VIEW_CENTER.1 + (y as f32 / 1000.0 - camera.center.1) * scale)
}

fn change_zoom(point: (f32, f32), wheel: i32) {
    let mut camera = CAMERA.lock().unwrap_or_else(|err| err.into_inner());
    let from = camera.zoom;
    let to = (from * 1.15f32.powf(wheel as f32 / 120.0)).clamp(0.5, 3.0);
    let shift = (1.0 / from - 1.0 / to) / PIXELS_PER_UNIT;
    camera.center.0 = (camera.center.0 + (point.0 - VIEW_CENTER.0) * shift).clamp(0.0, 960.0);
    camera.center.1 = (camera.center.1 + (point.1 - VIEW_CENTER.1) * shift).clamp(0.0, 960.0);
    camera.zoom = to;
}

pub(crate) fn clamp((x, y): (f32, f32)) -> Position {
    (x.round().clamp(0.0, WORLD_SIZE as f32) as u64, y.round().clamp(0.0, WORLD_SIZE as f32) as u64)
}

pub(crate) fn tower_warning((x, y): Position, team: usize) -> &'static str {
    const BLUE_TOWERS: [Position; 8] = [(48_000, 272_000), (48_000, 528_000), (368_000, 592_000),
        (240_000, 720_000), (688_000, 912_000), (432_000, 912_000), (110_992, 784_000), (176_000, 848_000)];
    let danger = BLUE_TOWERS.iter().any(|&(tx, ty)| {
        let (tx, ty) = if team == 0 { (ty, tx) } else { (tx, ty) };
        (x as f64 - tx as f64).hypot(y as f64 - ty as f64) <= 75_000.0
    });
    if danger { "  · 적 타워 사거리 안" } else { "" }
}

#[derive(Default)]
pub(crate) struct Drag {
    held: bool,
    grabbed: Option<(usize, (f32, f32), Position, f32)>,
    pan: Option<((f32, f32), Camera)>,
}

impl Drag {
    pub fn update(&mut self, positions: &mut [Position], editing: bool) -> bool {
        let Some(((x, y), down)) = pointer() else {
            self.held = false;
            return self.finish(positions);
        };
        let wheel = WHEEL.swap(0, Ordering::Relaxed);
        if wheel != 0 && self.grabbed.is_none() { change_zoom((x, y), wheel); }
        let pressed = down && !self.held;
        self.held = down;
        if !down { return self.finish(positions); }
        if pressed && contains((x, y)) && y > 154.0 && (editing || y < 856.0) {
            let camera = camera();
            if editing {
                self.grabbed = positions.iter().enumerate().filter_map(|(role, &world)| {
                    let (px, py) = project(camera, world);
                    let upper = py - 19.0 * camera.zoom;
                    let dy = if y < py { (y - upper).abs() } else { (y - (py + MARKER_OFFSET)).abs() };
                    let distance = (x - px).powi(2) + dy.powi(2);
                    (distance <= (34.0 * camera.zoom.sqrt()).powi(2)).then_some((role, distance, world))
                }).min_by(|(_, a, _), (_, b, _)| a.total_cmp(b))
                    .map(|(role, _, origin)| (role, (x, y), origin, camera.zoom));
            }
            if self.grabbed.is_none() {
                self.pan = Some(((x, y), camera));
                crate::arena_playback::stop_follow();
            }
        }
        if let Some((role, (start_x, start_y), origin, zoom)) = self.grabbed {
            let scale = 1000.0 / (PIXELS_PER_UNIT * zoom);
            if let Some(pos) = positions.get_mut(role) {
                *pos = clamp((origin.0 as f32 + (x - start_x) * scale, origin.1 as f32 + (y - start_y) * scale));
            }
        } else if let Some(((start_x, start_y), camera)) = self.pan {
            let scale = 1000.0 / (PIXELS_PER_UNIT * camera.zoom);
            focus(clamp((camera.center.0 * 1000.0 - (x - start_x) * scale,
                         camera.center.1 * 1000.0 - (y - start_y) * scale)));
        }
        false
    }

    fn finish(&mut self, positions: &[Position]) -> bool {
        self.pan = None;
        self.grabbed.take().is_some_and(|(role, _, start, _)| positions.get(role).is_some_and(|pos| *pos != start))
    }
}

pub(crate) fn draw(ctx: &mut StableClient<'_>, positions: &[Position], camera: Camera) {
    for index in 0..10 {
        let path = format!("{ROOT}.marker{index}");
        let Some(&world) = positions.get(index) else { ctx.ui_set_visible(&path, false); continue; };
        let (x, y) = project(camera, world);
        let visible = contains((x, y + MARKER_OFFSET));
        ctx.ui_set_visible(&path, visible);
        if visible {
            ctx.ui_set_properties(&path, &format!("x: {}px; y: {}px;", x - LEFT - 8.0, y - TOP + MARKER_OFFSET - 8.0));
        }
    }
}

pub(crate) fn setup_markers(ctx: &mut StableClient<'_>) {
    for index in 2..10 {
        ctx.ui_spawn_source(ROOT, &format!(r#"marker{index}:color {{
            width: 16px; height: 16px; color: #ff9e9aff; rounding: Uniform {{ rounding: 8; }}
        }}"#));
    }
}
