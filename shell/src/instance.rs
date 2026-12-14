//! One window per app: starting the app with a file while it is already running hands the file to
//! the running window, which opens it in a new tab (when tabs are on). `--new-window` skips this.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
#[cfg(all(unix, not(target_os = "macos")))]
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

static INBOX: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[cfg(all(unix, not(target_os = "macos")))]
static X11_WINDOW: AtomicU32 = AtomicU32::new(0);

/// Records the main X11 window id so the listener thread can un-minimize and raise it immediately.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn set_x11_window(window: u32) {
    X11_WINDOW.store(window, Ordering::Relaxed);
}

/// True when the window is running on X11/XWayland and was already raised directly via X11.
pub fn has_x11_window() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        X11_WINDOW.load(Ordering::Relaxed) != 0
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        false
    }
}

/// Un-minimizes and raises the X11 window directly so GNOME/Mutter and other WMs restore it
/// immediately even when minimized (when eframe may not be pumping frames) and without a
/// "Window is ready" popup.
#[cfg(all(unix, not(target_os = "macos")))]
fn raise_x11_window() {
    let win = X11_WINDOW.load(Ordering::Relaxed);
    if win == 0 {
        return;
    }
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ClientMessageData, ClientMessageEvent, ConnectionExt, EventMask};
    let Ok((conn, screen_num)) = x11rb::connect(None) else { return };
    let Some(screen) = conn.setup().roots.get(screen_num) else { return };
    let root = screen.root;
    let _ = conn.map_window(win);
    if let Ok(cookie) = conn.intern_atom(false, b"_NET_WM_STATE")
        && let Ok(state_atom) = cookie.reply()
        && let Ok(cookie) = conn.intern_atom(false, b"_NET_WM_STATE_HIDDEN")
        && let Ok(hidden_atom) = cookie.reply()
    {
        let ev = ClientMessageEvent {
            response_type: x11rb::protocol::xproto::CLIENT_MESSAGE_EVENT,
            format: 32,
            sequence: 0,
            window: win,
            type_: state_atom.atom,
            data: ClientMessageData::from([0u32, hidden_atom.atom, 0, 2, 0]),
        };
        let _ = conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ev);
    }
    if let Ok(cookie) = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")
        && let Ok(active_atom) = cookie.reply()
    {
        let ev = ClientMessageEvent {
            response_type: x11rb::protocol::xproto::CLIENT_MESSAGE_EVENT,
            format: 32,
            sequence: 0,
            window: win,
            type_: active_atom.atom,
            data: ClientMessageData::from([2u32, x11rb::CURRENT_TIME, 0, 0, 0]),
        };
        let _ = conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ev);
    }
    let _ = conn.flush();
}

/// The file the running window left: "port token". Only this user can read it.
fn info_path() -> Option<std::path::PathBuf> {
    Some(crate::settings::shared_path()?.parent()?.join(format!("{}.instance", crate::BIN)))
}

/// Hands `files` to a running window of this app. True when it took them: this process should exit.
pub fn forward(files: &[String]) -> bool {
    if files.is_empty() {
        return false;
    }
    let Some(info) = info_path().and_then(|p| std::fs::read_to_string(p).ok()) else {
        return false;
    };
    let mut it = info.split_whitespace();
    let (Some(port), Some(token)) = (it.next().and_then(|p| p.parse::<u16>().ok()), it.next()) else {
        return false;
    };
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) else {
        return false;
    };
    s.set_read_timeout(Some(Duration::from_secs(2))).ok();
    let mut msg = format!("{token}\n");
    for f in files {
        if !f.contains('\n') {
            msg.push_str(f);
            msg.push('\n');
        }
    }
    msg.push('\n');
    if s.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let mut reply = String::new();
    s.take(8).read_to_string(&mut reply).ok();
    reply.trim() == "ok"
}

/// Starts listening for files from later starts of this app.
pub fn serve(ctx: &egui::Context) {
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else {
        return;
    };
    let Ok(port) = listener.local_addr().map(|a| a.port()) else {
        return;
    };
    let token = {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        format!("{:016x}", h.finish())
    };
    let Some(path) = info_path() else { return };
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    if opts.open(&path).and_then(|mut f| f.write_all(format!("{port} {token}").as_bytes())).is_err() {
        return;
    }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            conn.set_read_timeout(Some(Duration::from_secs(2))).ok();
            let mut reader = BufReader::new(&conn);
            let mut first = String::new();
            if reader.read_line(&mut first).is_err() || first.trim() != token {
                continue;
            }
            let mut files = Vec::new();
            let mut line = String::new();
            while line.clear() == () && reader.read_line(&mut line).is_ok_and(|n| n > 0) {
                let l = line.trim_end_matches(['\r', '\n']);
                if l.is_empty() {
                    break;
                }
                files.push(l.to_string());
            }
            if let Ok(mut inbox) = INBOX.lock() {
                inbox.extend(files);
            }
            let _ = (&conn).write_all(b"ok\n");
            #[cfg(all(unix, not(target_os = "macos")))]
            raise_x11_window();
            ctx.request_repaint();
        }
    });
}

/// The files other starts handed over since the last call.
pub fn take() -> Vec<String> {
    INBOX.lock().map(|mut i| std::mem::take(&mut *i)).unwrap_or_default()
}
