//! The font source: a private GitHub repository the owner keeps their own fonts in, read with
//! a token the user types once (kept in the system keyring or a private file like the AI keys,
//! never in the program, the settings or the repository).
//!
//! The repository holds `fonts/` (the files) and `index.json` (`families`: family -> files).
//! A missing font is fetched from it first; "Install all" copies every file to this user's font
//! folder.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The secret's name in the keyring entry shared with the AI keys.
pub const KEY_NAME: &str = "font-source";
/// What the user must accept before the source is used.
pub const NOTICE: &str = "This font source holds Microsoft Windows and Office fonts (such as Arial, Times New Roman, Calibri and Georgia). They are protected by copyright and licensed only to people who own Windows or Office. Use them from here only if you have the right to, and on your own responsibility: the people who made this app are not responsible for how you use them or where you put them. Do not pass them on to anyone else.";

/// The default repository: the owner's own.
pub const DEFAULT_REPO: &str = "Hafij-BGE/windows-fonts";

/// The token scrambled at build time (`scripts/seal-font-token.py`), as hex, from the build
/// environment `CRAFT_FONT_SOURCE_SEALED`. This only hides it from a glance: anyone with the
/// program can recover it, so it must be a read-only token for this one repository.
const SEALED: Option<&str> = option_env!("CRAFT_FONT_SOURCE_SEALED");
const SCRAMBLE: &[u8] = b"craft-apps/font-source/v1";

fn scramble(data: &[u8]) -> Vec<u8> {
    data.iter().enumerate().map(|(i, b)| b ^ SCRAMBLE[i % SCRAMBLE.len()] ^ (i as u8).wrapping_mul(31)).collect()
}

/// The token built into this program, if the build had one.
pub fn built_in_token() -> Option<String> {
    let hex = SEALED?.trim();
    if hex.is_empty() || hex.len() % 2 != 0 {
        return None;
    }
    let bytes: Option<Vec<u8>> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect();
    String::from_utf8(scramble(&bytes?)).ok().filter(|t| !t.trim().is_empty())
}

#[derive(Clone)]
pub struct Source {
    pub repo: String,
    pub token: String,
}

impl Source {
    /// A usable source: a repository like `owner/name` and a token.
    pub fn new(repo: &str, token: &str) -> Option<Source> {
        let repo = repo.trim();
        let token = token.trim();
        let ok = repo.split('/').count() == 2
            && repo.split('/').all(|p| !p.is_empty() && p.len() <= 100 && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
        (ok && !token.is_empty()).then(|| Source { repo: repo.to_string(), token: token.to_string() })
    }

    fn get(&self, path: &str, raw: bool, limit: u64) -> Result<Vec<u8>, String> {
        let url = format!("https://api.github.com/repos/{}/contents/{}", self.repo, path);
        let accept = if raw { "application/vnd.github.raw+json" } else { "application/vnd.github+json" };
        let mut resp = crate::fontbar::agent()
            .get(&url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .header("Accept", accept)
            .header("X-GitHub-Api-Version", "2022-11-28")
            .call()
            .map_err(|e| format!("Couldn't reach the font source: {e}"))?;
        match resp.status().as_u16() {
            200 => resp.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string()),
            401 | 403 => Err("The font source refused the token. Check it in Office settings.".into()),
            404 => Err("The font source or the file wasn't found. Check the repository name and that the token can read it.".into()),
            s => Err(format!("The font source answered {s}.")),
        }
    }

    /// The source's index: which files hold which (family, style).
    fn index(&self) -> Result<Index, String> {
        let bytes = self.get("index.json", true, 8 << 20)?;
        let v: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| format!("The font index is unreadable: {e}"))?;
        let mut idx = Index::default();
        if let Some(fams) = v.get("families").and_then(|f| f.as_object()) {
            for (family, list) in fams {
                for e in list.as_array().into_iter().flatten() {
                    let (Some(file), style) = (e.get("file").and_then(|f| f.as_str()), e.get("style").and_then(|f| f.as_str()).unwrap_or("Regular")) else {
                        continue;
                    };
                    idx.faces.entry(file.to_string()).or_default().push((family.clone(), style.to_string()));
                }
            }
        }
        Ok(idx)
    }

    /// Downloads the files of `family` that this computer lacks into a new private folder, as single
    /// font files (no zip). `Ok(None)`: the source has none to add (it isn't there, or it is all installed).
    pub fn fetch_family(&self, family: &str) -> Result<Option<PathBuf>, String> {
        let idx = self.index()?;
        let have = installed_faces();
        let want = family.trim().to_lowercase();
        let mut files: Vec<&String> = idx
            .faces
            .iter()
            .filter(|(_, faces)| faces.iter().any(|(f, _)| f.to_lowercase() == want))
            .filter(|(_, faces)| !all_installed(faces, &have))
            .map(|(file, _)| file)
            .collect();
        files.sort();
        if files.is_empty() {
            return Ok(None);
        }
        let dir = crate::fontbar::private_temp_dir("craft-apps-fontsrc")?;
        for f in files {
            let bytes = self.get(&format!("fonts/{}", safe_name(f)?), true, 100 << 20)?;
            std::fs::write(dir.join(f), bytes).map_err(|e| e.to_string())?;
        }
        Ok(Some(dir))
    }

