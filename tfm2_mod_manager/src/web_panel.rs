//! 게임 창의 WS_CHILD 로 붙는 WebView2 패널.
//! 원본 = community_reaction_mod\src\web_panel.rs. 바뀐 점: 메시지 처리기를 바깥에서 받고(응답은 보낸 쪽 웹뷰로),
//! 게임 스레드 → 웹 송신 큐(outbox)를 둔다. 열릴 때 웹뷰에 포커스를 준다(키 입력·한글 입력용).
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex};

use serde_json::Value;
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    WebMessageReceivedEventHandler, ZoomFactorChangedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetClientRect, GetForegroundWindow, GetGUIThreadInfo, IsChild,
    IsIconic, IsWindow, MsgWaitForMultipleObjectsEx, PeekMessageW, SetWindowPos, TranslateMessage, GUITHREADINFO, MSG,
    MWMO_INPUTAVAILABLE, PM_REMOVE, QS_ALLINPUT, SWP_NOACTIVATE, SWP_NOREDRAW, SWP_NOZORDER, WINDOW_EX_STYLE, WM_QUIT,
    WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_VISIBLE,
};

/// 논리 좌표(1920×1080 캔버스) 기준 패널 위치.
#[derive(Clone, Copy, PartialEq)]
pub struct Placement {
    pub pane: (f32, f32, f32, f32),
    pub canvas: (f32, f32, f32, f32),
}

#[derive(Clone, Copy)]
struct Request {
    placement: Placement,
    open: bool,
}

pub type Handler = fn(&Value) -> Option<Value>;

/// 패널 폭이 이 CSS px 이 되게 배율을 맞춘다 → 게임 해상도와 상관없이 같은 비율로 보인다.
/// 값 = 유저가 2560×1440 에서 Ctrl+휠로 맞춘 175% 를 기준으로(12-10: 패널 2042px ÷ 1.75).
const BASE_CSS_W: f64 = 1168.0;
const VIEW_FILE: &str = "view_zoom.txt";

/// 유저가 Ctrl+휠로 더 키우거나 줄인 비율(기본 1.0). `<게임>\ModData\tfm2_mod_manager\view_zoom.txt` 에 남긴다.
fn load_user_zoom() -> f64 {
    crate::data::user_dir()
        .and_then(|d| std::fs::read_to_string(d.join(VIEW_FILE)).ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|z| z.is_finite())
        .map(|z| z.clamp(0.5, 2.5))
        .unwrap_or(1.0)
}

fn save_user_zoom(z: f64) {
    if let Some(d) = crate::data::user_dir() {
        let _ = std::fs::write(d.join(VIEW_FILE), format!("{z:.3}"));
    }
}

pub struct Panel {
    desired: Arc<Mutex<Option<Request>>>,
    outbox: Arc<Mutex<Vec<String>>>,
    worker: std::thread::JoinHandle<()>,
}

impl Panel {
    pub fn start(window: usize, page: PathBuf, placement: Placement, handler: Handler) -> std::io::Result<Self> {
        let desired = Arc::new(Mutex::new(Some(Request { placement, open: false })));
        let outbox = Arc::new(Mutex::new(Vec::new()));
        let (d, o) = (desired.clone(), outbox.clone());
        let worker = std::thread::Builder::new().name("tfm2-modmgr-web".into()).spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(window, page, d, o, handler)));
            match r {
                Ok(Ok(())) => crate::log("[web] 스레드 정상 종료"),
                Ok(Err(e)) => crate::log(&format!("[web] 오류로 종료: {e}")),
                Err(_) => crate::log("[web] 스레드 패닉"),
            }
        })?;
        Ok(Self { desired, outbox, worker })
    }

    pub fn is_finished(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn place(&self, placement: Option<Placement>, open: bool) {
        *self.desired.lock().unwrap_or_else(|e| e.into_inner()) = placement.map(|placement| Request { placement, open });
    }

    pub fn send(&self, message: Value) {
        self.outbox.lock().unwrap_or_else(|e| e.into_inner()).push(message.to_string());
    }
}

struct ComApartment;
impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

struct WebController(ICoreWebView2Controller);
impl Drop for WebController {
    fn drop(&mut self) {
        let _ = unsafe { self.0.Close() };
    }
}

