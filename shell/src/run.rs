//! Start-up: the command line, settings, the window and the one app in it.

use crate::kind::Kind;
use crate::{Request, app, hosts, settings, update};

const USAGE: &str = "usage: {bin} [FILE...]

Opens FILE as a tab of the running window (--new-window: in a window of its own).
{name}: ArtCraft's {up}, with Ask AI, the Craft right-click menu and shared fonts.
Created by Md. Hafijur Rahman.";

pub fn run() -> std::process::ExitCode {
    log::set_logger(&LOGGER).map(|()| log::set_max_level(log_level())).ok();
    let mut request = Request::default();
    let mut new_window = false;
    let usage = USAGE.replace("{bin}", crate::BIN).replace("{name}", Kind::THIS.app_name()).replace("{up}", crate::UPSTREAM);
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{usage}");
                return std::process::ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("{} {}", crate::BIN, update::installed_version());
                return std::process::ExitCode::SUCCESS;
            }
            "%F" | "%f" | "%U" | "%u" => {}
            "--new" | "--new-window" => new_window = true,
            a if a.starts_with("--") => {
                eprintln!("{}: unknown option {a}\n\n{usage}", crate::BIN);
                return std::process::ExitCode::from(2);
            }
            a => request.files.push(absolute(a)),
        }
    }
    let settings = settings::Settings::load();
    // With tabs on, a file started while the app runs opens as a tab of that window.
    let single = settings.doc_tabs && !new_window;
    if single && crate::instance::forward(&request.files) {
        return std::process::ExitCode::SUCCESS;
    }
    hosts::init_once();
    if let Some(shared) = settings::shared_path() {
        let id = Kind::THIS.counter_id();
        let version = crate::whatsnew::current_version();
        crate::counter::start(id, version, shared.with_file_name(format!("device-count-{id}.json")), || settings::Settings::load().count_device);
    }

    let viewport = egui::ViewportBuilder::default()
        .with_title(Kind::THIS.app_name())
        .with_app_id(crate::BIN)
        .with_inner_size([1440.0, 920.0])
        .with_min_inner_size([760.0, 480.0])
        .with_drag_and_drop(true)
        .with_decorations(settings.title_bar == settings::TitleBar::System)
        .with_icon(settings.logo.icon_data());
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(unused_mut))]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    // Winit has no file drag-and-drop on Wayland, so run through XWayland when it's there.
    #[cfg(all(unix, not(target_os = "macos")))]
    if std::env::var_os("DISPLAY").is_some() && std::env::var_os("CRAFT_SUITE_WAYLAND").is_none() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            b.with_x11();
        }));
    }
    let result = eframe::run_native(
        Kind::THIS.app_name(),
        options,
        Box::new(move |cc| {
            #[cfg(feature = "word")]
            hosts::word_install_runtime(&cc.egui_ctx);
            #[cfg(all(feature = "sheet", not(feature = "word")))]
            hosts::grid_install_runtime(&cc.egui_ctx);
            #[cfg(feature = "slide")]
            if let Some(window) = cc.winit_window() {
                let window = window.clone();
                hosts::set_suite_window(Box::new(move || window.available_monitors().collect::<std::collections::BTreeSet<_>>().len()));
            }
            if single {
                crate::instance::serve(&cc.egui_ctx);
            }
            Ok(Box::new(app::SuiteApp::new(&cc.egui_ctx, settings, request)))
        }),
    );
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", crate::BIN);
            std::process::ExitCode::FAILURE
        }
    }
}

fn absolute(path: &str) -> String {
    let p = std::path::Path::new(path);
    if p.is_absolute() {
        return path.to_string();
    }
    std::env::current_dir().map(|d| d.join(p).to_string_lossy().to_string()).unwrap_or_else(|_| path.to_string())
}

/// Records go to standard error; `RUST_LOG=debug|info|warn|error|off` picks the level (warn).
struct Logger;
static LOGGER: Logger = Logger;

fn log_level() -> log::LevelFilter {
    match std::env::var("RUST_LOG").unwrap_or_default().to_ascii_lowercase().as_str() {
        "off" => log::LevelFilter::Off,
        "error" => log::LevelFilter::Error,
        "info" => log::LevelFilter::Info,
        "debug" => log::LevelFilter::Debug,
        "trace" => log::LevelFilter::Trace,
        _ => log::LevelFilter::Warn,
    }
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }
    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            // Never panics on a closed standard error, unlike `eprintln!`.
            let _ = std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("[{} {}] {}\n", record.level(), record.target(), record.args()));
        }
    }
    fn flush(&self) {}
}
