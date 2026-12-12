//! The tab strip: one tab per open document of this app (Settings › Document tabs turns it off,
//! and every document then opens in a window of its own). Click shows a tab, middle-click or the
//! cross closes it, dragging reorders, "+" opens a new document.
//!
//! The strip sits under each app's ribbon. The ribbon is drawn inside the app, so the shell hands
//! the app a drawing function through the egui context ([`HOOK`]); the app calls it where the
//! strip goes. The strip works on a copy of the tab list ([`Strip`]) and hands its actions back.

use std::sync::{Arc, Mutex};

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::{Action, SuiteApp};
use crate::tabbar::{Glyph, paint_glyph, palette};

pub const STRIP_H: f32 = 34.0;

/// The context key the apps read the strip's drawing function from.
pub const HOOK: &str = "craft_apps_below_ribbon";
pub type Hook = Arc<dyn Fn(&mut Ui) + Send + Sync>;

#[derive(Clone)]
pub struct TabInfo {
    pub id: u64,
    pub title: String,
    pub dirty: bool,
    pub path: Option<String>,
}

pub struct Strip {
    pub tabs: Vec<TabInfo>,
    pub active: u64,
    pub drag: Option<u64>,
    pub actions: Vec<Action>,
    pub dark: bool,
    pub min_w: f32,
    pub max_w: f32,
    pub close_buttons: crate::settings::CloseButtons,
    pub middle_click_closes: bool,
}

impl SuiteApp {
    /// Gives the app this frame's strip (or none: tabs off, presenting).
    pub(crate) fn offer_strip(&mut self, ctx: &egui::Context, on: bool) -> Option<Arc<Mutex<Strip>>> {
        let id = egui::Id::new(HOOK);
        if !on {
            ctx.data_mut(|d| d.remove::<Hook>(id));
            return None;
        }
        let strip = Arc::new(Mutex::new(Strip {
            tabs: self.tabs.iter().map(|t| TabInfo { id: t.id, title: t.title(), dirty: t.dirty(), path: t.path() }).collect(),
            active: self.active,
            drag: self.tab_drag,
            actions: Vec::new(),
            dark: crate::tabbar::is_dark(self, ctx),
            min_w: self.settings.tab_min_width,
            max_w: self.settings.tab_max_width,
            close_buttons: self.settings.close_buttons,
            middle_click_closes: self.settings.middle_click_closes,
        }));
        let shared = strip.clone();
        let hook: Hook = Arc::new(move |ui: &mut Ui| {
            if let Ok(mut s) = shared.lock() {
                s.draw(ui);
            }
        });
        ctx.data_mut(|d| d.insert_temp(id, hook));
        Some(strip)
    }

    /// Takes what the strip did this frame.
    pub(crate) fn take_strip(&mut self, strip: Arc<Mutex<Strip>>) {
        if let Ok(mut s) = strip.lock() {
            self.actions.append(&mut s.actions);
            self.tab_drag = s.drag;
        }
    }
}

impl Strip {
    fn draw(&mut self, ui: &mut Ui) {
        let dark = self.dark;
        let pal = palette(dark);
        let visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let (full, _) = ui.allocate_exact_size(vec2(ui.available_width(), STRIP_H), Sense::hover());
        ui.painter().rect_filled(full, 0.0, pal.bar);
        *ui.visuals_mut() = visuals;
        {
            let ids: Vec<u64> = self.tabs.iter().map(|t| t.id).collect();
            let plus = 34.0;
            let avail = full.width() - plus - 12.0;
            let w = (avail / ids.len().max(1) as f32).clamp(self.min_w, self.max_w);
            let mut rects: Vec<(u64, Rect)> = Vec::new();
            let mut x = full.left() + 6.0;
            for id in &ids {
                let rect = Rect::from_min_size(pos2(x, full.top() + 4.0), vec2(w, STRIP_H - 4.0));
                self.strip_tab(ui, *id, rect, &pal, dark);
                rects.push((*id, rect));
                x += w + 2.0;
            }
            let pr = Rect::from_min_size(pos2(x + 2.0, full.top() + 5.0), vec2(plus - 4.0, STRIP_H - 10.0));
            let plus_resp = ui.interact(pr, ui.id().with("tabs_plus"), Sense::click());
            let fg = if dark { Color32::from_gray(220) } else { Color32::from_gray(50) };
            if plus_resp.hovered() {
                ui.painter().rect_filled(pr, CornerRadius::same(6), fg.gamma_multiply(0.15));
            }
            paint_glyph(ui.painter(), pr, Glyph::Plus, fg);
            if plus_resp.on_hover_text("New document (Ctrl+N)").clicked() {
                self.actions.push(Action::New);
            }
            self.finish_tab_drag(ui, &rects);
        }
    }

