//! "What's new": a card shown once after an update (and from Office settings), with the last four
//! releases. The text is CHANGELOG.md, built into the app.

use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, text::LayoutJob};

use crate::app::SuiteApp;

const CHANGELOG: &str = include_str!("../../CHANGELOG.md");
const ACCENT: Color32 = Color32::from_rgb(59, 91, 219);
const NEW_RED: Color32 = Color32::from_rgb(229, 57, 53);
/// How long the newest release's changes carry the NEW tag.
const NEW_FOR_SECS: u64 = 3 * 24 * 3600;
const SHOWN: usize = 4;
/// The card's inner width; long lines wrap in it.
const WIDTH: f32 = 540.0;

/// One change line: its label (New, Improved, Fixed, Removed) and text.
pub struct Change {
    pub kind: String,
    pub text: String,
}

/// One release: version, date and changes.
pub struct Entry {
    pub version: String,
    pub date: String,
    pub changes: Vec<Change>,
}

/// The changelog's entries, newest first (`## <version> · <date>` headings, `- Kind: text` bullets).
pub fn entries() -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in CHANGELOG.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            let mut parts = h.splitn(2, '·');
            let version = parts.next().unwrap_or_default().trim().to_string();
            let date = parts.next().unwrap_or_default().trim().to_string();
            out.push(Entry { version, date, changes: Vec::new() });
        } else if let (Some(text), Some(e)) = (line.trim_start().strip_prefix("- "), out.last_mut()) {
            let text = text.trim();
            let (kind, rest) = match text.split_once(':') {
                Some((k, r)) if ["New", "Improved", "Fixed", "Removed"].contains(&k) => (k, r.trim()),
                _ => ("New", text),
            };
            let mut rest = rest.to_string();
            if let Some(c) = rest.get(..1) {
                rest.replace_range(..1, &c.to_uppercase());
            }
            e.changes.push(Change { kind: kind.to_string(), text: rest });
        }
    }
    out
}

/// This build's version number ("1.2"), without any "(development build)" note.
pub fn current_version() -> String {
    crate::update::installed_version().split_whitespace().next().unwrap_or_default().to_string()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn kind_color(kind: &str) -> Color32 {
    match kind {
        "New" => Color32::from_rgb(46, 160, 90),
        "Improved" => ACCENT,
        "Fixed" => Color32::from_rgb(214, 128, 20),
        _ => Color32::from_rgb(130, 135, 150),
    }
}

/// A small rounded label.
fn pill(ui: &mut egui::Ui, text: &str, fill: Color32, size: f32) {
    egui::Frame::NONE.fill(fill).corner_radius(8).inner_margin(egui::Margin::symmetric(7, 2)).show(ui, |ui| {
        ui.label(RichText::new(text).color(Color32::WHITE).size(size).strong());
    });
}

/// One change: [NEW] [kind] text, the text wrapping beside the labels; `**bold**` in the accent colour.
fn change_row(ui: &mut egui::Ui, c: &Change, tag_new: bool, right: f32) {
    let normal = ui.visuals().text_color();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if tag_new {
            pill(ui, "NEW", NEW_RED, 10.5);
        }
        // Lighter ink on the dark card, so the labels and the bold words stay readable.
        let dark = ui.visuals().dark_mode;
        let ink = |c: Color32| if dark { c.lerp_to_gamma(Color32::WHITE, 0.45) } else { c };
        let kind = kind_color(&c.kind);
        egui::Frame::NONE.fill(kind.gamma_multiply(0.16)).corner_radius(8).inner_margin(egui::Margin::symmetric(7, 2)).show(ui, |ui| {
            ui.label(RichText::new(&c.kind).color(ink(kind)).size(11.5).strong());
        });
        let font = FontId::proportional(14.0);
        let mut job = LayoutJob::default();
        let width = (right - ui.cursor().left()).max(120.0);
        job.wrap.max_width = width;
        for (i, part) in c.text.split("**").enumerate() {
            if part.is_empty() {
                continue;
            }
            let color = if i % 2 == 1 { ink(ACCENT) } else { normal };
            job.append(part, 0.0, egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
        }
        ui.allocate_ui_with_layout(egui::vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_max_width(width);
            ui.add(egui::Label::new(job).wrap());
        });
    });
    ui.add_space(5.0);
}

impl SuiteApp {
    pub(crate) fn whatsnew_window(&mut self, ctx: &egui::Context) {
        if !self.whatsnew_open {
            return;
        }
        let cur = current_version();
        let first_time = self.settings.last_seen_version != cur;
        // Another app of the suite already showed it (the setting is shared).
        if !first_time && !self.whatsnew_manual {
            self.whatsnew_open = false;
            return;
        }
        let all = entries();
        let start = all.iter().position(|e| e.version == cur).unwrap_or(0);
        let shown: Vec<&Entry> = all.iter().skip(start).take(SHOWN).collect();
        if shown.is_empty() {
            self.whatsnew_open = false;
            self.whatsnew_manual = false;
            return;
        }
        let tags = first_time || now_secs().saturating_sub(self.settings.version_seen_at) < NEW_FOR_SECS;
        let dark = crate::tabbar::is_dark(self, ctx);
        let pal = crate::tabbar::palette(dark);
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let frame = egui::Frame::window(&ctx.global_style())
            .fill(pal.page)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(18)
            .inner_margin(26)
            .shadow(egui::Shadow { offset: [0, 10], blur: 36, spread: 0, color: Color32::from_black_alpha(80) });
        egui::Window::new("whats_new").title_bar(false).collapsible(false).resizable(false).default_width(WIDTH).max_width(WIDTH).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).frame(frame).show(ctx, |ui| {
            ui.set_width(WIDTH);
            let right = ui.max_rect().left() + WIDTH - 24.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new("What's new").size(26.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, &format!("v{cur}"), ACCENT, 13.0);
                });
            });
            ui.label(RichText::new("Reefora Writer, Slides and Sheets").weak());
            ui.add_space(14.0);
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 300.0).clamp(160.0, 420.0)).auto_shrink([false, true]).show(ui, |ui| {
                ui.set_max_width(WIDTH);
                for (n, e) in shown.iter().enumerate() {
                    let card = egui::Frame::NONE.fill(if n == 0 { ACCENT.gamma_multiply(0.07) } else { pal.card }).stroke(Stroke::new(1.0, pal.border)).corner_radius(12).inner_margin(14);
                    card.show(ui, |ui| {
                        ui.set_width(WIDTH - 40.0);
                        let head = RichText::new(format!("{}   {}", e.version, e.date)).size(15.0).strong();
                        egui::CollapsingHeader::new(head).id_salt(("whats_new_rel", n)).default_open(n == 0).show(ui, |ui| {
                            ui.add_space(4.0);
                            for c in &e.changes {
                                change_row(ui, c, n == 0 && tags, right);
                            }
                        });
                    });
                    ui.add_space(8.0);
                }
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ok = egui::Button::new(RichText::new("Got it").color(Color32::WHITE).size(15.0).strong()).fill(ACCENT).corner_radius(10).min_size(egui::vec2(110.0, 38.0));
                if ui.add(ok).clicked() {
                    close = true;
                }
            });
        });
        if close {
            self.whatsnew_open = false;
            self.whatsnew_manual = false;
            if first_time {
                self.settings.last_seen_version = cur;
                self.settings.version_seen_at = now_secs();
                self.save_settings();
            }
        }
    }
}
