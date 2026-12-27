//! PowerPoint: ArtCraft's deckcraft with Ask AI, the Craft right-click menu and shared fonts.
//! Part of craft-apps; the code in `shell/` is shared by Word, PowerPoint and Excel.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "ai")]
#[path = "../../../shell/src/ai/mod.rs"]
mod ai;
#[path = "../../../shell/src/app.rs"]
mod app;
#[path = "../../../shell/src/counter.rs"]
mod counter;
#[path = "../../../shell/src/ctxmenu.rs"]
mod ctxmenu;
#[path = "../../../shell/src/doctabs.rs"]
mod doctabs;
#[path = "../../../shell/src/fontbar.rs"]
mod fontbar;
#[path = "../../../shell/src/fontimport.rs"]
mod fontimport;
#[path = "../../../shell/src/instance.rs"]
mod instance;
#[path = "../../../shell/src/whatsnew.rs"]
mod whatsnew;
#[path = "../../../shell/src/hosts.rs"]
mod hosts;
#[path = "../../../shell/src/kind.rs"]
mod kind;
#[path = "../../../shell/src/logo.rs"]
mod logo;
#[path = "../../../shell/src/look.rs"]
mod look;
#[path = "../../../shell/src/pages.rs"]
mod pages;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "../../../shell/src/pinch.rs"]
mod pinch;
#[path = "../../../shell/src/run.rs"]
mod run;
#[path = "../../../shell/src/settings.rs"]
mod settings;
#[path = "../../../shell/src/shot.rs"]
mod shot;
#[path = "../../../shell/src/system.rs"]
mod system;
#[path = "../../../shell/src/tabbar.rs"]
mod tabbar;
#[path = "../../../shell/src/uifont.rs"]
mod uifont;
#[path = "../../../shell/src/release.rs"]
mod release;
#[path = "../../../shell/src/update.rs"]
mod update;
#[cfg(feature = "webview")]
#[path = "../../../shell/src/webview/mod.rs"]
mod webview;

#[allow(dead_code)]
#[path = "../../../upstream/deckcraft/apps/deckcraft/src"]
mod deck_src {
    pub mod audio;
}
use deck_src::audio as deck_audio;

pub use deckcraft_fonts as craft_fonts;

/// The folder of this app's settings, and the program's own name.
pub const APP_DIR: &str = "craft-powerpoint";
pub const BIN: &str = "craft-powerpoint";
pub const UPSTREAM: &str = "deckcraft";
pub const CREATOR: &str = "Md. Hafijur Rahman";
pub const SOURCE: &str = "ArtCraft";

/// What the command line asked for.
#[derive(Debug, Default)]
pub struct Request {
    pub files: Vec<String>,
}

fn main() -> std::process::ExitCode {
    run::run()
}
