//! The app window: one document (Word, PowerPoint or Excel), the prompts it asks itself (unsaved
//! changes when the window closes), the Ask AI panel, the font bar and the settings window.

use std::sync::mpsc::Receiver;

use crate::hosts::{CloseCheck, Doc};
use crate::kind::Kind;
use crate::settings::{Settings, SuiteTheme, TitleBar};
use crate::{Request, hosts, update};

pub enum Content {
    Doc(Doc),
}

pub struct Tab {
    pub id: u64,
    pub content: Content,
}

impl Tab {
    pub fn kind(&self) -> Kind {
        match &self.content {
            Content::Doc(d) => d.kind(),
        }
    }

    pub fn title(&self) -> String {
        match &self.content {
            Content::Doc(d) => d.title(),
        }
    }

    pub fn dirty(&self) -> bool {
        match &self.content {
            Content::Doc(d) => d.dirty(),
        }
    }

    pub fn path(&self) -> Option<String> {
        match &self.content {
            Content::Doc(d) => d.path(),
        }
    }
}

/// Things the panels ask for; done in `logic`.
#[derive(Clone, Debug)]
pub enum Action {
    Open(String),
    OpenDialog,
    /// Opens the settings window.
    Settings,
}

enum Prompt {
    /// Save / Don't Save / Cancel when the window closes.
    Save,
    Message(String),
}

pub struct SuiteApp {
    pub settings: Settings,
    /// The settings as last written, to save only changes.
    saved: Settings,
    /// The one document (kept as a list: Ask AI and the font bar find it by id).
    pub tabs: Vec<Tab>,
    pub active: u64,
    pub actions: Vec<Action>,
    prompt: Option<Prompt>,
    allow_close: bool,
    close_requested: bool,
    pub updater: update::Updater,
    fontbar: crate::fontbar::FontBar,
    #[cfg(feature = "ai")]
    pub ai: crate::ai::Ai,
    pub title_sent: String,
    toast: Option<(String, f64)>,
    #[cfg(feature = "ai")]
    pub ai_send_selection: bool,
    #[cfg(feature = "ai")]
    pub read_toggle: bool,
    pub settings_open: bool,
    pointer: Option<egui::Pos2>,
    pending_resize: Option<egui::ResizeDirection>,
    decorations_sent: Option<bool>,
    #[cfg(all(unix, not(target_os = "macos")))]
    pinch: Option<crate::pinch::Pinch>,
    zoom_applied: Option<f32>,
    zoom_override_logged: bool,
    fonts_set: bool,
    logo_shown: crate::settings::Logo,
}

/// How close to the window's edge a press resizes the window (tabs in the title bar).
const EDGE: f32 = 6.0;
const CORNER: f32 = 14.0;

/// The window edge or corner at `pos`, if any.
fn edge_at(screen: egui::Rect, pos: egui::Pos2) -> Option<egui::ResizeDirection> {
    use egui::ResizeDirection as D;
    if !screen.expand(1.0).contains(pos) {
        return None;
    }
    let (l, r) = (pos.x - screen.left() < EDGE, screen.right() - pos.x < EDGE);
    let (t, b) = (pos.y - screen.top() < EDGE, screen.bottom() - pos.y < EDGE);
    let (l2, r2) = (pos.x - screen.left() < CORNER, screen.right() - pos.x < CORNER);
    let (t2, b2) = (pos.y - screen.top() < CORNER, screen.bottom() - pos.y < CORNER);
    Some(match () {
        _ if (t && l2) || (l && t2) => D::NorthWest,
        _ if (t && r2) || (r && t2) => D::NorthEast,
        _ if (b && l2) || (l && b2) => D::SouthWest,
        _ if (b && r2) || (r && b2) => D::SouthEast,
        _ if t => D::North,
        _ if b => D::South,
        _ if l => D::West,
        _ if r => D::East,
        _ => return None,
    })
}

