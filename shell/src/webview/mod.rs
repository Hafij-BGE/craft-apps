//! The system's web view (WebKitGTK on Linux, WebView2 on Windows) as a native child window of
//! the suite's window: Ask AI's Web tab (`ai::web`) shows an AI website in it.
//!
//! The view lives outside egui: each frame the panel reports its rectangle, and the view is
//! hidden while something egui draws (a menu, a prompt) covers it. Linux: WebKitGTK on a thread
//! of its own running GTK, the view a child of the window's X11 window (the suite runs through
//! XWayland on Wayland desktops). Windows: WebView2 on the window's own thread.

#[cfg(all(unix, not(target_os = "macos")))]
#[path = "gtk_host.rs"]
mod host;
#[cfg(windows)]
#[path = "win_host.rs"]
mod host;

use std::sync::OnceLock;

/// A rectangle of the window in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PxRect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

/// What the web view's thread is asked to do.
pub enum Cmd {
    Bounds(u64, PxRect),
    Visible(u64, bool),
    /// Give the keyboard back to the window.
    Unfocus(u64),
    Eval(u64, String),
    /// The Ask AI panel's Web view: an AI website (`url`) with the user's own sign-in, and
    /// `init` (the prompt-box helper) run in every page it loads.
    CreateWeb { id: u64, parent: u64, rect: PxRect, url: String, init: String },
    /// Open `url` in a view.
    Load(u64, String),
}

/// The Ask AI Web view was clicked and has the keyboard (set on the views' thread).
pub(crate) static WEB_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Files the Ask AI Web view finished downloading: (the file, saved). Set on the views' thread,
/// shown as a message by the app.
pub(crate) static WEB_DOWNLOADS: std::sync::Mutex<Vec<(String, bool)>> = std::sync::Mutex::new(Vec::new());

/// Where the Web view saves downloads (Settings › Ask AI); `None`: the system's Downloads folder.
pub(crate) static WEB_DOWNLOAD_DIR: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// A Web view download starts (views' thread): `path` (the Downloads folder and the site's file
/// name) moves to the chosen folder, never over an existing file.
pub(crate) fn web_download_path(path: &mut std::path::PathBuf) -> bool {
    let mut dir = WEB_DOWNLOAD_DIR.lock().ok().and_then(|d| d.clone());
    // Without a Downloads folder set up (no XDG user dirs) wry picks the working folder: ~/Downloads instead.
    if dir.is_none() && std::env::current_dir().is_ok_and(|c| path.parent() == Some(c.as_path())) {
        dir = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(|h| std::path::PathBuf::from(h).join("Downloads"));
    }
    if let (Some(dir), Some(name)) = (dir, path.file_name().map(|n| n.to_owned())) {
        let _ = std::fs::create_dir_all(&dir);
        let name = std::path::Path::new(&name);
        let stem = name.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = name.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        let mut p = dir.join(name);
        let mut n = 1;
        while p.exists() {
            p = dir.join(format!("{stem} ({n}){ext}"));
            n += 1;
        }
        *path = p;
    }
    true
}

/// A Web view download ended (views' thread).
pub(crate) fn web_downloaded(file: String, saved: bool) {
    if let Ok(mut d) = WEB_DOWNLOADS.lock() {
        d.push((file, saved));
    }
    repaint();
}

/// The suite's native window, which views go in.
pub(crate) fn parent_of(frame: &eframe::Frame) -> Result<u64, String> {
    host::available()?;
    host::parent_of(frame)
}

static CTX: OnceLock<egui::Context> = OnceLock::new();

/// The window's egui context, repainted when the views' thread has news.
pub(crate) fn set_ctx(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

fn repaint() {
    if let Some(ctx) = CTX.get() {
        ctx.request_repaint();
    }
}

/// Hands `cmd` to the views' thread.
pub(crate) fn send(cmd: Cmd) {
    host::send(cmd);
}

pub(crate) fn to_px(r: egui::Rect, ppp: f32) -> PxRect {
    let x = (r.min.x * ppp).round() as i32;
    let y = (r.min.y * ppp).round() as i32;
    let w = ((r.max.x * ppp).round() as i32 - x).max(1) as u32;
    let h = ((r.max.y * ppp).round() as i32 - y).max(1) as u32;
    PxRect { x, y, w, h }
}

/// Something egui shows above the panels (a menu, a popup, a prompt) overlaps `area`: the native
/// view would hide it, so the view steps aside meanwhile.
pub(crate) fn covered(ctx: &egui::Context, area: egui::Rect) -> bool {
    let toast = egui::Id::new("craft_suite_toast");
    ctx.memory(|m| {
        m.areas().visible_layer_ids().into_iter().any(|layer| {
            matches!(layer.order, egui::Order::Middle | egui::Order::Foreground | egui::Order::Debug)
                && layer.id != toast
                && m.area_rect(layer.id).is_some_and(|r| r.intersects(area))
        })
    })
}

/// After each frame: runs what needs the window's own thread (Windows).
pub fn pump(frame: &eframe::Frame) {
    host::pump(frame);
}