    fn strip_tab(&mut self, ui: &mut Ui, id: u64, rect: Rect, pal: &crate::tabbar::Palette, dark: bool) {
        let Some(t) = self.tabs.iter().find(|t| t.id == id) else { return };
        let (title, dirty, path) = (t.title.clone(), t.dirty, t.path.clone());
        let active = id == self.active;
        let resp = ui.interact(rect, ui.id().with(("craft_tab", id)), Sense::click_and_drag());
        let hovered = resp.hovered() || self.drag == Some(id);
        let bg = if active { pal.page } else if hovered { pal.hover } else { Color32::TRANSPARENT };
        let fg = if dark { Color32::from_gray(if active { 245 } else { 200 }) } else { Color32::from_gray(if active { 20 } else { 60 }) };
        let p = ui.painter_at(rect.expand(1.0));
        p.rect_filled(rect, CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, bg);
        if active {
            let accent = Color32::from_rgb(70, 120, 230);
            p.rect_filled(Rect::from_min_size(rect.left_top() + vec2(8.0, 0.0), vec2(rect.width() - 16.0, 3.0)), CornerRadius::same(1), accent);
        } else if !hovered {
            let sx = rect.right() + 1.0;
            p.line_segment([pos2(sx, rect.top() + 9.0), pos2(sx, rect.bottom() - 7.0)], Stroke::new(1.0, pal.separator));
        }
        let close_rect = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
        let show_close = self.close_buttons != crate::settings::CloseButtons::Never
            && (self.close_buttons == crate::settings::CloseButtons::Always || active || hovered);
        let right = if show_close || dirty { close_rect.left() - 4.0 } else { rect.right() - 8.0 };
        let left = rect.left() + 12.0;
        let mut job = egui::text::LayoutJob::single_section(title.clone(), egui::TextFormat::simple(egui::FontId::proportional(13.0), fg));
        job.wrap = egui::text::TextWrapping { max_width: (right - left).max(0.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let galley = ui.painter().layout_job(job);
        p.galley(pos2(left, rect.center().y - galley.size().y / 2.0), galley, fg);
        let mut close_clicked = false;
        if show_close {
            let close = ui.interact(close_rect, ui.id().with(("craft_tab_close", id)), Sense::click());
            if dirty && !close.hovered() {
                p.circle_filled(close_rect.center(), 4.0, fg);
            } else {
                if close.hovered() {
                    p.rect_filled(close_rect, CornerRadius::same(10), fg.gamma_multiply(0.15));
                }
                paint_glyph(&p, close_rect, Glyph::Close, fg);
            }
            close_clicked = close.on_hover_text("Close (Ctrl+Alt+F4)").clicked();
        } else if dirty {
            p.circle_filled(close_rect.center(), 4.0, fg);
        }
        if close_clicked || (resp.middle_clicked() && self.middle_click_closes) {
            self.actions.push(Action::Close(id));
        } else if resp.clicked() {
            self.actions.push(Action::Activate(id));
        }
        if resp.drag_started() {
            self.drag = Some(id);
        }
        let tip = match &path {
            Some(p) => format!("{title}{}\n{p}", if dirty { " (unsaved)" } else { "" }),
            None => format!("{title}{}", if dirty { " (unsaved)" } else { "" }),
        };
        let resp = if self.drag.is_none() { resp.on_hover_text(tip) } else { resp };
        resp.context_menu(|ui| {
            if ui.button("Close").clicked() {
                self.actions.push(Action::Close(id));
                ui.close();
            }
            if ui.add_enabled(self.tabs.len() > 1, egui::Button::new("Close other tabs")).clicked() {
                self.actions.push(Action::CloseOthers(id));
                ui.close();
            }
            if ui.add_enabled(self.tabs.last().is_some_and(|t| t.id != id), egui::Button::new("Close tabs to the right")).clicked() {
                self.actions.push(Action::CloseAfter(id));
                ui.close();
            }
            if let Some(p) = &path {
                ui.separator();
                if ui.button("Show in folder").clicked() {
                    if let Some(dir) = std::path::Path::new(p).parent() {
                        crate::system::open(dir);
                    }
                    ui.close();
                }
                if ui.button("Copy path").clicked() {
                    ui.ctx().copy_text(p.clone());
                    ui.close();
                }
            }
        });
    }

    /// Dropping a dragged tab on another one moves it there.
    fn finish_tab_drag(&mut self, ui: &Ui, rects: &[(u64, Rect)]) {
        let Some(id) = self.drag else { return };
        if ui.input(|i| i.pointer.any_down()) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            return;
        }
        self.drag = None;
        let Some(pos) = ui.input(|i| i.pointer.interact_pos()) else { return };
        if let Some((target, rect)) = rects.iter().find(|(t, r)| *t != id && r.expand2(vec2(1.0, 40.0)).contains(pos)) {
            self.actions.push(Action::MoveTo { id, target: *target, after: pos.x > rect.center().x });
        }
    }
}
