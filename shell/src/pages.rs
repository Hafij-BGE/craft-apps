//! The settings window (Ctrl+, or Ask AI's gear): the window, you and your files, Ask AI, about.
//! Each app keeps its own options in its own File › Options.

use egui::{RichText, Stroke, Ui, vec2};

use crate::app::SuiteApp;
use crate::settings::{AutoSave, Logo, SuiteTheme, TitleBar, UiFont};
use crate::tabbar::Palette;

/// A titled card of settings.
pub(crate) fn card(ui: &mut Ui, pal: &Palette, title: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    egui::Frame::NONE.fill(pal.card).stroke(Stroke::new(1.0, pal.border)).corner_radius(20).inner_margin(22).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(16.0).strong());
        if !note.is_empty() {
            ui.label(RichText::new(note).size(12.5).weak());
        }
        ui.add_space(10.0);
        add(ui);
    });
}

const ACCENT: egui::Color32 = egui::Color32::from_rgb(59, 91, 219);

/// A toggle switch with its label.
fn switch(ui: &mut Ui, on: &mut bool, text: &str) -> egui::Response {
    let mut resp = ui
        .horizontal(|ui| {
            let (rect, r) = ui.allocate_exact_size(vec2(40.0, 22.0), egui::Sense::click());
            let k = ui.ctx().animate_bool_responsive(r.id, *on);
            let track = if *on { ACCENT } else { ui.visuals().widgets.inactive.bg_fill.gamma_multiply(1.6) };
            ui.painter().rect_filled(rect, 11.0, track);
            let x = rect.left() + 11.0 + k * 18.0;
            ui.painter().circle_filled(egui::pos2(x, rect.center().y), 8.5, egui::Color32::WHITE);
            let l = ui.add(egui::Label::new(text).sense(egui::Sense::click()));
            let mut r = r | l;
            if r.clicked() {
                *on = !*on;
                r.mark_changed();
            }
            r
        })
        .inner;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CheckBox, ui.is_enabled(), *on, text));
    resp
}

/// A pill choice: filled when it is the current value.
fn chip<T: PartialEq>(ui: &mut Ui, cur: &mut T, alt: T, text: impl Into<String>) -> egui::Response {
    let on = *cur == alt;
    let text: String = text.into();
    let (fg, fill) = if on { (egui::Color32::WHITE, ACCENT) } else { (ui.visuals().text_color(), egui::Color32::TRANSPARENT) };
    let stroke = if on { Stroke::NONE } else { Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color) };
    let mut r = ui.add(egui::Button::new(RichText::new(text).color(fg).size(13.5)).fill(fill).stroke(stroke).corner_radius(18));
    if r.clicked() && !on {
        *cur = alt;
        r.mark_changed();
    }
    r
}

const SPELL_LANGUAGES: &[(&str, &str)] = &[
    ("", "The app's own"),
    ("en-US", "English (United States)"),
    ("en-GB", "English (United Kingdom)"),
    ("tr-TR", "Turkish"),
    ("bn-BD", "Bangla"),
    ("de-DE", "German"),
    ("fr-FR", "French"),
    ("es-ES", "Spanish"),
    ("it-IT", "Italian"),
    ("pt-BR", "Portuguese (Brazil)"),
    ("nl-NL", "Dutch"),
    ("ar-SA", "Arabic"),
    ("hi-IN", "Hindi"),
];

fn grid(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id).num_columns(2).spacing(vec2(24.0, 10.0)).min_col_width(150.0).show(ui, add);
}

