use super::window_state::{self, Monitor, WindowState};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::run_return::EventLoopExtRunReturn,
    window::{Fullscreen, Window, WindowBuilder},
};
use wry::WebViewBuilder;

/// Gives pages `window.__acRequest(body) -> Promise<string>` over wry IPC.
const BRIDGE: &str = r#"(()=>{let next=0;const pending=new Map();
window.__acReply=(id,ok,value)=>{const p=pending.get(id);if(!p)return;pending.delete(id);ok?p.resolve(value):p.reject(Error(value));};
window.__acRequest=(body)=>new Promise((resolve,reject)=>{const id=++next;pending.set(id,{resolve,reject});window.ipc.postMessage(JSON.stringify({id,body}));});})();"#;

/// #1213: the restorable frame. A maximized or full-screen window keeps the last normal frame
/// underneath, as the system does.
fn snapshot(window: &Window, normal: &mut Option<WindowState>) -> Option<WindowState> {
    let (maximized, fullscreen) = (window.is_maximized(), window.fullscreen().is_some());
    if !maximized && !fullscreen && !window.is_minimized() {
        if let Ok(position) = window.outer_position() {
            let size = window.inner_size().to_logical::<f64>(window.scale_factor());
            *normal = Some(WindowState {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
                maximized: false,
                fullscreen: false,
            });
        }
    }
    normal.map(|state| WindowState {
        maximized,
        fullscreen,
        ..state
    })
}

struct Reply {
    id: u64,
    value: Result<String, String>,
}

