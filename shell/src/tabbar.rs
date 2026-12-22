//! The window's own chrome: colours, the drawn glyphs and the minimize, maximize and close
//! buttons that sit at the right end of the app's top row.

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use crate::app::SuiteApp;

/// A window button (minimize, maximize, close).
const CONTROL_W: f32 = 46.0;

/// The suite's colours: the tab bar, the active tab (the same as the Home and Settings pages
/// under it), and the pages' side bar and cards.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bar: Color32,
    pub page: Color32,
    pub hover: Color32,
    pub separator: Color32,
    pub side: Color32,
    pub card: Color32,
    pub border: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bar: Color32::from_gray(22),
            page: Color32::from_gray(34),
            hover: Color32::from_gray(30),
            separator: Color32::from_gray(62),
            side: Color32::from_gray(28),
            card: Color32::from_gray(42),
            border: Color32::from_gray(56),
        }
    } else {
        Palette {
            bar: Color32::from_rgb(222, 225, 230),
            page: Color32::from_rgb(250, 250, 251),
            hover: Color32::from_rgb(234, 236, 240),
            separator: Color32::from_rgb(184, 188, 196),
            side: Color32::from_rgb(242, 243, 246),
            card: Color32::WHITE,
            border: Color32::from_rgb(222, 225, 231),
        }
    }
}

pub fn is_dark(app: &SuiteApp, ctx: &egui::Context) -> bool {
    match app.settings.theme {
        crate::settings::SuiteTheme::Light => false,
        crate::settings::SuiteTheme::Dark => true,
        crate::settings::SuiteTheme::System => ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(false),
    }
}

/// The colours of the shell's own windows (Settings, What's new, questions): clear text on
/// [`palette`]'s backgrounds in both modes, whatever the document's own style is.
pub fn visuals(dark: bool) -> egui::Visuals {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let (text, weak, strong) = if dark {
        (Color32::from_gray(222), Color32::from_gray(168), Color32::WHITE)
    } else {
        (Color32::from_gray(38), Color32::from_gray(96), Color32::BLACK)
    };
    v.widgets.noninteractive.fg_stroke.color = text;
    v.widgets.inactive.fg_stroke.color = text;
    v.widgets.hovered.fg_stroke.color = strong;
    v.widgets.active.fg_stroke.color = strong;
    v.widgets.open.fg_stroke.color = strong;
    v.weak_text_color = Some(weak);
    if dark {
        // Buttons stand out from the dark cards.
        for (w, g) in [(&mut v.widgets.inactive, 66), (&mut v.widgets.hovered, 82), (&mut v.widgets.active, 92)] {
            w.weak_bg_fill = Color32::from_gray(g);
            w.bg_fill = Color32::from_gray(g);
        }
    }
    let pal = palette(dark);
    v.window_fill = pal.page;
    v.panel_fill = pal.page;
    v.window_stroke.color = pal.border;
    v
}

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Plus,
    Close,
    Menu,
    Minimize,
    Maximize,
    Restore,
    /// Arrows: hide the side tab bar towards that edge, or open it from there.
    ArrowLeft,
    ArrowRight,
}

