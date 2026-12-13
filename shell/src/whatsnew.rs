//! "What's new": a card shown once after an update, with this version's changelog and the two
//! before it. The text is CHANGELOG.md, built into the app.

use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, text::LayoutJob};

use crate::app::SuiteApp;

const CHANGELOG: &str = include_str!("../../CHANGELOG.md");
const ACCENT: Color32 = Color32::from_rgb(59, 91, 219);

/// One version's notes: its number and its bullet lines.
pub struct Entry {
    pub version: String,
    pub lines: Vec<String>,
}

/// The changelog's entries, newest first (`## <version>` headings, `- ` bullets).
pub fn entries() -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in CHANGELOG.lines() {
        if let Some(v) = line.strip_prefix("## ") {
            out.push(Entry { version: v.trim().to_string(), lines: Vec::new() });
        } else if let (Some(text), Some(e)) = (line.trim_start().strip_prefix("- "), out.last_mut()) {
            e.lines.push(text.trim().to_string());
        }
    }
    out
}

/// This build's version number ("1.2"), without any "(development build)" note.
pub fn current_version() -> String {
    crate::update::installed_version().split_whitespace().next().unwrap_or_default().to_string()
}

/// A bullet line as one wrapping label: `**bold**` parts in the accent colour.
fn bullet(ui: &mut egui::Ui, text: &str) {
    let normal = ui.visuals().text_color();
    let font = FontId::proportional(14.5);
    let mut job = LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    job.append("•  ", 0.0, egui::TextFormat { font_id: font.clone(), color: ACCENT, ..Default::default() });
    for (i, part) in text.split("**").enumerate() {
        if part.is_empty() {
            continue;
        }
        let color = if i % 2 == 1 { ACCENT } else { normal };
        job.append(part, 0.0, egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
    }
    ui.add(egui::Label::new(job));
    ui.add_space(4.0);
}

impl SuiteApp {
    pub(crate) fn whatsnew_window(&mut self, ctx: &egui::Context) {
        if !self.whatsnew_open {
            return;
        }
        let cur = current_version();
        // Another app of the suite already showed it (the setting is shared).
        if self.settings.last_seen_version == cur {
            self.whatsnew_open = false;
            return;
        }
        let all = entries();
        let start = all.iter().position(|e| e.version == cur).unwrap_or(0);
        let shown: Vec<&Entry> = all.iter().skip(start).take(3).collect();
        if shown.is_empty() {
            self.whatsnew_open = false;
            return;
        }
        let dark = crate::tabbar::is_dark(self, ctx);
        let pal = crate::tabbar::palette(dark);
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let frame = egui::Frame::window(&ctx.global_style())
            .fill(pal.page)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(18)
            .inner_margin(26)
            .shadow(egui::Shadow { offset: [0, 10], blur: 36, spread: 0, color: Color32::from_black_alpha(80) });
        egui::Window::new("whats_new").title_bar(false).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).frame(frame).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("What's new").size(26.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::Frame::NONE.fill(ACCENT).corner_radius(11).inner_margin(egui::Margin::symmetric(11, 4)).show(ui, |ui| {
                        ui.label(RichText::new(format!("v{cur}")).color(Color32::WHITE).size(13.0).strong());
                    });
                });
            });
            ui.label(RichText::new("Word, PowerPoint and Excel were updated.").weak());
            ui.add_space(14.0);
            egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                for (n, e) in shown.iter().enumerate() {
                    if n == 0 {
                        for l in &e.lines {
                            bullet(ui, l);
                        }
                    } else {
                        ui.add_space(6.0);
                        egui::CollapsingHeader::new(RichText::new(format!("Version {}", e.version)).strong()).id_salt(("whats_new_old", n)).default_open(false).show(ui, |ui| {
                            for l in &e.lines {
                                bullet(ui, l);
                            }
                        });
                    }
                }
            });
            ui.add_space(18.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ok = egui::Button::new(RichText::new("Got it").color(Color32::WHITE).size(15.0).strong()).fill(ACCENT).corner_radius(10).min_size(egui::vec2(110.0, 38.0));
                if ui.add(ok).clicked() {
                    close = true;
                }
            });
        });
        if close {
            self.settings.last_seen_version = cur;
            self.whatsnew_open = false;
            self.save_settings();
        }
    }
}