struct PanelWindow(HWND);
impl Drop for PanelWindow {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

fn run(
    window: usize,
    page: PathBuf,
    desired: Arc<Mutex<Option<Request>>>,
    outbox: Arc<Mutex<Vec<String>>>,
    handler: Handler,
) -> Result<(), Box<dyn std::error::Error>> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let _apartment = ComApartment;
    let hwnd = HWND(window as *mut _);
    if !page.is_file() {
        return Err(format!("페이지 없음: {}", page.display()).into());
    }
    let url = Url::from_file_path(&page).map_err(|_| "페이지 경로가 잘못됨")?;
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA 없음")?;
    let profile = HSTRING::from(PathBuf::from(local).join("TFM2ModManager/WebView2").as_os_str());
    let t0 = std::time::Instant::now();
    let (env_tx, env_rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &profile, None, &handler).map_err(Into::into)
        }),
        Box::new(move |status, env| {
            let _ = env_tx.send(status.map(|_| env));
            Ok(())
        }),
    )?;
    let env = env_rx.recv()??.ok_or("WebView2 환경 없음")?;
    // 페이지가 준비될 때까지 게임 클라이언트 영역 밖에 둔다(게임 화면을 지우지 않게).
    let host = PanelWindow(unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!(""),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_VISIBLE,
            -1,
            -1,
            1,
            1,
            Some(hwnd),
            None,
            None,
            None,
        )?
    });
    let host_hwnd = host.0;
    let (ctl_tx, ctl_rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe { env.CreateCoreWebView2Controller(host_hwnd, &handler).map_err(Into::into) }),
        Box::new(move |status, controller| {
            let _ = ctl_tx.send(status.map(|_| controller));
            Ok(())
        }),
    )?;
    let controller = WebController(ctl_rx.recv()??.ok_or("WebView2 컨트롤러 없음")?);
    let controller_ref = &controller.0;
    let web = unsafe { controller_ref.CoreWebView2()? };
    configure(&web, &url, handler)?;
    let page_ready = Rc::new(Cell::new(None));
    let navigation = page_ready.clone();
    unsafe {
        if let Ok(controller2) = controller_ref.cast::<ICoreWebView2Controller2>() {
            controller2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 22, G: 23, B: 33 })?;
        }
        web.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut success = false.into();
                    args.IsSuccess(&mut success)?;
                    navigation.set(Some(success.as_bool()));
                }
                Ok(())
            })),
            &mut 0,
        )?;
        controller_ref.SetIsVisible(true)?;
        web.Navigate(&HSTRING::from(url.as_str()))?;
    }
    // 배율: 폭에 맞춘 기본 배율 × 유저 비율. 우리가 넣은 값과 다르게 바뀌면(Ctrl+휠) 유저 비율로 저장.
    let user_zoom = Rc::new(Cell::new(load_user_zoom()));
    let set_zoom = Rc::new(Cell::new(0.0f64));
    let fit_zoom = Rc::new(Cell::new(1.0f64));
    {
        let (user_zoom, set_zoom, fit_zoom) = (user_zoom.clone(), set_zoom.clone(), fit_zoom.clone());
        unsafe {
            controller_ref.add_ZoomFactorChanged(
                &ZoomFactorChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(c) = sender {
                        let mut z = 0.0;
                        c.ZoomFactor(&mut z)?;
                        if (z - set_zoom.get()).abs() > 1e-3 && fit_zoom.get() > 0.0 {
                            let ratio = (z / fit_zoom.get()).clamp(0.5, 2.5);
                            user_zoom.set(ratio);
                            set_zoom.set(z);
                            save_user_zoom(ratio);
                            crate::log(&format!("[web] 유저 배율 {:.0}% 저장", ratio * 100.0));
                        }
                    }
                    Ok(())
                })),
                &mut 0,
            )?;
        }
    }

    let mut logged_ready = false;
    let mut viewport = (1, 1);
    let mut host_bounds = (-1, -1, 1, 1);
    let mut previous_position = None;
    let mut was_shown = false;
    let mut msg = MSG::default();
    while unsafe { IsWindow(Some(hwnd)).as_bool() } {
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        match page_ready.get() {
            Some(false) => return Err("페이지 열기 실패".into()),
            Some(true) if !logged_ready => {
                crate::log(&format!("[web] 페이지 준비됨 ({}ms)", t0.elapsed().as_millis()));
                logged_ready = true;
            }
            _ => {}
        }
        if page_ready.get() == Some(true) {
            let pending: Vec<String> = std::mem::take(&mut *outbox.lock().unwrap_or_else(|e| e.into_inner()));
            for m in pending {
                let _ = unsafe { web.PostWebMessageAsJson(&HSTRING::from(m)) };
            }
        }
        let request = *desired.lock().unwrap_or_else(|e| e.into_inner());
        let bounds = request.and_then(|request| pixel_bounds(hwnd, request.placement));
        let (width, height) = bounds.map(|r| (r.right - r.left, r.bottom - r.top)).unwrap_or(viewport);
        if (width, height) != viewport {
            unsafe { controller_ref.SetBounds(RECT { left: 0, top: 0, right: width, bottom: height })? };
            viewport = (width, height);
            if width > 1 {
                fit_zoom.set(width as f64 / BASE_CSS_W);
                let z = (fit_zoom.get() * user_zoom.get()).clamp(0.25, 5.0);
                set_zoom.set(z);
                unsafe { controller_ref.SetZoomFactor(z)? };
                crate::log(&format!("[web] 크기 {width}×{height} → 배율 {:.0}%", z * 100.0));
            }
        }
        let shown = bounds.filter(|_| request.is_some_and(|r| r.open) && page_ready.get() == Some(true));
        let (x, y) = shown.map_or((-width, -height), |r| (r.left, r.top));
        if (x, y, width, height) != host_bounds {
            if shown.is_none() && previous_position.is_some() {
                restore_game_focus(hwnd, host_hwnd);
            }
            unsafe { SetWindowPos(host_hwnd, None, x, y, width, height, SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOZORDER)? };
            host_bounds = (x, y, width, height);
        }
        if shown.is_some() && !was_shown {
            let _ = unsafe { controller_ref.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC) };
        }
        was_shown = shown.is_some();
        if shown.is_some() {
            let mut position = POINT::default();
            if unsafe { ClientToScreen(host_hwnd, &mut position).as_bool() } && previous_position != Some(position) {
                unsafe { controller_ref.NotifyParentWindowPositionChanged()? };
                previous_position = Some(position);
            }
        } else {
            previous_position = None;
        }
        unsafe {
            MsgWaitForMultipleObjectsEx(None, 25, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
    Ok(())
}

fn restore_game_focus(game: HWND, host: HWND) {
    unsafe {
        if GetForegroundWindow() != game {
            return;
        }
        let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut info).is_ok() && (info.hwndFocus == host || IsChild(host, info.hwndFocus).as_bool()) {
            let _ = SetFocus(Some(game));
        }
    }
}

