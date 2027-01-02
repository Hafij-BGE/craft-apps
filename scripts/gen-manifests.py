#!/usr/bin/env python3
"""Writes apps/<app>/Cargo.toml: the app's own dependencies plus the [patch] pins copied from
ITS upstream workspace (upstream/<x>/Cargo.toml), so every app keeps the revisions of its own
upstream and a sync of one never needs the others' pins to match.  Run after a subtree pull."""
import re, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
COMMON = '''
egui = "0.37"
eframe = { version = "0.37", default-features = false, features = ["default_fonts", "wgpu", "accesskit", "clipboard", "links", "wayland", "x11"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sha2 = "0.10"
log = "0.4"
image = { version = "0.25", default-features = false, features = ["png"] }
rfd = "0.17"
arboard = { version = "3.6", default-features = false, features = ["image-data", "wayland-data-control"] }
pollster = "0.4"
tempfile = "3"
craft-ai-core = { path = "../../crates/ai-core", optional = true }
ureq = { version = "3", default-features = false, features = ["rustls", "platform-verifier", "json", "gzip"] }
zip = { version = "3", default-features = false, features = ["deflate"] }
ttf-parser = "0.25"
wry = { version = "0.57", optional = true }

[target.'cfg(all(unix, not(target_os = "macos")))'.dependencies]
winit = { version = "0.30", default-features = false, features = ["x11"] }
zbus = { version = "5", default-features = false, features = ["async-io", "blocking-api"] }
wl-clipboard-rs = "0.9"
x11rb = { version = "0.13", features = ["xinput"] }
gtk = { version = "0.18", optional = true }
gdkx11 = { version = "0.18", optional = true }
webkit2gtk = { version = "=2.0.2", features = ["v2_38"], optional = true }
x11-dl = { version = "2.21", optional = true }

[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.62", features = ["UI_ViewManagement", "System_UserProfile"] }
clipboard-win = { version = "5.4", features = ["std"] }

[features]
default = ["{feat}", "ai", "webview"]
word = []
slide = []
sheet = []
ai = ["dep:craft-ai-core"]
webview = ["dep:wry", "dep:gtk", "dep:gdkx11", "dep:webkit2gtk", "dep:x11-dl"]

{dev}[build-dependencies]
winresource = "0.1"

[profile.dev.package."*"]
opt-level = 2

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 16
debug = 0
'''
WORD_DEV = '''# used by the tests in upstream/wordcraft/apps/wordcraft/src/prefs.rs
[dev-dependencies]
wordcraft-doc = { path = "../../upstream/wordcraft/crates/doc" }

'''
APPS = {
 "word": dict(up="wordcraft", feat="word", bin="craft-word", title="Word", deps='''
wordcraft-engine = { path = "../../upstream/wordcraft/crates/engine" }
wordcraft-ui-egui = { path = "../../upstream/wordcraft/crates/ui-egui" }
wordcraft-proof = { package = "craft-proof", git = "https://github.com/storytold/craft-libs", rev = "@CL@", version = "=0.1.0" }
deckcraft-fonts = { path = "../../upstream/deckcraft/crates/fonts" }
wordcraft-fonts = { path = "../../upstream/wordcraft/crates/fonts" }
wordcraft-control-key = { path = "../../upstream/wordcraft/crates/control-key" }
wordcraft-geom = { path = "../../upstream/wordcraft/crates/geom", features = ["image"] }
craft = { git = "https://github.com/storytold/craft-libs", rev = "@CL@", version = "=0.1.0", default-features = false, features = ["ui", "ui-app", "dialogs", "print", "settings", "window", "platform-appearance", "platform-clipboard-system"] }
'''),
 "powerpoint": dict(up="deckcraft", feat="slide", bin="craft-powerpoint", title="PowerPoint", deps='''
deckcraft-engine = { path = "../../upstream/deckcraft/crates/engine" }
deckcraft-ui-egui = { path = "../../upstream/deckcraft/crates/ui-egui" }
deckcraft-media = { path = "../../upstream/deckcraft/crates/media" }
deckcraft-fonts = { path = "../../upstream/deckcraft/crates/fonts" }
craft = { git = "https://github.com/storytold/craft-libs", rev = "@CL@", version = "=0.1.0", default-features = false, features = ["ui", "ui-app", "dialogs", "print", "settings", "window", "platform-appearance", "platform-clipboard-system"] }
cpal = { git = "https://github.com/storytold/cpal", rev = "ec472292dccc9969d9dfe407adc605b5e61f1e04", features = ["pulseaudio"] }
'''),
 "excel": dict(up="gridcraft", feat="sheet", bin="craft-excel", title="Excel", deps='''
gridcraft-engine = { path = "../../upstream/gridcraft/crates/engine" }
gridcraft-ui-egui = { path = "../../upstream/gridcraft/crates/ui-egui" }
deckcraft-fonts = { path = "../../upstream/deckcraft/crates/fonts" }
craft = { git = "https://github.com/storytold/craft-libs", rev = "@CL@", version = "=0.1.0", default-features = false, features = ["ui", "ui-app", "dialogs", "print", "settings", "window", "keymap", "platform-appearance", "platform-clipboard-system"] }
craft-print = { git = "https://github.com/storytold/craft-libs", rev = "@CL@", features = ["ui"] }
'''),
}
def patch_of(up):
    s = (ROOT/"upstream"/up/"Cargo.toml").read_text()
    m = re.search(r"^\[patch\.crates-io\]\n(.*?)(?=^\[|\Z)", s, re.S|re.M)
    lines = [l for l in m.group(1).splitlines() if l.strip() and not l.startswith("#")]
    return "\n".join(lines)
def craft_rev(up):
    s = (ROOT/"upstream"/up/"Cargo.toml").read_text()
    m = re.search(r'^craft = \{ git = "[^"]+", rev = "([0-9a-f]+)"', s, re.M) or re.search(r'^craft-update = \{ git = "[^"]+", rev = "([0-9a-f]+)"', s, re.M)
    return m.group(1)
for app, c in APPS.items():
    d = ROOT/"apps"/app; (d/"src").mkdir(parents=True, exist_ok=True)
    rev = craft_rev(c["up"])
    head = f'''[package]
name = "{c["bin"]}"
version = "1.0.0"
edition = "2024"
license = "MIT OR Apache-2.0"
publish = false
description = "{c["title"]}: ArtCraft's {c["up"].capitalize()} with Ask AI, the Craft right-click menu and shared fonts"

# A workspace of its own, with its own Cargo.lock and [patch] pins (the ones of upstream/{c["up"]}).
[workspace]

[[bin]]
name = "{c["bin"]}"
path = "src/main.rs"

[dependencies]
'''
    deps = c["deps"].replace("@CL@", rev).strip()
    toml = head + deps + "\n" + COMMON.replace("{feat}", c["feat"]).replace("{dev}", WORD_DEV if app == "word" else "") + "\n[patch.crates-io]\n" + patch_of(c["up"]) + "\n"
    (d/"Cargo.toml").write_text(toml); print("wrote", d/"Cargo.toml")
