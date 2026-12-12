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

    /// Files of `family` (case ignored), as (file name, collection index not needed here).
    fn files_of(&self, family: &str) -> Result<Vec<String>, String> {
        let bytes = self.get("index.json", true, 8 << 20)?;
        let v: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| format!("The font index is unreadable: {e}"))?;
        let want = family.trim().to_lowercase();
        let mut files: Vec<String> = Vec::new();
        if let Some(fams) = v.get("families").and_then(|f| f.as_object()) {
            for (name, list) in fams {
                if name.to_lowercase() == want
                    && let Some(list) = list.as_array()
                {
                    for e in list {
                        if let Some(f) = e.get("file").and_then(|f| f.as_str())
                            && !files.iter().any(|x| x == f)
                        {
                            files.push(f.to_string());
                        }
                    }
                }
            }
        }
        Ok(files)
    }

    /// Downloads `family` from the source into a new private folder. `Ok(None)`: it isn't there.
    pub fn fetch_family(&self, family: &str) -> Result<Option<PathBuf>, String> {
        let files = self.files_of(family)?;
        if files.is_empty() {
            return Ok(None);
        }
        let dir = crate::fontbar::private_temp_dir("craft-apps-fontsrc")?;
        for f in files {
            let bytes = self.get(&format!("fonts/{}", safe_name(&f)?), true, 100 << 20)?;
            std::fs::write(dir.join(&f), bytes).map_err(|e| e.to_string())?;
        }
        Ok(Some(dir))
    }

    /// Every font in the source, into this user's font folder. Returns how many were new.
    pub fn fetch_all(&self, progress: &Arc<Mutex<Progress>>) -> Result<usize, String> {
        let list = self.get("fonts", false, 8 << 20)?;
        let v: serde_json::Value = serde_json::from_slice(&list).map_err(|e| e.to_string())?;
        let names: Vec<String> = v.as_array().map(|a| a.iter().filter_map(|e| e.get("name").and_then(|n| n.as_str()).map(String::from)).collect()).unwrap_or_default();
        let dest = crate::craft_fonts::install::user_font_dir().ok_or("No font folder was found for this user.")?;
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        if let Ok(mut p) = progress.lock() {
            p.total = names.len();
        }
        let mut new = 0;
        for (i, n) in names.iter().enumerate() {
            let name = safe_name(n)?;
            let target = dest.join(&name);
            if !target.exists() {
                let bytes = self.get(&format!("fonts/{name}"), true, 100 << 20)?;
                std::fs::write(&target, bytes).map_err(|e| e.to_string())?;
                new += 1;
            }
            if let Ok(mut p) = progress.lock() {
                p.done = i + 1;
            }
        }
        #[cfg(unix)]
        let _ = std::process::Command::new("fc-cache").arg("-f").arg(&dest).status();
        Ok(new)
    }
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
                Ok(0) => ("Every font from the source is already installed.".into(), true),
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