fn pixel_bounds(window: HWND, placement: Placement) -> Option<RECT> {
    let mut client = RECT::default();
    if unsafe { IsIconic(window).as_bool() || GetClientRect(window, &mut client).is_err() }
        || client.right <= 0
        || client.bottom <= 0
    {
        return None;
    }
    let (cx, cy, cw, ch) = placement.canvas;
    let (x, y, w, h) = placement.pane;
    let px = |logical: f32| (((logical - cx) / cw) * client.right as f32).round() as i32;
    let py = |logical: f32| (((logical - cy) / ch) * client.bottom as f32).round() as i32;
    let rect = RECT {
        left: px(x).clamp(0, client.right),
        top: py(y).clamp(0, client.bottom),
        right: px(x + w).clamp(0, client.right),
        bottom: py(y + h).clamp(0, client.bottom),
    };
    (rect.right > rect.left && rect.bottom > rect.top).then_some(rect)
}

fn configure(web: &ICoreWebView2, url: &Url, handler: Handler) -> windows::core::Result<()> {
    unsafe {
        let settings = web.Settings()?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        let origin = url.clone();
        web.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut uri = PWSTR::null();
                    args.Uri(&mut uri)?;
                    if Url::parse(&CoTaskMemPWSTR::from(uri).to_string()).ok().as_ref() != Some(&origin) {
                        args.SetCancel(true)?;
                    }
                }
                Ok(())
            })),
            &mut 0,
        )?;
        web.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut 0,
        )?;
        let origin = url.clone();
        web.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
                let Some(args) = args else { return Ok(()) };
                let mut source = PWSTR::null();
                args.Source(&mut source)?;
                if Url::parse(&CoTaskMemPWSTR::from(source).to_string()).ok().as_ref() != Some(&origin) {
                    return Ok(());
                }
                let mut message = PWSTR::null();
                args.WebMessageAsJson(&mut message)?;
                let Ok(message) = serde_json::from_str::<Value>(&CoTaskMemPWSTR::from(message).to_string()) else {
                    return Ok(());
                };
                let reply = std::panic::catch_unwind(|| handler(&message)).unwrap_or(None);
                if let (Some(reply), Some(sender)) = (reply, sender) {
                    let _ = sender.PostWebMessageAsJson(&HSTRING::from(reply.to_string()));
                }
                Ok(())
            })),
            &mut 0,
        )?;
    }
    Ok(())
}