fn resize_cursor(dir: egui::ResizeDirection) -> egui::CursorIcon {
    use egui::{CursorIcon as C, ResizeDirection as D};
    match dir {
        D::North => C::ResizeNorth,
        D::South => C::ResizeSouth,
        D::East => C::ResizeEast,
        D::West => C::ResizeWest,
        D::NorthEast => C::ResizeNorthEast,
        D::NorthWest => C::ResizeNorthWest,
        D::SouthEast => C::ResizeSouthEast,
        D::SouthWest => C::ResizeSouthWest,
    }
}

pub fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn texture(ctx: &egui::Context, name: &str, png: &[u8]) -> Option<egui::TextureHandle> {
    let (w, h, rgba) = decode_png(png)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

impl SuiteApp {
    pub fn new(ctx: &egui::Context, settings: Settings, request: Request) -> SuiteApp {
        let mut app = SuiteApp {
            saved: settings.clone(),
            settings,
            tabs: Vec::new(),
            active: 1,
            actions: Vec::new(),
            prompt: None,
            allow_close: false,
            close_requested: false,
            updater: update::Updater::new(),
            fontbar: Default::default(),
            #[cfg(feature = "ai")]
            ai: crate::ai::Ai::new(),
            title_sent: String::new(),
            toast: None,
            #[cfg(feature = "ai")]
            ai_send_selection: false,
            #[cfg(feature = "ai")]
            read_toggle: false,
            settings_open: false,
            pointer: None,
            pending_resize: None,
            decorations_sent: None,
            #[cfg(all(unix, not(target_os = "macos")))]
            pinch: None,
            zoom_applied: None,
            zoom_override_logged: false,
            fonts_set: false,
            logo_shown: crate::settings::Logo::Classic,
        };
        app.logo_shown = app.settings.logo;
        // The first file opens here; any more open in windows of their own.
        let mut files = request.files.into_iter();
        let first = files.next();
        for f in files {
            spawn_window(&f);
        }
        let doc = match first.as_deref().map(|p| Doc::open(p, ctx)) {
            Some(Ok(doc)) => {
                app.settings.add_recent(first.as_deref().unwrap_or_default());
                Some(doc)
            }
            Some(Err(e)) => {
                app.message(ctx, format!("{}: {e}", first.as_deref().unwrap_or_default()));
                None
            }
            None => None,
        };
        let doc = doc.or_else(|| Doc::new_blank(Kind::THIS, ctx));
        if let Some(doc) = doc {
            app.tabs.push(Tab { id: 1, content: Content::Doc(doc) });
        }
        if app.settings.check_updates_on_start {
            app.updater.start(ctx, false);
        }
        app
    }

    pub fn tab(&self, id: u64) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn theme_preference(&self) -> egui::ThemePreference {
        match self.settings.theme {
            SuiteTheme::System => egui::ThemePreference::System,
            SuiteTheme::Light => egui::ThemePreference::Light,
            SuiteTheme::Dark => egui::ThemePreference::Dark,
        }
    }

    pub(crate) fn message(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.toast = Some((text.into(), ctx.input(|i| i.time)));
    }

    fn doc(&mut self) -> Option<&mut Doc> {
        match self.tabs.first_mut().map(|t| &mut t.content) {
            Some(Content::Doc(d)) => Some(d),
            None => None,
        }
    }

    fn apply_actions(&mut self, ctx: &egui::Context) {
        for action in std::mem::take(&mut self.actions) {
            match action {
                Action::Settings => self.settings_open = true,
                Action::Open(path) => self.open(ctx, &path),
                Action::OpenDialog => {
                    let dialog = rfd::FileDialog::new().add_filter(Kind::THIS.noun(), Kind::THIS.extensions());
                    if let Some(files) = dialog.pick_files() {
                        for f in files {
                            self.open(ctx, &f.to_string_lossy());
                        }
                    }
                }
            }
        }
    }

    /// Opens a file here when this window holds nothing yet, else in a window of its own.
    fn open(&mut self, ctx: &egui::Context, path: &str) {
        if Kind::for_path(path) != Some(Kind::THIS) {
            self.message(ctx, format!("{} does not open {path}", Kind::THIS.app_name()));
            return;
        }
        let here = self.doc().filter(|d| d.untouched()).map(|d| d.open_here(path));
        match here {
            Some(Ok(())) => self.settings.add_recent(path),
            Some(Err(e)) => self.message(ctx, format!("{path}: {e}")),
            None => spawn_window(path),
        }
    }

    #[cfg(all(feature = "ai", feature = "webview"))]
    fn web_downloads(&mut self, ctx: &egui::Context) {
        let dir = Some(self.ai.config.web_download_dir.trim()).filter(|d| !d.is_empty()).map(std::path::PathBuf::from);
        if let Ok(mut d) = crate::webview::WEB_DOWNLOAD_DIR.lock()
            && *d != dir
        {
            *d = dir;
        }
        let mut done = std::mem::take(&mut *crate::webview::WEB_DOWNLOADS.lock().unwrap_or_else(|e| e.into_inner()));
        done.dedup();
        for (file, saved) in done {
            if !saved {
                self.message(ctx, format!("The download failed: {file}"));
            } else if !self.ai.config.web_open_downloads {
                self.message(ctx, format!("Downloaded to {file}"));
            } else if Kind::for_path(&file).is_some() {
                self.open(ctx, &file);
                self.message(ctx, format!("Downloaded and opened: {file}"));
            } else {
                crate::system::open(&file);
                self.message(ctx, format!("Downloaded: {file}"));
            }
        }
    }

    // ---- quitting ---------------------------------------------------------------------------

    fn begin_quit(&mut self, ctx: &egui::Context) {
        let check = match self.doc() {
            Some(d) => d.check_close(),
            None => CloseCheck::Now,
        };
        match check {
            CloseCheck::Now => self.quit(ctx),
            CloseCheck::Ask => self.prompt = Some(Prompt::Save),
            // WordCraft shows its own prompt; its answer closes the window (`close_confirmed`).
            CloseCheck::AppAsks => {}
            CloseCheck::Busy(msg) => self.message(ctx, msg),
        }
    }

    fn quit(&mut self, ctx: &egui::Context) {
        if let Some(d) = self.doc() {
            d.allow_window_close();
        }
        self.allow_close = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    // ---- per frame --------------------------------------------------------------------------

    /// The shortcuts of Ask AI, taken out of the input before the app sees them.
    fn take_shortcuts(&mut self, raw: &mut egui::RawInput) {
        // F1: opens and closes the Ask AI panel (no app uses F1). Not during a slideshow.
        #[cfg(feature = "ai")]
        if self.ai.config.enabled && !self.presenting() {
            let (mut toggle, mut send) = (false, false);
            raw.events.retain(|e| {
                let egui::Event::Key { key, physical_key, pressed, repeat, modifiers, .. } = e else {
                    return true;
                };
                if *key != egui::Key::F1 && *physical_key != Some(egui::Key::F1) {
                    return true;
                }
                let first = *pressed && !*repeat;
                // Alt is ignored: some X11 setups report it held on every key (a stray Mod1), which
                // made Shift+F1 look like Shift+Alt+F1. Ctrl+F1 stays with the apps.
                if modifiers.ctrl || modifiers.command || modifiers.mac_cmd {
                    return true;
                }
                if !modifiers.shift {
                    toggle |= first;
                } else {
                    // Shift+F1: the selection goes to Ask AI (its chat box, or the Web site's prompt box).
                    send |= first;
                }
                false
            });
            // Ctrl+Shift+U: read the selection aloud, or stop (as in Inkwell PDF).
            #[cfg(all(unix, not(target_os = "macos")))]
            raw.events.retain(|e| {
                let egui::Event::Key { key: egui::Key::U, pressed, repeat, modifiers, .. } = e else {
                    return true;
                };
                if !(modifiers.ctrl && modifiers.shift) {
                    return true;
                }
                self.read_toggle |= *pressed && !*repeat;
                false
            });
            if toggle {
                self.ai.open = !self.ai.open;
            }
            self.ai_send_selection |= send;
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let name = Kind::THIS.app_name();
        let title = match self.tabs.first() {
            Some(t) => format!("{}{} — {name}", t.title(), if t.dirty() { " •" } else { "" }),
            None => name.to_string(),
        };
        if title != self.title_sent {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title_sent = title;
        }
    }

    fn show_logo(&mut self, ctx: &egui::Context) {
        let logo = self.settings.logo;
        if logo == self.logo_shown {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(logo.icon_data()))));
        if logo != self.saved.logo {
            std::thread::spawn(move || crate::logo::set_desktop_icon(logo));
        }
        self.logo_shown = logo;
    }

    fn save_settings(&mut self) {
        if self.settings != self.saved {
            self.settings.save();
            self.saved = self.settings.clone();
        }
    }

    fn show_prompt(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.prompt.take() else {
            return;
        };
        let mut keep = true;
        let modal = egui::Modal::new(egui::Id::new("craft_app_prompt")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            match &prompt {
                Prompt::Save => {
                    let name = self.tabs.first().map(|t| t.title()).unwrap_or_default();
                    ui.label(egui::RichText::new(format!("Do you want to save the changes to “{name}”?")).strong());
                    ui.label("Your changes will be lost if you don't save them.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            keep = false;
                            let result = match self.doc() {
                                Some(doc) => doc.save_for_close(),
                                None => Ok(true),
                            };
                            match result {
                                Ok(true) => self.quit(ui.ctx()),
                                Ok(false) => {}
                                Err(e) => self.prompt = Some(Prompt::Message(format!("Couldn't save “{name}”: {e}"))),
                            }
                        }
                        if ui.button("Don't Save").clicked() {
                            keep = false;
                            if let Some(doc) = self.doc() {
                                doc.discard();
                            }
                            self.quit(ui.ctx());
                        }
                        if ui.button("Cancel").clicked() {
                            keep = false;
                        }
                    });
                }
                Prompt::Message(text) => {
                    ui.label(text);
                    ui.add_space(8.0);
                    if ui.button("OK").clicked() {
                        keep = false;
                    }
                }
            }
        });
        if modal.should_close() {
            keep = false;
        }
        if keep && self.prompt.is_none() {
            self.prompt = Some(prompt);
        }
    }

    fn show_toast(&mut self, ui: &mut egui::Ui) {
        let Some((text, since)) = &self.toast else {
            return;
        };
        let now = ui.input(|i| i.time);
        if now - since > 5.0 {
            self.toast = None;
            return;
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        let text = text.clone();
        egui::Area::new(egui::Id::new("craft_app_toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -36.0))
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(text);
                });
            });
    }

    /// The one interface size, as an egui zoom factor (`ui_size` is a percentage of the display's
    /// own scale, which egui multiplies in).
    pub fn suite_zoom(&self) -> Option<f32> {
        self.settings.same_size.then(|| f32::from(self.settings.ui_size) / 100.0)
    }

    /// The app draws the window's frame and buttons (anything but the desktop's title bar).
    pub fn integrated(&self) -> bool {
        self.settings.title_bar != TitleBar::System
    }

    pub(crate) fn presenting(&self) -> bool {
        matches!(self.tabs.first().map(|t| &t.content), Some(Content::Doc(d)) if d.presenting())
    }

    /// Whether the window fills the screen (no edges to resize, no border).
    pub fn maximized(ctx: &egui::Context) -> bool {
        ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false))
    }

    /// Without the desktop's title bar the window has no frame to resize it by: a press within
    /// a few points of the window's edge resizes it instead of reaching the tab or app under it.
    fn window_edges(&mut self, raw: &mut egui::RawInput) {
        let info = raw.viewports.get(&egui::ViewportId::ROOT);
        let full = info.is_some_and(|i| i.maximized.unwrap_or(false) || i.fullscreen.unwrap_or(false));
        let Some(screen) = raw.screen_rect else {
            return;
        };
        let mut resize = None;
        raw.events.retain(|e| match e {
            egui::Event::PointerMoved(p) => {
                self.pointer = Some(*p);
                true
            }
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, .. } if !full => {
                match edge_at(screen, *pos) {
                    Some(dir) => {
                        resize = Some(dir);
                        false
                    }
                    None => true,
                }
            }
            _ => true,
        });
        if resize.is_some() {
            self.pending_resize = resize;
        }
    }

    /// Resize cursors along the window's edges, and a thin border around it.
    fn window_frame(&self, ctx: &egui::Context) {
        if Self::maximized(ctx) {
            return;
        }
        let screen = ctx.content_rect();
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()).or(self.pointer)
            && let Some(dir) = edge_at(screen, pos)
            && ctx.input(|i| i.pointer.hover_pos().is_some())
        {
            ctx.set_cursor_icon(resize_cursor(dir));
        }
        let dark = crate::tabbar::is_dark(self, ctx);
        let color = if dark { egui::Color32::from_gray(70) } else { egui::Color32::from_gray(170) };
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("craft_suite_window_border")));
        painter.rect_stroke(screen.shrink(0.5), 0.0, egui::Stroke::new(1.0, color), egui::StrokeKind::Middle);
    }
}

