//! Windows: the web views are WebView2 child windows of the suite's window, made and driven on
//! the window's own thread: `send` queues the work and `pump` (after each frame) runs it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::sync::Mutex;

use wry::raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};

use super::{Cmd, PxRect};

static QUEUE: Mutex<Vec<Cmd>> = Mutex::new(Vec::new());

pub fn available() -> Result<(), String> {
    Ok(())
}

pub fn send(cmd: Cmd) {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(cmd);
    super::repaint();
}

pub fn parent_of(frame: &eframe::Frame) -> Result<u64, String> {
    match frame.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => Ok(h.hwnd.get() as u64),
        Ok(_) => Err("Web view: not a Win32 window".into()),
        Err(e) => Err(format!("Web view: no window ({e})")),
    }
}

pub fn pump(_frame: &eframe::Frame) {
    let work: Vec<Cmd> = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
    for cmd in work {
        apply(cmd);
    }
}

struct Parent(u64);

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?;
        // SAFETY: the suite's window outlives its tabs' views.
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(hwnd))) })
    }
}

thread_local! {
    static VIEWS: RefCell<HashMap<u64, wry::WebView>> = RefCell::new(HashMap::new());
    /// The AI websites' sign-in and storage.
    static WEB_CONTEXT: RefCell<Option<wry::WebContext>> = const { RefCell::new(None) };
}

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")).map(|d| PathBuf::from(d).join("craft-suite").join("webai"))
}

fn bounds(r: PxRect) -> wry::Rect {
    wry::Rect { position: wry::dpi::PhysicalPosition::new(r.x, r.y).into(), size: wry::dpi::PhysicalSize::new(r.w, r.h).into() }
}

fn apply(cmd: Cmd) {
    match cmd {
        Cmd::Bounds(id, r) => with_view(id, |v| {
            let _ = v.set_bounds(bounds(r));
        }),
        Cmd::Visible(id, visible) => with_view(id, |v| {
            let _ = v.set_visible(visible);
        }),
        Cmd::Unfocus(id) => with_view(id, |v| {
            let _ = v.focus_parent();
        }),
        Cmd::Eval(id, js) => with_view(id, |v| {
            let _ = v.evaluate_script(&js);
        }),
        Cmd::CreateWeb { id, parent, rect, url, init } => {
            if let Err(e) = create_web(id, parent, rect, &url, init) {
                log::warn!("web AI view: {e}");
            }
        }
        Cmd::Load(id, url) => with_view(id, |v| {
            let _ = v.load_url(&url);
        }),
    }
}

/// The Ask AI panel's Web view: an AI website, signed in with the user's own account.
fn create_web(id: u64, parent: u64, rect: PxRect, url: &str, init: String) -> Result<(), String> {
    let webview = WEB_CONTEXT.with(|context| -> Result<wry::WebView, String> {
        let mut context = context.borrow_mut();
        let context = context.get_or_insert_with(|| wry::WebContext::new(data_dir()));
        wry::WebViewBuilder::new_with_web_context(context)
            .with_id("webai")
            .with_initialization_script_for_main_only(init, true)
            .with_navigation_handler(web_navigation)
            .with_new_window_req_handler(move |url, _| {
                if web_navigation(url.clone()) {
                    super::send(Cmd::Load(id, url));
                }
                wry::NewWindowResponse::Deny
            })
            // Downloads go to the folder set in Settings › Ask AI, and open in the suite.
            .with_download_started_handler(|_, path| super::web_download_path(path))
            .with_download_completed_handler(|url, path, ok| {
                let file = path.map(|p| p.display().to_string()).unwrap_or(url);
                super::web_downloaded(file, ok);
            })
            .with_devtools(cfg!(debug_assertions))
            .with_bounds(bounds(rect))
            .with_url(url)
            .build_as_child(&Parent(parent))
            .map_err(|e| e.to_string())
    })?;
    VIEWS.with(|views| views.borrow_mut().insert(id, webview));
    Ok(())
}

/// Web pages (the AI site, its sign-in) stay in the view; mail and other links go to the system.
fn web_navigation(url: String) -> bool {
    let lower = url.to_ascii_lowercase();
    if ["https://", "http://", "about:", "data:", "blob:"].iter().any(|p| lower.starts_with(p)) {
        return true;
    }
    crate::system::open(&url);
    false
}

fn with_view(id: u64, f: impl FnOnce(&wry::WebView)) {
    VIEWS.with(|views| {
        if let Some(v) = views.borrow().get(&id) {
            f(v);
        }
    });
}