pub fn open(room: Arc<super::super::Room>) -> Result<(), String> {
    let document = room.document()?;
    let mut event_loop = EventLoopBuilder::<Reply>::with_user_event().build();
    let state_path = window_state::path();
    let monitors: Vec<Monitor> = event_loop
        .available_monitors()
        .map(|m| Monitor {
            x: m.position().x,
            y: m.position().y,
            width: m.size().width,
            height: m.size().height,
            scale: m.scale_factor(),
        })
        .collect();
    let saved = state_path
        .as_deref()
        .and_then(window_state::load)
        .and_then(|state| window_state::clamp(state, &monitors));
    let builder = WindowBuilder::new()
        .with_title(crate::ui::messages::text(
            // GitHub #772: one neutral caption for every stage of the unified window.
            "native.window_title",
        ))
        .with_window_icon(Some(
            tao::window::Icon::from_rgba(include_bytes!("../assets/ac-64.rgba").to_vec(), 64, 64)
                .map_err(|e| {
                crate::ui::messages::render(
                    "native.ac_application_icon_initialization_failed_450d71",
                    &[("e", &e.to_string())],
                )
            })?,
        ))
        .with_min_inner_size(LogicalSize::new(
            window_state::MIN_WIDTH,
            window_state::MIN_HEIGHT,
        ));
    let builder = match saved {
        Some(state) => builder
            .with_position(PhysicalPosition::new(state.x, state.y))
            .with_inner_size(LogicalSize::new(state.width, state.height))
            .with_maximized(state.maximized)
            .with_fullscreen(state.fullscreen.then_some(Fullscreen::Borderless(None))),
        None => builder.with_inner_size(LogicalSize::new(1280.0, 860.0)),
    };
    let window = builder.build(&event_loop).map_err(|e| {
        crate::ui::messages::render(
            "native.native_window_initialization_failed_071776",
            &[("e", &e.to_string())],
        )
    })?;
    let proxy = event_loop.create_proxy();
    let closed = Arc::new(AtomicBool::new(false));
    let active = Arc::new(AtomicUsize::new(0));
    let (ipc_closed, ipc_active) = (closed.clone(), active.clone());
    let loaded = AtomicBool::new(false);
    let shell = room.clone();
    let mut asked: Option<std::time::Instant> = None;
    let mut normal = saved.map(|state| WindowState {
        maximized: false,
        fullscreen: false,
        ..state
    });
    // Saved shortly after the last move or resize: an update restart exits without closing.
    let mut save_at: Option<Instant> = None;
    let webview = WebViewBuilder::new()
        .with_incognito(true)
        .with_devtools(false)
        .with_initialization_script(BRIDGE)
        .with_html(document)
        // Only the embedded document may load; every later navigation is refused.
        .with_navigation_handler(move |_| !loaded.swap(true, Ordering::AcqRel))
        .with_ipc_handler(move |request| {
            let Ok(packet) = serde_json::from_str::<serde_json::Value>(request.body()) else {
                return;
            };
            let (Some(id), Some(body)) = (packet["id"].as_u64(), packet["body"].as_str()) else {
                return;
            };
            if ipc_closed.load(Ordering::Acquire) {
                return;
            }
            if ipc_active.fetch_add(1, Ordering::AcqRel) >= 8 {
                ipc_active.fetch_sub(1, Ordering::AcqRel);
                let _ = proxy.send_event(Reply {
                    id,
                    value: Err(
                        crate::ui::messages::text("native.native_controller_is_busy").into(),
                    ),
                });
                return;
            }
            let (room, proxy, active) = (room.clone(), proxy.clone(), ipc_active.clone());
            let body = body.to_owned();
            let spawned = std::thread::Builder::new()
                .name("room-request".into())
                .spawn(move || {
                    let value = std::panic::catch_unwind(|| room.dispatch(body.as_bytes()))
                        .unwrap_or_else(|_| {
                            Err(crate::ui::messages::text("native.native_controller_failed").into())
                        })
                        .map(|value| value.to_string());
                    active.fetch_sub(1, Ordering::AcqRel);
                    let _ = proxy.send_event(Reply { id, value });
                });
            if spawned.is_err() {
                ipc_active.fetch_sub(1, Ordering::AcqRel);
            }
        })
        .build(&window)
        .map_err(|e| {
            crate::ui::messages::render(
                "native.webview2_initialization_failed_install_the_microsoft_edge_webview2",
                &[("e", &e.to_string())],
            )
        })?;
    event_loop.run_return(move |event, _, control| {
        *control = ControlFlow::Wait;
        match event {
            Event::UserEvent(reply) => {
                let (ok, value) = match reply.value {
                    Ok(value) => (true, value),
                    Err(error) => (false, error),
                };
                let value = serde_json::to_string(&value).unwrap_or_else(|_| "\"\"".into());
                let _ = webview
                    .evaluate_script(&format!("window.__acReply({},{ok},{value})", reply.id));
                if shell.closing() {
                    closed.store(true, Ordering::Release);
                    *control = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Moved(_),
                ..
            } => save_at = Some(Instant::now() + Duration::from_millis(500)),
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                save_at = Some(Instant::now() + Duration::from_millis(500));
                // #853: keep the WebView viewport in physical client pixels, including DPI changes.
                let size = window.inner_size();
                if size.width > 0 && size.height > 0 {
                    let bounds = wry::Rect {
                        position: wry::dpi::PhysicalPosition::new(0, 0).into(),
                        size: wry::dpi::PhysicalSize::new(size.width, size.height).into(),
                    };
                    if let Err(error) = webview.set_bounds(bounds) {
                        eprintln!("WebView2 viewport resize failed: {error}");
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                // R-118: a working run asks first; asking again within 10 s, or nothing to ask about, closes.
                if shell.closing()
                    || asked.is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(10))
                    || shell.active_runs().is_empty()
                {
                    closed.store(true, Ordering::Release);
                    *control = ControlFlow::Exit;
                } else {
                    asked = Some(std::time::Instant::now());
                    let _ = webview.evaluate_script(super::CLOSE_REQUESTED);
                }
            }
            _ => {}
        }
        let exiting = *control == ControlFlow::Exit;
        if let Some(at) = save_at.filter(|_| !exiting) {
            if Instant::now() < at {
                *control = ControlFlow::WaitUntil(at);
                return;
            }
        }
        if save_at.take().is_some() || exiting {
            if let (Some(path), Some(state)) = (&state_path, snapshot(&window, &mut normal)) {
                if let Err(error) = window_state::save(path, &state) {
                    eprintln!("window state save failed: {error}");
                }
            }
        }
    });
    Ok(())
}
