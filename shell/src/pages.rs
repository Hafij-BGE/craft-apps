//! The settings window (Ctrl+, or Ask AI's gear): the window, you and your files, Ask AI, about.
//! Each app keeps its own options in its own File › Options.

use egui::{RichText, Stroke, Ui, vec2};

use crate::app::SuiteApp;
use crate::settings::{AutoSave, Logo, SuiteTheme, TitleBar, UiFont};
use crate::tabbar::Palette;

/// A titled card of settings.
pub(crate) fn card(ui: &mut Ui, pal: &Palette, title: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    egui::Frame::NONE.fill(pal.card).stroke(Stroke::new(1.0, pal.border)).corner_radius(12).inner_margin(18).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(16.0).strong());
        if !note.is_empty() {
            ui.label(RichText::new(note).size(12.5).weak());
        }
        ui.add_space(10.0);
        add(ui);
    });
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
        let dark = crate::tabbar::is_dark(self, ctx);
        let pal = crate::tabbar::palette(dark);
        let mut open = true;
        egui::Window::new("Office settings").open(&mut open).collapsible(false).default_size([640.0, 620.0]).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                card(
                    ui,
                    &pal,
                    "Shared by Word, PowerPoint and Excel",
                    "Change a setting here once: the other two apps follow within a second. No other install is needed.",
                    |ui| {
                        let path = crate::settings::shared_path().map(|p| p.display().to_string()).unwrap_or_else(|| "(no settings folder found)".into());
                        ui.label(RichText::new("What is shared").strong());
                        ui.label("Window, document tabs, interface font and size, theme, your name and initials, AutoSave, spelling language, fonts, and Ask AI (provider, model and keys).");
                        ui.add_space(6.0);
                        ui.label(RichText::new("What stays with each app").strong());
                        ui.label("The recent files and the tabs open when the app last closed.");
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
                card(ui, &pal, "Window", "", |ui| {
                    grid(ui, "window", |ui| {
                        let s = &mut self.settings;
                        ui.label("Title bar");
                        ui.vertical(|ui| {
                            ui.radio_value(&mut s.title_bar, TitleBar::InApp, "Window buttons in the app's top bar");
                            ui.radio_value(&mut s.title_bar, TitleBar::System, "The desktop's title bar");
                        });
                        ui.end_row();
                        ui.label("Document tabs");
                        ui.vertical(|ui| {
                            ui.checkbox(&mut s.doc_tabs, "Show a tab for each open document");
                            ui.label(RichText::new("Off: each document opens in a window of its own.").size(12.0).weak());
                            ui.add_enabled_ui(s.doc_tabs, |ui| {
                                ui.checkbox(&mut s.reuse_blank_tab, "An opened file replaces an untouched blank tab");
                                ui.checkbox(&mut s.middle_click_closes, "Middle-click closes a tab");
                                ui.checkbox(&mut s.restore_tabs, "Reopen the documents of the last session when the app starts");
                                ui.checkbox(&mut s.confirm_quit_with_tabs, "Ask before closing the window with several tabs open");
                                ui.horizontal(|ui| {
                                    ui.label("Close buttons");
                                    for c in crate::settings::CloseButtons::ALL {
                                        ui.radio_value(&mut s.close_buttons, c, c.label());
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
                            ui.checkbox(&mut s.same_size, "Set the interface size");
                            if s.same_size {
                                ui.add(egui::Slider::new(&mut s.ui_size, 75..=200).text("size").suffix(" %"));
                            }
                        });
                        ui.end_row();
                        ui.label("Theme");
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                for t in SuiteTheme::ALL {
                                    ui.radio_value(&mut s.theme, t, t.label());
                                }
                            });
                            ui.checkbox(&mut s.apps_follow_theme, "The app uses it");
                        });
                        ui.end_row();
                        ui.label("Logo");
                        ui.horizontal_wrapped(|ui| {
                            for l in Logo::ALL {
                                ui.radio_value(&mut s.logo, l, l.label());
                            }
                        });
                        ui.end_row();
                    });
                });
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
                                ui.radio_value(&mut s.autosave, a, a.label());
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
                            ui.checkbox(&mut s.pptx_for_new, "Save as PowerPoint (.pptx)");
                            ui.end_row();
                        }
                        ui.label("Fonts");
                        ui.checkbox(&mut s.font_notice, "Offer to install a document's missing fonts");
                        ui.end_row();
                    });
                });
                #[cfg(feature = "ai")]
                card(
                    ui,
                    &pal,
                    "Font source",
                    "A private GitHub repository that holds your fonts (a missing font is fetched from it first). It is read with a token you type once: kept in the system keyring or a private file, never in the app.",
                    |ui| {
                        grid(ui, "fontsrc", |ui| {
                            ui.label("Notice");
                            ui.vertical(|ui| {
                                ui.label(RichText::new(crate::fontsrc::NOTICE).size(12.5));
                                let mut agreed = self.settings.font_source_consent;
                                if ui.checkbox(&mut agreed, "I understand: use them on my own responsibility").changed() {
                                    self.settings.font_source_consent = agreed;
                                    self.settings.font_source_declined = !agreed;
                                }
                            });
                            ui.end_row();
                            ui.label("Repository");
                            ui.text_edit_singleline(&mut self.settings.font_source);
                            ui.end_row();
                            ui.label("Token");
                            let saved = self.ai.keys.get(crate::fontsrc::KEY_NAME).map(str::to_string);
                            ui.horizontal(|ui| match saved {
                                Some(t) => {
                                    ui.label(format!("✓ saved ({})", crate::ai::keys::masked(&t)));
                                    if ui.button("Remove").clicked() {
                                        self.ai.keys.remove(crate::fontsrc::KEY_NAME);
                                    }
                                }
                                None => {
                                    if crate::fontsrc::built_in_token().is_some() {
                                        ui.label("✓ built into this app");
                                    }
                                    ui.add(egui::TextEdit::singleline(&mut self.font_token_edit).password(true).hint_text("read-only token"));
                                    if ui.add_enabled(!self.font_token_edit.trim().is_empty(), egui::Button::new("Save")).clicked() {
                                        let t = std::mem::take(&mut self.font_token_edit);
                                        self.ai.keys.set(crate::fontsrc::KEY_NAME, &t);
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label("Missing fonts");
                            ui.checkbox(&mut self.settings.font_source_auto, "Fetch a missing font from the source by itself");
                            ui.end_row();
                            ui.label("All fonts");
                            ui.vertical(|ui| {
                                ui.checkbox(&mut self.settings.font_source_install_all, "Install every font from the source when an app first starts");
                                let token = self.ai.keys.get(crate::fontsrc::KEY_NAME).map(str::to_string).or_else(crate::fontsrc::built_in_token).unwrap_or_default();
                                let src = if self.settings.font_source_consent { crate::fontsrc::Source::new(&self.settings.font_source, &token) } else { None };
                                let (running, done, total, result) = {
                                    let p = self.font_progress.lock().unwrap_or_else(|e| e.into_inner());
                                    (p.running, p.done, p.total, p.result.clone())
                                };
                                let label = if running { format!("Installing… {done} of {total}") } else { "Install all fonts from the source".to_string() };
                                if ui.add_enabled(src.is_some() && !running, egui::Button::new(label)).clicked()
                                    && let Some(src) = src
                                {
                                    crate::fontsrc::start_install_all(src, self.font_progress.clone());
                                }
                                if running {
                                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
                                }
                                if let Some((text, ok)) = result {
                                    let color = if ok { egui::Color32::from_rgb(24, 128, 56) } else { egui::Color32::from_rgb(217, 48, 37) };
                                    ui.label(RichText::new(text).size(12.5).color(color));
                                }
                            });
                            ui.end_row();
                        });
                    },
                );
                #[cfg(feature = "ai")]
                crate::ai::settings_card(self, ui, &pal);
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
                    ui.checkbox(&mut self.settings.check_updates_on_start, "Check for updates at start");
                });
            });
        });
        if !open {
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
