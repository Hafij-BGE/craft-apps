//! Linux: the web views run WebKitGTK on a thread of their own, which runs GTK's main loop.
//! Each view is an X11 child window of the suite's window (wry's `build_as_child`); `send` hands
//! the thread its work as idle callbacks on GLib's main context, which GTK's loop runs.

use std::cell::RefCell;
use std::collections::HashMap;
use std::os::raw::c_ulong;
use std::path::PathBuf;
use std::sync::{OnceLock, mpsc};

use gtk::glib;
use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;
use wry::WebViewExtUnix;
use wry::raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, WindowHandle, XlibWindowHandle};

use super::{Cmd, PxRect};

/// GTK started (on its thread), or why it couldn't.
fn started() -> &'static Result<(), String> {
    static STARTED: OnceLock<Result<(), String>> = OnceLock::new();
    STARTED.get_or_init(|| {
        if std::env::var_os("DISPLAY").is_none() {
            return Err("The web view needs an X11 display (XWayland on a Wayland desktop).".into());
        }
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("webview-gtk".into())
            .spawn(move || {
                // The views are children of the suite's X11 window, so GTK must use X11 too.
                gtk::gdk::set_allowed_backends("x11");
                match gtk::init() {
                    Ok(()) => {
                        let _ = tx.send(Ok(()));
                        gtk::main();
                    }
                    Err(e) => {
                        let _ = tx.send(Err(format!("The web view couldn't start GTK: {e}")));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        rx.recv().unwrap_or_else(|_| Err("The web view couldn't start GTK".into()))
    })
}

pub fn available() -> Result<(), String> {
    started().clone()
}

pub fn send(cmd: Cmd) {
    if started().is_ok() {
        // Always queued for GTK's thread, never run here (as `MainContext::invoke` may be while
        // GTK's loop isn't running yet).
        glib::idle_add_once(move || apply(cmd));
    }
}

/// The suite's X11 window, which the views go in.
pub fn parent_of(frame: &eframe::Frame) -> Result<u64, String> {
    match frame.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Xlib(h)) => Ok(h.window as u64),
        Ok(RawWindowHandle::Xcb(h)) => Ok(h.window.get() as u64),
        Ok(_) => Err("The web view needs the X11 window: start Craft Suite without CRAFT_SUITE_WAYLAND.".into()),
        Err(e) => Err(format!("Web view: no window ({e})")),
    }
}

/// Nothing to do on the window's thread here: GTK has its own.
pub fn pump(_frame: &eframe::Frame) {}

struct Parent(u64);

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = RawWindowHandle::Xlib(XlibWindowHandle::new(self.0 as c_ulong));
        // SAFETY: the suite's window outlives its tabs' views (they're destroyed with the tabs,
        // and the window is the last to go).
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

struct View {
    webview: wry::WebView,
    /// The suite's window, which gets the keyboard back.
    parent: u64,
}

thread_local! {
    static VIEWS: RefCell<HashMap<u64, View>> = RefCell::new(HashMap::new());
    /// The AI websites' sign-in and storage.
    static WEB_CONTEXT: RefCell<Option<wry::WebContext>> = const { RefCell::new(None) };
}

/// Where the AI websites keep their storage (sign-in, cookies).
fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("craft-suite/webai"))
}

fn bounds(r: PxRect) -> wry::Rect {
    wry::Rect { position: wry::dpi::PhysicalPosition::new(r.x, r.y).into(), size: wry::dpi::PhysicalSize::new(r.w, r.h).into() }
}

fn apply(cmd: Cmd) {
    match cmd {
        Cmd::Bounds(id, r) => with_view(id, |v| {
            let _ = v.webview.set_bounds(bounds(r));
        }),
        Cmd::Visible(id, visible) => with_view(id, |v| {
            let _ = v.webview.set_visible(visible);
        }),
        Cmd::Unfocus(id) => with_view(id, |v| x_focus(v.parent)),
        Cmd::Eval(id, js) => with_view(id, |v| {
            let _ = v.webview.evaluate_script(&js);
        }),
        Cmd::CreateWeb { id, parent, rect, url, init } => {
            if let Err(e) = create_web(id, parent, rect, &url, init) {
                log::warn!("web AI view: {e}");
            }
        }
        Cmd::Load(id, url) => with_view(id, |v| {
            let _ = v.webview.load_url(&url);
        }),
    }
}

/// WebKitGTK's own user agent makes some AI sites (Gemini) never answer; they work as Safari.
const SAFARI_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";

