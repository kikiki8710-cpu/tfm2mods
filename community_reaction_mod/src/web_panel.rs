use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex};

#[cfg(feature = "private-openai")]
use serde_json::json;
use serde_json::Value;
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, CoTaskMemPWSTR,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, WebMessageReceivedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetClientRect, GetForegroundWindow,
    GetGUIThreadInfo, IsChild, IsIconic, IsWindow, MsgWaitForMultipleObjectsEx, PeekMessageW,
    SetWindowPos, TranslateMessage, GUITHREADINFO, MSG, MWMO_INPUTAVAILABLE, PM_REMOVE, QS_ALLINPUT,
    SWP_NOACTIVATE, SWP_NOREDRAW, SWP_NOZORDER, WINDOW_EX_STYLE, WM_QUIT, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_VISIBLE,
};

#[cfg(feature = "private-openai")]
use crate::openai;

#[cfg(not(feature = "private-openai"))]
const EMBEDDED_SCRIPT: &str = "globalThis.tfm2CommunityEmbedded = true;";
#[cfg(feature = "private-openai")]
const EMBEDDED_SCRIPT: &str = concat!(
    "globalThis.tfm2CommunityEmbedded = true;\n",
    include_str!("private_openai.js")
);

#[derive(Clone, Copy)]
pub struct Placement {
    pub pane: (f32, f32, f32, f32),
    pub canvas: (f32, f32, f32, f32),
}

#[derive(Clone, Copy)]
struct Request {
    placement: Placement,
    open: bool,
}

pub struct Panel {
    desired: Arc<Mutex<Option<Request>>>,
    worker: std::thread::JoinHandle<()>,
}

impl Panel {
    pub fn start(
        window: usize,
        gallery: PathBuf,
        placement: Placement,
        close: fn(),
    ) -> std::io::Result<Self> {
        let desired = Arc::new(Mutex::new(Some(Request {
            placement,
            open: false,
        })));
        let target = desired.clone();
        let worker = std::thread::Builder::new()
            .name("tfm2-community-web".into())
            .spawn(move || {
                if let Err(error) = run(window, gallery, target, close) {
                    eprintln!("[community_reaction_mod] WebView2: {error}");
                }
            })?;
        Ok(Self { desired, worker })
    }

