//! Extra fonts from a zip file or a link, for fonts the apps don't bring (for example Microsoft's,
//! which the developer hands out himself). The app holds no fonts and no access to any.
//!
//! A link (a Google Drive share link or any direct https link to a zip) is downloaded, a zip file
//! is read, and every font file in it goes into this user's font folder, shared by all the apps.
//! A font that is already installed anywhere is left alone: no copies.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// What the user must accept before importing.
pub const NOTICE: &str = "Fonts from a link or zip file may be protected by copyright (Microsoft's Windows and Office fonts are). Import only fonts you have the right to use, and do it on your own responsibility: the people who made this app are not responsible for the fonts you import or where you put them. Do not pass them on to anyone else.";

/// A zip bigger than this is refused.
const MAX_ZIP: u64 = 2 << 30;
/// A single font file bigger than this is skipped.
const MAX_FONT: u64 = 100 << 20;

/// The state of an import, shared with the window.
#[derive(Default)]
pub struct Progress {
    pub running: bool,
    pub step: String,
    pub done: usize,
    pub total: usize,
    /// The last outcome, in words, and whether it worked.
    pub result: Option<(String, bool)>,
}

pub enum Input {
    Link(String),
    Zip(PathBuf),
}

/// The download address of a link: a Google Drive share link becomes its direct download; another
/// https link is used as it is.
pub fn direct_url(link: &str) -> Result<String, String> {
    let link = link.trim();
    if !link.starts_with("https://") {
        return Err("The link must start with https://".into());
    }
    if link.contains("drive.google.com/drive/folders") {
        return Err("That is a folder link. Share the zip file itself and use its link.".into());
    }
    if link.contains("drive.google.com") || link.contains("docs.google.com") {
        let id = drive_id(link).ok_or("I couldn't find the file in that Google Drive link.")?;
        return Ok(format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t"));
    }
    Ok(link.to_string())
}

/// The file id of a Google Drive link (`/d/<id>/…` or `id=<id>`).
fn drive_id(link: &str) -> Option<String> {
    let id = if let Some(rest) = link.split("/d/").nth(1) {
        rest.split(['/', '?', '&', '#']).next()?
    } else {
        link.split(['?', '&']).find_map(|p| p.strip_prefix("id="))?
    };
    (!id.is_empty() && id.len() < 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))).then(|| id.to_string())
}

/// A folder on disk (not the RAM-backed temp folder) for the downloaded zip.
fn cache_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")));
    base.unwrap_or_else(std::env::temp_dir).join("craft-apps")
}

fn set(progress: &Arc<Mutex<Progress>>, f: impl FnOnce(&mut Progress)) {
    if let Ok(mut p) = progress.lock() {
        f(&mut p);
    }
}

/// Starts an import in the background.
pub fn start(input: Input, progress: Arc<Mutex<Progress>>) {
    {
        let Ok(mut p) = progress.lock() else { return };
        if p.running {
            return;
        }
        *p = Progress { running: true, ..Default::default() };
    }
    std::thread::spawn(move || {
        let r = run(input, &progress);
        set(&progress, |p| {
            p.running = false;
            p.result = Some(match r {
                Ok((0, 0)) => ("That zip has no font files.".into(), false),
                Ok((0, skipped)) => (format!("Nothing to add: all {skipped} fonts in it are already installed."), true),
                Ok((added, 0)) => (format!("Added {added} font files. Apps pick them up the next time they start."), true),
                Ok((added, skipped)) => (format!("Added {added} font files; {skipped} were already installed. Apps pick them up the next time they start."), true),
                Err(e) => (e, false),
            });
        });
    });
}

fn run(input: Input, progress: &Arc<Mutex<Progress>>) -> Result<(usize, usize), String> {
    match input {
        Input::Zip(path) => import_zip(&path, &user_font_dir()?, progress),
        Input::Link(link) => {
            let url = direct_url(&link)?;
            let dir = cache_dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let file = dir.join("fonts-import.zip");
            set(progress, |p| p.step = "Downloading…".into());
            let r = download(&url, &file).and_then(|()| import_zip(&file, &user_font_dir()?, progress));
            let _ = std::fs::remove_file(&file);
            r
        }
    }
}

fn user_font_dir() -> Result<PathBuf, String> {
    crate::craft_fonts::install::user_font_dir().ok_or_else(|| "No font folder was found for this user.".to_string())
}

fn download(url: &str, file: &Path) -> Result<(), String> {
    let mut resp = crate::fontbar::agent().get(url).call().map_err(|e| format!("Couldn't reach the link: {e}"))?;
    if resp.status().as_u16() != 200 {
        return Err(format!("The link answered {}. Check that it is shared with anyone who has the link.", resp.status()));
    }
    let mut reader = resp.body_mut().with_config().limit(MAX_ZIP).reader();
    let mut out = std::fs::File::create(file).map_err(|e| e.to_string())?;
    std::io::copy(&mut reader, &mut out).map_err(|e| format!("The download stopped: {e}"))?;
    let mut head = [0u8; 2];
    std::fs::File::open(file).and_then(|mut f| f.read_exact(&mut head)).map_err(|e| e.to_string())?;
    if &head != b"PK" {
        return Err("That link is not a zip file (a Google page came back). Share the zip with anyone who has the link.".into());
    }
    Ok(())
}

