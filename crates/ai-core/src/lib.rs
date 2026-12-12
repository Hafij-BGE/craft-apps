//! Ask AI without any user interface: providers (channels), keys in the system keyring, the one
//! `ai.json` config, request routing, the data analyser's statistics and Piper read-aloud.
//!
//! Shared by the Craft apps (Word, Slide, Spreadsheet). It has no egui in it, so each app can be
//! built with its own egui revision. Files, keys and the Web tab's sign-in folder
//! (`~/.local/share/craft-suite/webai`) sit under the same `craft-suite` names for every app.
pub mod channels;
pub mod client;
pub mod keys;
pub mod paths;
#[cfg(all(unix, not(target_os = "macos")))]
pub mod read_aloud;
pub mod router;
pub mod stats;
