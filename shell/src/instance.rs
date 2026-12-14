//! One window per app: starting the app with a file while it is already running hands the file to
//! the running window, which opens it in a new tab (when tabs are on). `--new-window` skips this.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::Duration;

static INBOX: Mutex<Vec<String>> = Mutex::new(Vec::new());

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
            ctx.request_repaint();
        }
    });
}

/// The files other starts handed over since the last call.
pub fn take() -> Vec<String> {
    INBOX.lock().map(|mut i| std::mem::take(&mut *i)).unwrap_or_default()
}