    pub fn is_finished(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn place(&self, placement: Option<Placement>, open: bool) {
        *self.desired.lock().unwrap_or_else(|e| e.into_inner()) =
            placement.map(|placement| Request { placement, open });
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
    gallery: PathBuf,
    desired: Arc<Mutex<Option<Request>>>,
    close: fn(),
) -> Result<(), Box<dyn std::error::Error>> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let _apartment = ComApartment;
    let hwnd = HWND(window as *mut _);
    if !gallery.is_file() {
        return Err("gallery HTML missing".into());
    }
    let url = Url::from_file_path(&gallery).map_err(|_| "invalid gallery path")?;
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA missing")?;
    let profile = HSTRING::from(
        PathBuf::from(local)
            .join("TFM2Community/WebView2")
            .as_os_str(),
    );
    let (env_tx, env_rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &profile, None, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |status, env| {
            let _ = env_tx.send(status.map(|_| env));
            Ok(())
        }),
    )?;
    let env = env_rx.recv()??.ok_or("missing WebView2 environment")?;
    // Park the live child outside the game client until its page is ready.
    // Moving it avoids a window visibility change or erasing the game surface.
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
        Box::new(move |handler| unsafe {
            env.CreateCoreWebView2Controller(host_hwnd, &handler)
                .map_err(Into::into)
        }),
        Box::new(move |status, controller| {
            let _ = ctl_tx.send(status.map(|_| controller));
            Ok(())
        }),
    )?;
    let controller = WebController(ctl_rx.recv()??.ok_or("missing WebView2 controller")?);
    let controller_ref = &controller.0;
    let web = unsafe { controller_ref.CoreWebView2()? };
    let view = web.clone();
    AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            view.AddScriptToExecuteOnDocumentCreated(
                &HSTRING::from(EMBEDDED_SCRIPT),
                &handler,
            )
            .map_err(Into::into)
        }),
        Box::new(|status, _| status),
    )?;
    #[cfg(feature = "private-openai")]
    let (result_tx, result_rx) = mpsc::channel();
    #[cfg(feature = "private-openai")]
    let inflight = Rc::new(Cell::new(false));
    configure(
        &web,
        &url,
        close,
        #[cfg(feature = "private-openai")]
        inflight.clone(),
        #[cfg(feature = "private-openai")]
        result_tx,
    )?;
    let page_ready = Rc::new(Cell::new(None));
    let navigation = page_ready.clone();
    unsafe {
        if let Ok(controller2) = controller_ref.cast::<ICoreWebView2Controller2>() {
            controller2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                A: 255,
                R: 22,
                G: 22,
                B: 26,
            })?;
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

    let mut viewport = (1, 1);
    let mut host_bounds = (-1, -1, 1, 1);
    let mut previous_position = None;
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
        #[cfg(feature = "private-openai")]
        if let Ok(reply) = result_rx.try_recv() {
            inflight.set(false);
            let _ = unsafe { web.PostWebMessageAsJson(&HSTRING::from(reply.to_string())) };
        }
        if page_ready.get() == Some(false) {
            return Err("gallery navigation failed".into());
        }
        let request = *desired.lock().unwrap_or_else(|e| e.into_inner());
        let bounds = request.and_then(|request| pixel_bounds(hwnd, request.placement));
        let (width, height) = bounds
            .map(|rect| (rect.right - rect.left, rect.bottom - rect.top))
            .unwrap_or(viewport);
        if (width, height) != viewport {
            unsafe {
                controller_ref.SetBounds(RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                })?;
            }
            viewport = (width, height);
        }
        let shown = bounds.filter(|_| {
            request.is_some_and(|request| request.open) && page_ready.get() == Some(true)
        });
        let (x, y) = shown.map_or((-width, -height), |rect| (rect.left, rect.top));
        if (x, y, width, height) != host_bounds {
            if shown.is_none() && previous_position.is_some() {
                restore_game_focus(hwnd, host_hwnd);
            }
            unsafe {
                SetWindowPos(
                    host_hwnd,
                    None,
                    x,
                    y,
                    width,
                    height,
                    SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOZORDER,
                )?;
            }
            host_bounds = (x, y, width, height);
        }
        if shown.is_some() {
            let mut position = POINT::default();
            if unsafe { ClientToScreen(host_hwnd, &mut position).as_bool() }
                && previous_position != Some(position)
            {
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
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut info).is_ok()
            && (info.hwndFocus == host || IsChild(host, info.hwndFocus).as_bool())
        {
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

fn configure(
    web: &ICoreWebView2,
    url: &Url,
    close: fn(),
    #[cfg(feature = "private-openai")] inflight: Rc<Cell<bool>>,
    #[cfg(feature = "private-openai")] result_tx: mpsc::Sender<Value>,
) -> windows::core::Result<()> {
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
                    if Url::parse(&CoTaskMemPWSTR::from(uri).to_string())
                        .ok()
                        .as_ref()
                        != Some(&origin)
                    {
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
        web.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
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
            match message["kind"].as_str() {
                Some("close") => close(),
                #[cfg(feature = "private-openai")]
                Some("generate") if !inflight.get() => {
                    let (Some(id), Some(prompt)) = (message["id"].as_u64(), message["prompt"].as_str()) else {
                        return Ok(());
                    };
                    if prompt.is_empty() || prompt.len() > 512 * 1024 {
                        let _ = result_tx.send(json!({"id": id, "error": "생성할 요청이 비어 있거나 너무 깁니다."}));
                        return Ok(());
                    }
                    let prompt = prompt.to_owned();
                    let max = message["maxTokens"].as_u64().unwrap_or(4000);
                    let gallery_voice = message["galleryVoice"].as_bool().unwrap_or(false);
                    let tx = result_tx.clone();
                    inflight.set(true);
                    if std::thread::Builder::new().name("tfm2-community-openai".into()).spawn(move || {
                        let result = match openai::generate(&prompt, max, gallery_voice) {
                            Ok(text) => json!({"id": id, "text": text}),
                            Err(error) => json!({"id": id, "error": error}),
                        };
                        let _ = tx.send(result);
                    }).is_err() {
                        let _ = result_tx.send(json!({"id": id, "error": "OpenAI 요청을 시작할 수 없습니다."}));
                    }
                }
                _ => {}
            }
            Ok(())
        })), &mut 0)?;
    }
    Ok(())
}