    /// Every font of the source this computer lacks, into this user's font folder, as single files.
    /// A font already installed anywhere (system, user, this folder) is left alone: no copies.
    /// Returns how many files were added.
    pub fn fetch_all(&self, progress: &Arc<Mutex<Progress>>) -> Result<usize, String> {
        let idx = self.index()?;
        let have = installed_faces();
        let dest = crate::craft_fonts::install::user_font_dir().ok_or("No font folder was found for this user.")?;
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        let mut names: Vec<&String> = idx.faces.iter().filter(|(file, faces)| !all_installed(faces, &have) && !dest.join(file).exists()).map(|(f, _)| f).collect();
        names.sort();
        if let Ok(mut p) = progress.lock() {
            p.total = names.len();
        }
        let mut new = 0;
        for (i, n) in names.iter().enumerate() {
            let name = safe_name(n)?;
            let bytes = self.get(&format!("fonts/{name}"), true, 100 << 20)?;
            std::fs::write(dest.join(&name), bytes).map_err(|e| e.to_string())?;
            new += 1;
            if let Ok(mut p) = progress.lock() {
                p.done = i + 1;
            }
        }
        #[cfg(unix)]
        if new > 0 {
            let _ = std::process::Command::new("fc-cache").arg("-f").arg(&dest).status();
        }
        Ok(new)
    }
}

/// file -> the (family, style) faces in it.
#[derive(Default)]
struct Index {
    faces: std::collections::HashMap<String, Vec<(String, String)>>,
}

/// A style compared loosely: "Regular" and "Normal" are the same, case ignored.
fn style_key(style: &str) -> String {
    let s = style.trim().to_lowercase();
    if s == "regular" || s == "normal" || s == "book" { String::new() } else { s }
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

/// Every face in a file is already installed.
fn all_installed(faces: &[(String, String)], have: &std::collections::HashSet<(String, String)>) -> bool {
    !faces.is_empty() && faces.iter().all(|(f, st)| have.contains(&(f.to_lowercase(), style_key(st))))
}

/// A file name from the source: no folders, no dots-only names.
fn safe_name(n: &str) -> Result<String, String> {
    if n.is_empty() || n.contains('/') || n.contains('\\') || n.starts_with('.') || n.len() > 200 {
        return Err(format!("The font source lists an odd file name: {n}"));
    }
    Ok(n.to_string())
}

/// The state of "Install all fonts".
#[derive(Default)]
pub struct Progress {
    pub running: bool,
    pub done: usize,
    pub total: usize,
    /// The last outcome, in words, and whether it worked.
    pub result: Option<(String, bool)>,
}

/// Starts "Install all" in the background.
pub fn start_install_all(src: Source, progress: Arc<Mutex<Progress>>) {
    if let Ok(mut p) = progress.lock() {
        if p.running {
            return;
        }
        *p = Progress { running: true, ..Default::default() };
    }
    std::thread::spawn(move || {
        let r = src.fetch_all(&progress);
        if let Ok(mut p) = progress.lock() {
            p.running = false;
            p.result = Some(match r {
                Ok(0) => ("Nothing to add: every font from the source is already installed.".into(), true),
                Ok(n) => (format!("Installed {n} font files. Apps pick them up the next time they start."), true),
                Err(e) => (e, false),
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_needs_a_repository_and_a_token() {
        assert!(Source::new("Hafij-BGE/windows-fonts", "t").is_some());
        assert!(Source::new("Hafij-BGE/windows-fonts", " ").is_none());
        assert!(Source::new("windows-fonts", "t").is_none());
        assert!(Source::new("a/b/c", "t").is_none());
        assert!(Source::new("a/../b?x=1", "t").is_none());
    }

    #[test]
    fn an_installed_face_is_not_fetched_again() {
        let mut have = std::collections::HashSet::new();
        have.insert(("arial".to_string(), String::new()));
        have.insert(("arial".to_string(), "bold".to_string()));
        assert!(all_installed(&[("Arial".into(), "Regular".into())], &have));
        assert!(all_installed(&[("Arial".into(), "Normal".into()), ("ARIAL".into(), "Bold".into())], &have));
        assert!(!all_installed(&[("Arial".into(), "Italic".into())], &have));
        assert!(!all_installed(&[("Georgia".into(), "Regular".into())], &have));
        assert!(!all_installed(&[], &have));
    }

    #[test]
    fn scrambling_round_trips() {
        let token = "github_pat_example";
        let hidden = scramble(token.as_bytes());
        assert_ne!(hidden, token.as_bytes());
        assert_eq!(scramble(&hidden), token.as_bytes());
    }

    #[test]
    fn file_names_from_the_source_cannot_leave_the_font_folder() {
        assert!(safe_name("arial.ttf").is_ok());
        assert!(safe_name("../x.ttf").is_err());
        assert!(safe_name("a/b.ttf").is_err());
        assert!(safe_name(".hidden").is_err());
    }
}