pub fn paint_glyph(painter: &egui::Painter, rect: Rect, glyph: Glyph, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.28;
    let stroke = Stroke::new(1.6, color);
    let thin = Stroke::new(1.0, color);
    match glyph {
        Glyph::Plus => {
            painter.line_segment([pos2(c.x - r, c.y), pos2(c.x + r, c.y)], stroke);
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r)], stroke);
        }
        Glyph::Close => {
            let r = r * 0.8;
            painter.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)], stroke);
            painter.line_segment([pos2(c.x - r, c.y + r), pos2(c.x + r, c.y - r)], stroke);
        }
        Glyph::Menu => {
            for dy in [-r * 0.8, 0.0, r * 0.8] {
                painter.line_segment([pos2(c.x - r, c.y + dy), pos2(c.x + r, c.y + dy)], stroke);
            }
        }
        Glyph::Minimize => {
            painter.line_segment([pos2(c.x - 5.0, c.y + 0.5), pos2(c.x + 5.0, c.y + 0.5)], thin);
        }
        Glyph::Maximize => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), 1.0, thin, egui::StrokeKind::Inside);
        }
        Glyph::ArrowLeft | Glyph::ArrowRight => {
            let d = if glyph == Glyph::ArrowLeft { -1.0 } else { 1.0 };
            let r = r * 0.7;
            painter.line_segment(
                [
                    pos2(c.x - d * r * 0.5, c.y - r),
                    pos2(c.x + d * r * 0.5, c.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(c.x + d * r * 0.5, c.y),
                    pos2(c.x - d * r * 0.5, c.y + r),
                ],
                stroke,
            );
        }
        Glyph::Restore => {
            let back = Rect::from_center_size(c + vec2(2.0, -2.0), Vec2::splat(8.0));
            painter.line_segment([back.left_top(), back.right_top()], thin);
            painter.line_segment([back.right_top(), back.right_bottom()], thin);
            painter.rect_stroke(Rect::from_center_size(c + vec2(-1.0, 1.0), Vec2::splat(8.0)), 1.0, thin, egui::StrokeKind::Inside);
        }
    }
}

/// Minimize, maximize (or restore) and close, flush with the window's top-right corner; laid
/// out right to left.
pub fn window_controls(ui: &mut Ui, height: f32) {
    let ctx = ui.ctx().clone();
    let maximized = SuiteApp::maximized(&ctx);
    let text = ui.visuals().text_color();
    let hover = ui.visuals().widgets.hovered.weak_bg_fill;
    ui.spacing_mut().item_spacing.x = 0.0;
    for glyph in [Glyph::Close, if maximized { Glyph::Restore } else { Glyph::Maximize }, Glyph::Minimize] {
        let (rect, resp) = ui.allocate_exact_size(vec2(CONTROL_W, height), Sense::click());
        let close = glyph == Glyph::Close;
        let mut color = text;
        if resp.hovered() {
            let bg = if close { Color32::from_rgb(0xc4, 0x2b, 0x1c) } else { hover };
            ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
            if close {
                color = Color32::WHITE;
            }
        }
        paint_glyph(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(20.0)), glyph, color);
        let tip = match glyph {
            Glyph::Close => "Close",
            Glyph::Minimize => "Minimize",
            Glyph::Restore => "Restore",
            _ => "Maximize",
        };
        if resp.on_hover_text(tip).clicked() {
            ctx.send_viewport_cmd(match glyph {
                Glyph::Close => egui::ViewportCommand::Close,
                Glyph::Minimize => egui::ViewportCommand::Minimized(true),
                _ => egui::ViewportCommand::Maximized(!maximized),
            });
        }
    }
}

/// The apps' top row (AutoSave … Share, Search): 38 points in WordCraft, DeckCraft and GridCraft.
pub const APP_TITLE_H: f32 = 38.0;

/// The width of the three window buttons.
pub const WINDOW_CONTROLS_W: f32 = 3.0 * CONTROL_W;

/// The window buttons over the right end of the active app's own top row (`TitleBar::InApp`),
/// which keeps that much room free (`Doc::set_title_bar_end`). `area` is the app's area.
pub fn app_window_controls(ctx: &egui::Context, area: Rect, height: f32) {
    egui::Area::new(egui::Id::new("craft_suite_app_window_controls"))
        .order(egui::Order::Middle)
        .fixed_pos(egui::pos2(area.max.x - WINDOW_CONTROLS_W, area.min.y))
        .show(ctx, |ui| {
            ui.set_width(WINDOW_CONTROLS_W);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    window_controls(ui, height)
                });
            });
        });
}

/// Dragging `resp` moves the window; double-clicking it maximizes or restores the window.
pub fn window_drag(ui: &Ui, resp: &egui::Response) {
    if resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resp.double_clicked() {
        let maximized = SuiteApp::maximized(ui.ctx());
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}