/// The suite's X11 window id, when it runs on X11 (the default, through XWayland).
#[cfg(all(unix, not(target_os = "macos")))]
fn x11_window(frame: &eframe::Frame) -> Option<u32> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => u32::try_from(h.window).ok(),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

impl eframe::App for SuiteApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        crate::shot::take(ctx, raw);
        if let Some(info) = raw.viewports.get_mut(&egui::ViewportId::ROOT)
            && !self.allow_close
            && info.events.iter().any(|e| matches!(e, egui::ViewportEvent::Close))
        {
            info.events.retain(|e| !matches!(e, egui::ViewportEvent::Close));
            self.close_requested = true;
        }
        if self.integrated() && !self.presenting() {
            self.window_edges(raw);
        }
        // Documents of this app's type dropped on the window open; anything else (a picture, a
        // font) goes to the app, which inserts it.
        let dropped = std::mem::take(&mut raw.dropped_files);
        for f in dropped {
            let p = f.path().to_string_lossy().to_string();
            if !p.is_empty() && Kind::for_path(&p) == Some(Kind::THIS) {
                self.actions.push(Action::Open(p));
            } else {
                raw.dropped_files.push(f);
            }
        }
        self.take_shortcuts(raw);
        #[cfg(all(unix, not(target_os = "macos")))]
        if let Some(pinch) = &self.pinch {
            pinch.feed(raw);
        }
        let suite_zoom = self.suite_zoom();
        if let Some(Tab { content: Content::Doc(doc), .. }) = self.tabs.first_mut() {
            pinned_zoom(ctx, doc, suite_zoom, |doc| doc.raw_input_hook(ctx, raw, suite_zoom));
        }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(all(unix, not(target_os = "macos")))]
        if self.pinch.is_none()
            && let Some(window) = x11_window(frame)
        {
            self.pinch = Some(crate::pinch::Pinch::start(window, ctx.clone()));
        }
        let decorations = !self.integrated();
        if self.decorations_sent != Some(decorations) {
            if self.decorations_sent.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(decorations));
            }
            self.decorations_sent = Some(decorations);
        }
        if let Some(dir) = self.pending_resize.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
        self.apply_actions(ctx);
        #[cfg(feature = "ai")]
        crate::ai::logic(self, ctx);
        if std::mem::take(&mut self.close_requested) && self.prompt.is_none() {
            self.begin_quit(ctx);
        }
        if self.doc().is_some_and(|d| d.close_confirmed()) {
            self.quit(ctx);
        }
        // The interface font (Settings), kept while the app installs fonts of its own.
        let face = crate::uifont::face(&self.settings.ui_font);
        if !ctx.fonts(|f| crate::look::has_suite_font(f.definitions(), face.as_ref())) {
            let defs = ctx.fonts(|f| f.definitions().clone());
            ctx.set_fonts(crate::look::with_suite_font(&defs, face.as_ref()));
        }
        self.fonts_set = true;
        // The set size always wins over the app's own size setting (fix 1): the app runs under
        // `pinned_zoom`; one that still gets through is put back here and logged.
        let suite_zoom = self.suite_zoom();
        if let Some(zoom) = suite_zoom
            && ctx.zoom_factor() != zoom
        {
            if self.zoom_applied == Some(zoom) && !self.zoom_override_logged {
                self.zoom_override_logged = true;
                log::warn!("the app set its own interface size ({}); the set one ({zoom}) stands", ctx.zoom_factor());
            }
            ctx.set_zoom_factor(zoom);
        }
        self.zoom_applied = suite_zoom;
        let system_dark = ctx.system_theme() == Some(egui::Theme::Dark);
        let settings = self.settings.clone();
        if let Some(Tab { content: Content::Doc(doc), .. }) = self.tabs.first_mut() {
            if settings.apps_follow_theme {
                doc.follow_theme(settings.theme, system_dark);
            }
            doc.follow_settings(&settings);
            if let Some(latest) = doc.latest_recent().map(str::to_string)
                && self.settings.recent.first() != Some(&latest)
                && self.saved.recent.first().is_some()
            {
                self.settings.add_recent(&latest);
            }
            pinned_zoom(ctx, doc, suite_zoom, |doc| doc.logic(ctx, frame));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let presenting = self.presenting();
        let suite_zoom = self.suite_zoom();
        let ctx = ui.ctx().clone();
        if !presenting {
            #[cfg(feature = "ai")]
            if std::mem::take(&mut self.ai_send_selection) {
                crate::ai::send_selection(self, &ctx);
            }
            #[cfg(feature = "ai")]
            crate::ai::panel(self, ui, frame);
        }
        #[cfg(feature = "ai")]
        crate::ai::float_bar(self, &ctx);
        #[cfg(all(feature = "ai", unix, not(target_os = "macos")))]
        if std::mem::take(&mut self.read_toggle) {
            crate::ai::toggle_read(self, &ctx);
        }
        #[cfg(all(feature = "ai", unix, not(target_os = "macos")))]
        crate::ai::reading_pill(self, &ctx);
        let in_app_title = self.tabs.first().is_some_and(|t| matches!(&t.content, Content::Doc(d) if d.has_title_bar()));
        let ai_w = self.ai_button_w();
        let controls = self.integrated() && !presenting;
        let end = if presenting { 0.0 } else { ai_w + if controls { crate::tabbar::WINDOW_CONTROLS_W } else { 0.0 } };
        // An app without a top row of its own gets a slim one for the buttons.
        if !presenting && !in_app_title && (controls || ai_w > 0.0) {
            self.slim_title_row(ui);
        }
        let id = self.tabs.first().map_or(1, |t| t.id);
        let mut area = ui.available_rect_before_wrap();
        let mut title_h = crate::tabbar::APP_TITLE_H;
        if let Some(Tab { content: Content::Doc(doc), .. }) = self.tabs.first_mut() {
            if !presenting {
                crate::fontbar::show(&mut self.fontbar, &mut self.settings, id, doc, ui);
            }
            area = ui.available_rect_before_wrap();
            doc.set_title_bar_end(if in_app_title { end } else { 0.0 });
            pinned_zoom(&ctx, doc, suite_zoom, |doc| ui.push_id(("craft_app_doc", id), |ui| doc.ui(ui, frame)));
            title_h = doc.title_bar_height();
        }
        if in_app_title && end > 0.0 {
            self.top_right(&ctx, area, title_h, controls);
        }
        self.show_prompt(&ctx);
        self.settings_window(&ctx);
        self.show_toast(ui);
        if self.integrated() && !presenting {
            self.window_frame(&ctx);
        }
        #[cfg(feature = "webview")]
        {
            #[cfg(feature = "ai")]
            self.ai.web.sync(&ctx, false);
            #[cfg(feature = "ai")]
            self.web_downloads(&ctx);
            crate::webview::pump(frame);
        }
        #[cfg(not(feature = "webview"))]
        let _ = frame;
        self.update_title(&ctx);
        self.show_logo(&ctx);
        self.save_settings();
    }

    fn on_exit(&mut self) {
        hosts::finish_print_jobs();
        if let Some(Tab { content: Content::Doc(d), .. }) = self.tabs.first() {
            d.save_prefs();
        }
        self.settings.save();
    }
}

