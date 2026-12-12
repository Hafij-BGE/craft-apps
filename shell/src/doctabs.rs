//! The tab strip: one tab per open document of this app (Settings › Document tabs turns it off,
//! and every document then opens in a window of its own). Click shows a tab, middle-click or the
//! cross closes it, dragging reorders, "+" opens a new document.

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::{Action, SuiteApp};
use crate::tabbar::{Glyph, paint_glyph, palette};

pub const STRIP_H: f32 = 34.0;

impl SuiteApp {
    /// The strip, above the document's own top row.
    pub(crate) fn tab_strip(&mut self, ui: &mut Ui) {
        let dark = crate::tabbar::is_dark(self, ui.ctx());
        let pal = palette(dark);
        let visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        egui::Panel::top("craft_app_tabs").frame(egui::Frame::NONE.fill(pal.bar)).resizable(false).exact_size(STRIP_H).show(ui, |ui| {
            *ui.visuals_mut() = visuals;
            let full = ui.max_rect();
            let bg = ui.interact(full, ui.id().with("tabs_bg"), Sense::click_and_drag());
            crate::tabbar::window_drag(ui, &bg);
            let ids: Vec<u64> = self.tabs.iter().map(|t| t.id).collect();
            let plus = 34.0;
            let avail = full.width() - plus - 12.0;
            let w = (avail / ids.len().max(1) as f32).clamp(self.settings.tab_min_width, self.settings.tab_max_width);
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
        });
    }

    fn strip_tab(&mut self, ui: &mut Ui, id: u64, rect: Rect, pal: &crate::tabbar::Palette, dark: bool) {
        let Some(t) = self.tab(id) else { return };
        let (title, dirty, path) = (t.title(), t.dirty(), t.path());
        let active = id == self.active;
        let resp = ui.interact(rect, ui.id().with(("craft_tab", id)), Sense::click_and_drag());
        let hovered = resp.hovered() || self.tab_drag == Some(id);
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
        let show_close = self.settings.close_buttons != crate::settings::CloseButtons::Never
            && (self.settings.close_buttons == crate::settings::CloseButtons::Always || active || hovered);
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
        if close_clicked || (resp.middle_clicked() && self.settings.middle_click_closes) {
            self.actions.push(Action::Close(id));
        } else if resp.clicked() {
            self.actions.push(Action::Activate(id));
        }
        if resp.drag_started() {
            self.tab_drag = Some(id);
        }
        let tip = match &path {
            Some(p) => format!("{title}{}\n{p}", if dirty { " (unsaved)" } else { "" }),
            None => format!("{title}{}", if dirty { " (unsaved)" } else { "" }),
        };
        let resp = if self.tab_drag.is_none() { resp.on_hover_text(tip) } else { resp };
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
        let Some(id) = self.tab_drag else { return };
        if ui.input(|i| i.pointer.any_down()) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            return;
        }
        self.tab_drag = None;
        let Some(pos) = ui.input(|i| i.pointer.interact_pos()) else { return };
        if let Some((target, rect)) = rects.iter().find(|(t, r)| *t != id && r.expand2(vec2(1.0, 40.0)).contains(pos)) {
            self.actions.push(Action::MoveTo { id, target: *target, after: pos.x > rect.center().x });
        }
    }
}