impl SuiteApp {
    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        const ACCENT: egui::Color32 = egui::Color32::from_rgb(59, 91, 219);
        let dark = crate::tabbar::is_dark(self, ctx);
        let pal = crate::tabbar::palette(dark);
        // Draw in the theme the cards use, whatever the document's own style is.
        let mut style = (*ctx.global_style()).clone();
        style.visuals = crate::tabbar::visuals(dark);
        {
            let w = &mut style.visuals.widgets;
            for x in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                x.corner_radius = egui::CornerRadius::same(18);
            }
            style.spacing.button_padding = vec2(16.0, 7.0);
            style.spacing.interact_size.y = 32.0;
        }
        let screen = ctx.content_rect();
        self.settings_rect = Some(screen);
        let mut pages: Vec<&str> = vec!["Overview", "Window and theme", "You and your files", "Fonts"];
        #[cfg(feature = "ai")]
        pages.push("Ask AI");
        pages.push("About");
        let page_id = egui::Id::new("craft_settings_page");
        let mut page: usize = ctx.data_mut(|d| d.get_temp(page_id)).unwrap_or(0).min(pages.len() - 1);
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !egui::Popup::is_any_open(ctx);
        let wheel = self.window_scroll;
        let logo_id = egui::Id::new(("craft_settings_logo", self.settings.logo.label()));
        let logo_tex: Option<egui::TextureHandle> = match ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(logo_id)) {
            Some(t) => Some(t),
            None => {
                let t = self.settings.logo.texture(ctx, "craft_settings_logo", 96);
                if let Some(t) = &t {
                    ctx.data_mut(|d| d.insert_temp(logo_id, t.clone()));
                }
                t
            }
        };
        egui::Area::new(egui::Id::new("craft_settings_full")).order(egui::Order::Foreground).fixed_pos(screen.min).constrain(false).show(ctx, |ui| {
            ui.set_style(style.clone());
            ui.set_clip_rect(screen);
            // Covers the app: nothing behind it gets a click.
            ui.allocate_rect(screen, egui::Sense::click_and_drag());
            ui.painter().rect_filled(screen, 0.0, pal.page);
            let top = egui::Rect::from_min_size(screen.min, vec2(screen.width(), 60.0));
            let side = egui::Rect::from_min_max(egui::pos2(screen.min.x, top.max.y), egui::pos2(screen.min.x + 250.0, screen.max.y));
            let body = egui::Rect::from_min_max(egui::pos2(side.max.x, top.max.y), screen.max);
            ui.painter().rect_filled(top, 0.0, pal.card);
            ui.painter().rect_filled(side, 0.0, pal.card.gamma_multiply(0.6));
            ui.painter().hline(screen.x_range(), top.max.y, Stroke::new(1.0, pal.border));
            ui.painter().vline(side.max.x, side.y_range(), Stroke::new(1.0, pal.border));
            // Top bar: title and close.
            ui.scope_builder(egui::UiBuilder::new().max_rect(top.shrink2(vec2(24.0, 0.0))), |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Settings").size(22.0).strong());
                    ui.label(RichText::new(format!("{} · shared by Reefora Writer, Slides and Sheets", crate::kind::Kind::THIS.app_name())).weak());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let x = egui::Button::new(RichText::new("Close").size(14.0).strong().color(egui::Color32::WHITE)).fill(ACCENT).corner_radius(18).min_size(vec2(96.0, 36.0));
                        if ui.add(x).on_hover_text("Esc").clicked() {
                            close = true;
                        }
                    });
                });
            });
            // Sidebar: one row per page.
            ui.scope_builder(egui::UiBuilder::new().max_rect(side.shrink2(vec2(14.0, 16.0))), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    if let Some(t) = &logo_tex {
                        ui.add(egui::Image::new(t).fit_to_exact_size(vec2(44.0, 44.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(crate::kind::Kind::THIS.app_name()).size(17.0).strong());
                        ui.label(RichText::new(format!("Version {}", crate::whatsnew::current_version())).size(12.0).weak());
                    });
                });
                ui.add_space(14.0);
                for (i, name) in pages.iter().enumerate() {
                    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), egui::Sense::click());
                    let on = i == page;
                    if on {
                        ui.painter().rect_filled(rect, 21.0, ACCENT);
                    } else if r.hovered() {
                        ui.painter().rect_filled(rect, 21.0, ui.visuals().text_color().gamma_multiply(0.08));
                    }
                    let color = if on { egui::Color32::WHITE } else { ui.visuals().text_color() };
                    let font = egui::FontId::proportional(15.0);
                    ui.painter().text(rect.left_center() + vec2(18.0, 0.0), egui::Align2::LEFT_CENTER, name, font, color);
                    if r.clicked() {
                        page = i;
                    }
                }
            });
            // Content: one page, in a centred column.
            let col_w = body.width().min(780.0) - 64.0;
            let col = egui::Rect::from_min_size(egui::pos2(body.center().x - col_w / 2.0, body.min.y), vec2(col_w, body.height()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(col), |ui| {
                egui::ScrollArea::vertical().id_salt(("craft_settings_scroll", page)).auto_shrink([false, false]).show(ui, |ui| {
                    if wheel != egui::Vec2::ZERO {
                        ui.scroll_with_delta(wheel);
                    }
                    ui.add_space(24.0);
                    ui.label(RichText::new(pages[page]).size(28.0).strong());
                    match pages[page] {
                        "Overview" => {
                            ui.add_space(6.0);
                            egui::Frame::NONE.fill(ACCENT).corner_radius(24).inner_margin(24).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if let Some(t) = &logo_tex {
                                        ui.add(egui::Image::new(t).fit_to_exact_size(vec2(72.0, 72.0)));
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(crate::kind::Kind::THIS.app_name()).size(26.0).strong().color(egui::Color32::WHITE));
                                        ui.label(RichText::new("One set of settings for Reefora Writer, Slides and Sheets").color(egui::Color32::from_white_alpha(220)));
                                    });
                                });
                            });
                card(
                    ui,
                    &pal,
                    "Shared by Reefora Writer, Slides and Sheets",
                    "Change a setting here once: the other two apps follow within a second. No other install is needed.",
                    |ui| {
                        let path = crate::settings::shared_path().map(|p| p.display().to_string()).unwrap_or_else(|| "(no settings folder found)".into());
                        ui.label(RichText::new("What is shared").strong());
                        ui.label("Window, document tabs, interface font and size, theme, your name and initials, AutoSave, spelling language, fonts, and Ask AI (provider, model and keys).");
                        ui.add_space(6.0);
                        ui.label(RichText::new("What stays with each app").strong());
                        ui.label("The recent files and the tabs open when the app last closed.");
                        ui.add_space(6.0);
                        if ui.button("What's new").clicked() {
                            self.whatsnew_open = true;
                            self.whatsnew_manual = true;
                        }
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Saved in").weak());
                            ui.label(RichText::new(&path).monospace().size(12.0));
                            if ui.small_button("Copy path").clicked() {
                                ui.ctx().copy_text(path.clone());
                            }
                        });
                    },
                );
                        }
                        "Window and theme" => {
                card(ui, &pal, "Window", "", |ui| {
                    grid(ui, "window", |ui| {
                        let s = &mut self.settings;
                        ui.label("Title bar");
                        ui.vertical(|ui| {
                            chip(ui, &mut s.title_bar, TitleBar::InApp, "Window buttons in the app's top bar");
                            chip(ui, &mut s.title_bar, TitleBar::System, "The desktop's title bar");
                        });
                        ui.end_row();
                        ui.label("Document tabs");
                        ui.vertical(|ui| {
                            switch(ui, &mut s.doc_tabs, "Show a tab for each open document");
                            ui.label(RichText::new("Off: each document opens in a window of its own.").size(12.0).weak());
                            ui.add_enabled_ui(s.doc_tabs, |ui| {
                                switch(ui, &mut s.reuse_blank_tab, "An opened file replaces an untouched blank tab");
                                switch(ui, &mut s.middle_click_closes, "Middle-click closes a tab");
                                switch(ui, &mut s.restore_tabs, "Reopen the documents of the last session when the app starts");
                                switch(ui, &mut s.confirm_quit_with_tabs, "Ask before closing the window with several tabs open");
                                ui.horizontal(|ui| {
                                    ui.label("Close buttons");
                                    for c in crate::settings::CloseButtons::ALL {
                                        chip(ui, &mut s.close_buttons, c, c.label());
                                    }
                                });
                            });
                        });
                        ui.end_row();
                        ui.label("Interface");
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Font");
                                font_picker(ui, &mut s.ui_font);
                            });
                            switch(ui, &mut s.same_size, "Set the interface size");
                            if s.same_size {
                                ui.add(egui::Slider::new(&mut s.ui_size, 75..=200).text("size").suffix(" %"));
                            }
                        });
                        ui.end_row();
                        ui.label("Theme");
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                for t in SuiteTheme::ALL {
                                    chip(ui, &mut s.theme, t, t.label());
                                }
                            });
                            switch(ui, &mut s.apps_follow_theme, "The app uses it");
                        });
                        ui.end_row();
                        ui.label("Logo");
                        ui.horizontal_wrapped(|ui| {
                            for l in Logo::ALL {
                                chip(ui, &mut s.logo, l, l.label());
                            }
                        });
                        ui.end_row();
                    });
                });
                        }
                        "You and your files" => {
                card(ui, &pal, "You and your files", "Empty or \"app's own\" leaves the app's own choice.", |ui| {
                    grid(ui, "you", |ui| {
                        let s = &mut self.settings;
                        ui.label("Name");
                        ui.text_edit_singleline(&mut s.user_name);
                        ui.end_row();
                        ui.label("Initials");
                        ui.text_edit_singleline(&mut s.user_initials);
                        ui.end_row();
                        ui.label("AutoSave");
                        ui.horizontal(|ui| {
                            for a in AutoSave::ALL {
                                chip(ui, &mut s.autosave, a, a.label());
                            }
                        });
                        ui.end_row();
                        ui.label("Spelling language");
                        let shown = SPELL_LANGUAGES.iter().find(|(t, _)| *t == s.spell_language).map_or(s.spell_language.clone(), |(_, n)| n.to_string());
                        egui::ComboBox::from_id_salt("spell").selected_text(shown).show_ui(ui, |ui| {
                            for (tag, name) in SPELL_LANGUAGES {
                                ui.selectable_value(&mut s.spell_language, tag.to_string(), *name);
                            }
                        });
                        ui.end_row();
                        #[cfg(feature = "slide")]
                        {
                            ui.label("New presentations");
                            switch(ui, &mut s.pptx_for_new, "Save as PowerPoint (.pptx)");
                            ui.end_row();
                        }
                        ui.label("Fonts");
                        switch(ui, &mut s.font_notice, "Offer to install a document's missing fonts");
                        ui.end_row();
                    });
                });
                        }
                        "Fonts" => {
                card(
                    ui,
                    &pal,
                    "Extra fonts",
                    "Need more fonts, for example Microsoft's? Ask the developer for a link or a zip file. The fonts go into your font folder, shared by all the apps. A font you already have is not added again.",
                    |ui| {
                        ui.label(RichText::new(crate::fontimport::NOTICE).size(12.5));
                        let mut agreed = self.settings.font_source_consent;
                        if switch(ui, &mut agreed, "I understand: import on my own responsibility").changed() {
                            self.settings.font_source_consent = agreed;
                        }
                        ui.add_space(8.0);
                        let (running, step, done, total, result) = {
                            let p = self.font_progress.lock().unwrap_or_else(|e| e.into_inner());
                            (p.running, p.step.clone(), p.done, p.total, p.result.clone())
                        };
                        let can = self.settings.font_source_consent && !running;
                        grid(ui, "extrafonts", |ui| {
                            ui.label("Link");
                            ui.add(egui::TextEdit::singleline(&mut self.settings.font_link).hint_text("https://drive.google.com/file/d/…").desired_width(320.0));
                            ui.end_row();
                            ui.label("");
                            ui.horizontal(|ui| {
                                if ui.add_enabled(can && !self.settings.font_link.trim().is_empty(), egui::Button::new("Download and install")).clicked() {
                                    crate::fontimport::start(crate::fontimport::Input::Link(self.settings.font_link.clone()), self.font_progress.clone());
                                }
                                if ui.add_enabled(can, egui::Button::new("Import a zip file…")).clicked()
                                    && let Some(path) = rfd::FileDialog::new().set_title("Import fonts from a zip file").add_filter("Zip file", &["zip"]).pick_file()
                                {
                                    crate::fontimport::start(crate::fontimport::Input::Zip(path), self.font_progress.clone());
                                }
                            });
                            ui.end_row();
                        });
                        if running {
                            ui.label(format!("{} {done} of {total}", step));
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
                        }
                        if let Some((text, ok)) = result {
                            let color = if ok { egui::Color32::from_rgb(24, 128, 56) } else { egui::Color32::from_rgb(217, 48, 37) };
                            ui.label(RichText::new(text).size(12.5).color(color));
                        }
                    },
                );
                        }
                        "Ask AI" => {
                #[cfg(feature = "ai")]
                crate::ai::settings_card(self, ui, &pal);
                        }
                        _ => {
                card(ui, &pal, "About and updates", "", |ui| {
                    ui.label(format!("{} {}", crate::kind::Kind::THIS.app_name(), crate::update::installed_version()));
                    ui.label(format!("Developed by {}", crate::CREATOR));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(format!("Source: {}: ", crate::SOURCE));
                        ui.hyperlink_to("WordCraft", "https://github.com/storytold/wordcraft");
                        ui.label(", ");
                        ui.hyperlink_to("DeckCraft", "https://github.com/storytold/deckcraft");
                        ui.label(" and ");
                        ui.hyperlink_to("GridCraft", "https://github.com/storytold/gridcraft");
                        ui.label(".");
                    });
                    switch(ui, &mut self.settings.check_updates, "Check for new versions");
                    ui.label(RichText::new("Once a day; a new version installs only when you press Update").size(12.0).weak());
                    self.updater.ui(ui);
                    switch(ui, &mut self.settings.count_device, crate::counter::SETTING);
                    ui.label(RichText::new(crate::counter::SETTING_HINT).size(12.0).weak());
                });
                        }
                    }
                    ui.add_space(40.0);
                });
            });
        });
        ctx.data_mut(|d| d.insert_temp(page_id, page));
        if close {
            self.settings_open = false;
        }
    }
}

fn font_picker(ui: &mut egui::Ui, font: &mut UiFont) {
    let system = crate::uifont::system_family().unwrap_or_else(|| "Inter".into());
    let label = |f: &UiFont| match f {
        UiFont::Own => "Each app's own".to_string(),
        UiFont::System => format!("System font ({system})"),
        UiFont::Inter => "Inter".to_string(),
        UiFont::Family(name) => name.clone(),
    };
    egui::ComboBox::from_id_salt("ui-font")
        .selected_text(label(font))
        .width(240.0)
        .height(360.0)
        .show_ui(ui, |ui| {
            for choice in [UiFont::System, UiFont::Inter, UiFont::Own] {
                let text = label(&choice);
                ui.selectable_value(font, choice, text);
            }
            ui.separator();
            for family in crate::uifont::families() {
                let choice = UiFont::Family(family.clone());
                ui.selectable_value(font, choice, family);
            }
        });
}