impl SuiteApp {
    fn ai_button_w(&self) -> f32 {
        #[cfg(feature = "ai")]
        if self.ai.config.enabled {
            return crate::ai::BUTTON_W;
        }
        0.0
    }

    /// Ask AI's button and, with `controls`, minimize / maximize / close, at the right end of the
    /// app's own top row.
    fn top_right(&mut self, ctx: &egui::Context, area: egui::Rect, h: f32, controls: bool) {
        let w = self.ai_button_w() + if controls { crate::tabbar::WINDOW_CONTROLS_W } else { 0.0 };
        egui::Area::new(egui::Id::new("craft_app_top_right"))
            .order(egui::Order::Middle)
            .fixed_pos(egui::pos2(area.max.x - w, area.min.y))
            .show(ctx, |ui| {
                ui.set_width(w);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if controls {
                            crate::tabbar::window_controls(ui, h);
                        }
                        #[cfg(feature = "ai")]
                        crate::ai::bar_button(self, ui, egui::vec2(crate::ai::BUTTON_W, h));
                    });
                });
            });
    }

    /// A 36-point row with the app's icon and name, the AI button and the window buttons.
    fn slim_title_row(&mut self, ui: &mut egui::Ui) {
        const H: f32 = 36.0;
        let dark = crate::tabbar::is_dark(self, ui.ctx());
        let pal = crate::tabbar::palette(dark);
        let visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let controls = self.integrated();
        egui::Panel::top("craft_app_title")
            .frame(egui::Frame::NONE.fill(pal.bar))
            .resizable(false)
            .exact_size(H)
            .show(ui, |ui| {
                *ui.visuals_mut() = visuals;
                let bg = ui.interact(ui.max_rect(), ui.id().with("title_bg"), egui::Sense::click_and_drag());
                crate::tabbar::window_drag(ui, &bg);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(self.title_sent.clone()).size(13.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if controls {
                            crate::tabbar::window_controls(ui, H);
                        }
                        #[cfg(feature = "ai")]
                        crate::ai::bar_button(self, ui, egui::vec2(crate::ai::BUTTON_W, H));
                    });
                });
            });
    }
}

/// Opens `path` in a new window of this app.
fn spawn_window(path: &str) {
    match std::env::current_exe() {
        Ok(exe) => {
            if let Err(e) = std::process::Command::new(exe).arg(path).spawn() {
                log::warn!("{path}: {e}");
            }
        }
        Err(e) => log::warn!("{path}: {e}"),
    }
}

/// Runs `f` on `doc` with the context's zoom factor reading as the app's own interface size, so
/// the app (which sets its size every frame from its preferences) leaves the suite's size alone.
/// Without `suite_zoom`, the app sets its own size as in its own window.
fn pinned_zoom<R>(
    ctx: &egui::Context,
    doc: &mut Doc,
    suite_zoom: Option<f32>,
    f: impl FnOnce(&mut Doc) -> R,
) -> R {
    let own = suite_zoom.and_then(|_| doc.own_zoom(ctx));
    let Some(own) = own else {
        return f(doc);
    };
    let shown = ctx.zoom_factor();
    ctx.options_mut(|o| o.zoom_factor = own);
    let out = f(doc);
    ctx.options_mut(|o| o.zoom_factor = shown);
    out
}
