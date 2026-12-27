//! New versions: the once-a-day check, and the pop-up that offers one (src/release.rs finds and
//! installs it). Windows, Flatpak and rpm builds get a button to the release page instead.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};

use crate::app::SuiteApp;
use crate::kind::Kind;
use crate::release::{self, Release, Source};

const ACCENT: Color32 = Color32::from_rgb(59, 91, 219);

/// This build's version: from the VERSION file next to a Windows build, else the one built in.
pub fn installed_version() -> String {
    let built = include_str!("../../VERSION").trim().to_string();
    if !cfg!(windows) {
        return built;
    }
    std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("VERSION")).ok()).map_or(built, |s| s.trim().to_string())
}

fn source() -> Option<Source> {
    let id = Kind::THIS.counter_id();
    Some(Source {
        repo: "Hafij-BGE/craft-apps",
        tag: "v",
        package: match Kind::THIS {
            Kind::Word => "craft-word",
            Kind::Deck => "craft-powerpoint",
            _ => "craft-excel",
        },
        version: installed_version(),
        state: crate::settings::config_dir()?.join("craft-apps").join(format!("update-{id}.json")),
    })
}

enum Event {
    Found(Option<Release>),
    /// "Check now" was pressed.
    Asked(Result<Option<Release>, String>),
    Installed(Result<(), String>),
}

#[derive(Default)]
pub struct Updater {
    pending: Option<Receiver<Event>>,
    release: Option<Release>,
    busy: bool,
    done: bool,
    /// What the last press on a button came to.
    note: String,
}

impl Updater {
    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Event + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
    }

    /// The check at start, once a day.
    pub fn daily(&mut self, ctx: &egui::Context) {
        if let Some(source) = source() {
            self.run(ctx, move || Event::Found(source.daily()));
        }
    }

    fn poll(&mut self) {
        let event = match self.pending.as_ref().map(Receiver::try_recv) {
            Some(Ok(event)) => event,
            Some(Err(TryRecvError::Disconnected)) => {
                self.pending = None;
                self.busy = false;
                return;
            }
            _ => return,
        };
        self.pending = None;
        match event {
            Event::Found(found) => self.release = found,
            Event::Asked(Ok(found)) => {
                self.note = if found.is_none() { format!("{} is up to date", Kind::THIS.app_name()) } else { String::new() };
                self.release = found;
            }
            Event::Asked(Err(e)) => self.note = format!("Could not check for a new version: {e}"),
            Event::Installed(result) => {
                self.busy = false;
                self.done = result.is_ok();
                self.note = result.err().unwrap_or_default();
            }
        }
    }

    /// "Check now" in Settings, and its answer.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.poll();
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(self.pending.is_none(), egui::Button::new("Check now")).clicked()
                && let Some(source) = source()
            {
                self.note = String::new();
                self.run(ui.ctx(), move || Event::Asked(source.check()));
            }
            if self.pending.is_some() {
                ui.spinner();
            }
            ui.label(&self.note);
        });
    }
}

impl SuiteApp {
    /// The pop-up for a new version. It comes after What's new.
    pub(crate) fn update_window(&mut self, ctx: &egui::Context) {
        self.updater.poll();
        if self.whatsnew_open {
            return;
        }
        let Some(release) = self.updater.release.clone() else {
            return;
        };
        let (name, busy, done) = (Kind::THIS.app_name(), self.updater.busy, self.updater.done);
        let pal = crate::tabbar::palette(crate::tabbar::is_dark(self, ctx));
        let mut close = !busy && ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let (mut go, mut skip) = (false, false);
        let frame = egui::Frame::window(&ctx.global_style())
            .fill(pal.page)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(18)
            .inner_margin(26)
            .shadow(egui::Shadow { offset: [0, 10], blur: 36, spread: 0, color: Color32::from_black_alpha(80) });
        egui::Window::new("new_version").title_bar(false).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).frame(frame).show(ctx, |ui| {
            ui.set_width(440.0);
            let state = if done { "installed" } else { "available" };
            ui.label(RichText::new(format!("{name} {} is {state}", release.version)).size(21.0).strong());
            ui.label(RichText::new(if done { "Close and open the app again to use it.".to_string() } else { format!("You have {}.", installed_version()) }).weak());
            ui.add_space(10.0);
            if !done {
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 260.0).clamp(80.0, 320.0)).auto_shrink([false, true]).show(ui, |ui| {
                    for note in &release.notes {
                        ui.label(format!("•  {note}"));
                        ui.add_space(3.0);
                    }
                });
            }
            if !self.updater.note.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, &self.updater.note);
            }
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(egui::vec2(440.0, 38.0), Layout::right_to_left(Align::Center), |ui| {
                if busy {
                    ui.label("Downloading and installing…");
                    ui.spinner();
                    return;
                }
                let text = match (done, release.installable()) {
                    (true, _) => "OK",
                    (_, true) => "Update",
                    _ => "Open download page",
                };
                let main = egui::Button::new(RichText::new(text).color(Color32::WHITE).size(15.0).strong()).fill(ACCENT).corner_radius(10).min_size(egui::vec2(110.0, 38.0));
                go = ui.add(main).clicked();
                if !done {
                    close |= ui.button("Later").clicked();
                    skip = ui.button("Skip this version").clicked();
                }
            });
        });
        if go && done {
            close = true;
        } else if go && release.installable() {
            self.updater.busy = true;
            self.updater.note.clear();
            self.updater.run(ctx, move || Event::Installed(release::install(&release)));
        } else if go {
            crate::system::open(&release.page);
            close = true;
        } else if skip {
            if let Some(source) = source() {
                source.skip(&release.version);
            }
            close = true;
        }
        if close {
            self.updater = Updater::default();
        }
    }
}