/// Copies every font of the zip that isn't installed yet into this user's font folder.
/// Returns (added, already installed).
fn import_zip(path: &Path, dest: &Path, progress: &Arc<Mutex<Progress>>) -> Result<(usize, usize), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Couldn't open the zip: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| "That is not a readable zip file.".to_string())?;
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let have = installed_faces();
    set(progress, |p| {
        p.step = "Installing…".into();
        p.total = zip.len();
    });
    let (mut added, mut skipped) = (0, 0);
    for i in 0..zip.len().min(20_000) {
        set(progress, |p| p.done = i + 1);
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        // Only the file's own name: nothing in the zip can pick another folder.
        let Some(name) = Path::new(entry.name()).file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        let lower = name.to_lowercase();
        if !entry.is_file() || name.starts_with('.') || ![".ttf", ".otf", ".ttc", ".otc"].iter().any(|e| lower.ends_with(e)) || entry.size() > MAX_FONT {
            continue;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let target = dest.join(&name);
        if target.exists() || all_installed(&faces_of(&bytes), &have) {
            skipped += 1;
            continue;
        }
        std::fs::write(&target, bytes).map_err(|e| e.to_string())?;
        added += 1;
    }
    #[cfg(unix)]
    if added > 0 {
        let _ = std::process::Command::new("fc-cache").arg("-f").arg(dest).status();
    }
    Ok((added, skipped))
}

/// A style compared loosely: "Regular" and "Normal" are the same, case ignored.
fn style_key(style: &str) -> String {
    let s = style.trim().to_lowercase();
    if s == "regular" || s == "normal" || s == "book" { String::new() } else { s }
}

/// The (family, style) faces in font data, from its name table.
fn faces_of(data: &[u8]) -> Vec<(String, String)> {
    use ttf_parser::name_id;
    let count = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    let mut faces = Vec::new();
    for index in 0..count {
        let Ok(face) = ttf_parser::Face::parse(data, index) else { continue };
        let get = |ids: [u16; 2]| ids.iter().find_map(|id| face.names().into_iter().find(|n| n.name_id == *id && n.is_unicode()).and_then(|n| n.to_string()));
        if let Some(family) = get([name_id::TYPOGRAPHIC_FAMILY, name_id::FAMILY]) {
            faces.push((family, get([name_id::TYPOGRAPHIC_SUBFAMILY, name_id::SUBFAMILY]).unwrap_or_else(|| "Regular".into())));
        }
    }
    faces
}

/// Every (family, style) installed on this computer, from fontconfig (`fc-list`); empty where there is none.
fn installed_faces() -> std::collections::HashSet<(String, String)> {
    let mut set = std::collections::HashSet::new();
    #[cfg(unix)]
    if let Ok(out) = std::process::Command::new("fc-list").args(["--format", "%{family}|%{style}\n"]).output() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let Some((fams, styles)) = line.split_once('|') else { continue };
            for f in fams.split(',') {
                for st in styles.split(',') {
                    set.insert((f.trim().to_lowercase(), style_key(st)));
                }
            }
        }
    }
    set
}

/// Every face is already installed.
fn all_installed(faces: &[(String, String)], have: &std::collections::HashSet<(String, String)>) -> bool {
    !faces.is_empty() && faces.iter().all(|(f, st)| have.contains(&(f.to_lowercase(), style_key(st))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By hand: CRAFT_TEST_FONT_ZIP=/path/fonts.zip CRAFT_TEST_FONT_DEST=/empty/folder cargo test import_a_real_zip -- --ignored --nocapture
    #[test]
    #[ignore]
    fn import_a_real_zip() {
        let zip = std::env::var("CRAFT_TEST_FONT_ZIP").expect("CRAFT_TEST_FONT_ZIP");
        let dest = PathBuf::from(std::env::var("CRAFT_TEST_FONT_DEST").expect("CRAFT_TEST_FONT_DEST"));
        let progress = Arc::new(Mutex::new(Progress::default()));
        let (added, skipped) = import_zip(Path::new(&zip), &dest, &progress).unwrap();
        println!("added {added}, skipped (already installed) {skipped}");
        let again = import_zip(Path::new(&zip), &dest, &progress).unwrap();
        println!("second run: added {}, skipped {}", again.0, again.1);
        assert_eq!(again.0, 0, "a second import adds nothing");
    }

    #[test]
    fn a_drive_link_becomes_a_direct_download() {
        let u = direct_url("https://drive.google.com/file/d/1AbC_dEf-9/view?usp=sharing").unwrap();
        assert_eq!(u, "https://drive.usercontent.google.com/download?id=1AbC_dEf-9&export=download&confirm=t");
        assert!(direct_url("https://drive.google.com/open?id=1AbC_dEf-9").unwrap().contains("id=1AbC_dEf-9&"));
        assert!(direct_url("https://drive.google.com/drive/folders/xyz").is_err());
        assert!(direct_url("http://example.com/a.zip").is_err());
        assert_eq!(direct_url("https://example.com/fonts.zip").unwrap(), "https://example.com/fonts.zip");
    }

    #[test]
    fn an_installed_face_is_not_added_again() {
        let mut have = std::collections::HashSet::new();
        have.insert(("arial".to_string(), String::new()));
        have.insert(("arial".to_string(), "bold".to_string()));
        assert!(all_installed(&[("Arial".into(), "Regular".into())], &have));
        assert!(all_installed(&[("Arial".into(), "Normal".into()), ("ARIAL".into(), "Bold".into())], &have));
        assert!(!all_installed(&[("Arial".into(), "Italic".into())], &have));
        assert!(!all_installed(&[("Georgia".into(), "Regular".into())], &have));
        assert!(!all_installed(&[], &have));
    }
}