/// The Ask AI panel's Web view: an AI website, signed in with the user's own account.
fn create_web(id: u64, parent: u64, rect: PxRect, url: &str, init: String) -> Result<(), String> {
    let webview = WEB_CONTEXT.with(|context| -> Result<wry::WebView, String> {
        let mut context = context.borrow_mut();
        let context = context.get_or_insert_with(|| wry::WebContext::new(data_dir()));
        wry::WebViewBuilder::new_with_web_context(context)
            .with_id("webai")
            .with_user_agent(SAFARI_UA)
            .with_initialization_script_for_main_only(init, true)
            .with_navigation_handler(web_navigation)
            .with_new_window_req_handler(move |url, _| {
                // Sign-in pages and links the site opens in a new window: here, in the same view.
                if web_navigation(url.clone()) {
                    super::send(Cmd::Load(id, url));
                }
                wry::NewWindowResponse::Deny
            })
            // Without these WebKitGTK drops the site's downloads (Gemini's Export › Download):
            // they go to ~/Downloads (wry picks the name, never overwriting).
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
    // A click gives the page the keyboard (an X11 child window gets keys only with the focus).
    webview.webview().connect_button_press_event(|w, _| {
        if let Some(xid) = w.toplevel().and_then(|t| t.window()).and_then(|g| g.downcast::<gdkx11::X11Window>().ok()).map(|x| x.xid()) {
            x_focus_page(xid as u64);
        }
        super::WEB_FOCUSED.store(true, std::sync::atomic::Ordering::Relaxed);
        glib::Propagation::Proceed
    });
    VIEWS.with(|views| views.borrow_mut().insert(id, View { webview, parent }));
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

fn with_view(id: u64, f: impl FnOnce(&View)) {
    VIEWS.with(|views| {
        if let Some(v) = views.borrow().get(&id) {
            f(v);
        }
    });
}

/// Runs `f` with Xlib and GDK's own connection to the X server, ignoring X errors (a window that
/// is gone, or not mapped yet).
fn with_x(f: impl FnOnce(&x11_dl::xlib::Xlib, *mut x11_dl::xlib::Display)) {
    static XLIB: OnceLock<Option<x11_dl::xlib::Xlib>> = OnceLock::new();
    let Some(xlib) = XLIB.get_or_init(|| x11_dl::xlib::Xlib::open().ok()) else { return };
    let Some(display) = gtk::gdk::Display::default() else { return };
    let Ok(x11) = display.clone().downcast::<gdkx11::X11Display>() else { return };
    gtk::gdk::error_trap_push();
    // SAFETY: GDK's display, used on GDK's thread; it lives as long as GTK runs.
    let xdisplay = unsafe { gdkx11::ffi::gdk_x11_display_get_xdisplay(x11.to_glib_none().0) } as *mut x11_dl::xlib::Display;
    f(xlib, xdisplay);
    display.flush();
    gtk::gdk::error_trap_pop_ignored();
}

/// Gives the keyboard to the X11 window `xid`.
fn x_focus(xid: u64) {
    // SAFETY: plain Xlib calls on a live display.
    with_x(|xlib, d| unsafe {
        (xlib.XSetInputFocus)(d, xid as c_ulong, x11_dl::xlib::RevertToParent, x11_dl::xlib::CurrentTime);
    });
}

/// Gives the keyboard to the page: the window GTK made inside wry's container (`xid`), which is
/// the one GDK listens to for keys. X reports key presses to the focus window itself while the
/// pointer is elsewhere in the suite's window, so it must be that one, not the container.
fn x_focus_page(xid: u64) {
    let mut target = xid as c_ulong;
    // SAFETY: plain Xlib calls on a live display; XQueryTree's list is freed with XFree.
    with_x(|xlib, d| unsafe {
        for _ in 0..4 {
            let (mut root, mut parent) = (0, 0);
            let mut children: *mut c_ulong = std::ptr::null_mut();
            let mut n: std::os::raw::c_uint = 0;
            if (xlib.XQueryTree)(d, target, &mut root, &mut parent, &mut children, &mut n) == 0 {
                break;
            }
            let first = if n > 0 && !children.is_null() { Some(*children) } else { None };
            if !children.is_null() {
                (xlib.XFree)(children.cast());
            }
            match first {
                Some(child) => target = child,
                None => break,
            }
        }
        (xlib.XSetInputFocus)(d, target, x11_dl::xlib::RevertToParent, x11_dl::xlib::CurrentTime);
    });
}
