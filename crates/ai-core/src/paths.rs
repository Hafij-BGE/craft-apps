//! Where the AI files live: one folder for every craft app, so one key, one config and one web
//! sign-in serve Word, Slide and Spreadsheet alike.

/// `CRAFT_SUITE_NO_PREFS` (tests, trying things out) neither reads nor writes any settings.
pub fn no_prefs() -> bool {
    std::env::var_os("CRAFT_SUITE_NO_PREFS").is_some()
}

pub fn config_dir() -> Option<std::path::PathBuf> {
    // Windows: %APPDATA% (C:\Users\<you>\AppData\Roaming).
    if cfg!(windows) {
        return std::env::var_os("APPDATA").filter(|d| !d.is_empty()).map(std::path::PathBuf::from);
    }
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
}
