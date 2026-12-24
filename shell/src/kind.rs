//! What a tab holds: one of the apps, or one of the suite's own pages.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Word,
    Deck,
    Grid,
    /// Markd tabs were removed: an old settings file's "Mark" reads as Home (and drops out of the
    /// app order, `Settings::sanitize`).
    #[serde(alias = "Mark")]
    Home,
    Settings,
}

impl Kind {
    /// The app this build is.
    #[cfg(feature = "word")]
    pub const THIS: Kind = Kind::Word;
    #[cfg(feature = "slide")]
    pub const THIS: Kind = Kind::Deck;
    #[cfg(feature = "sheet")]
    pub const THIS: Kind = Kind::Grid;

    pub const APPS: [Kind; 3] = [Kind::Word, Kind::Deck, Kind::Grid];

    pub fn is_app(self) -> bool {
        Kind::APPS.contains(&self)
    }

    /// The app's name.
    pub fn app_name(self) -> &'static str {
        match self {
            Kind::Word => "Reefora Writer",
            Kind::Deck => "Reefora Slides",
            Kind::Grid => "Reefora Sheets",
            Kind::Home => "Home",
            Kind::Settings => "Settings",
        }
    }

    /// The app's name at the developer's counter (src/counter.rs).
    pub fn counter_id(self) -> &'static str {
        match self {
            Kind::Word => "reefora-writer",
            Kind::Deck => "reefora-slides",
            _ => "reefora-sheets",
        }
    }

    /// What the app makes, for the Home page and menus.
    pub fn noun(self) -> &'static str {
        match self {
            Kind::Word => "Document",
            Kind::Deck => "Presentation",
            Kind::Grid => "Spreadsheet",
            Kind::Home => "Home",
            Kind::Settings => "Settings",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Kind::Word => "Word processor: .docx, .doc, .odt, .rtf, .md, .html, .txt",
            Kind::Deck => "Presentations: .pptx, templates and slideshows",
            Kind::Grid => "Spreadsheets: .xlsx, .xlsm, .xlsb, .ods, .csv, .tsv",
            Kind::Home => "",
            Kind::Settings => "",
        }
    }

    /// The command-line names `--new <name>` accepts.
    pub fn from_cli(name: &str) -> Option<Kind> {
        match name.to_ascii_lowercase().as_str() {
            "word" | "wordcraft" | "document" | "doc" | "docx" => Some(Kind::Word),
            "deck" | "deckcraft" | "slide" | "presentation" | "slides" | "ppt" | "pptx" => Some(Kind::Deck),
            "grid" | "gridcraft" | "spreadsheet" | "sheet" | "excel" | "xlsx" => Some(Kind::Grid),
            "home" => Some(Kind::Home),
            "settings" => Some(Kind::Settings),
            _ => None,
        }
    }

    /// The file extensions each app opens (from the MIME types its upstream package registers).
    /// Markdown opens in Word (WordCraft reads and writes it).
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Kind::Word => &["docx", "docm", "dotx", "dotm", "doc", "dot", "odt", "rtf", "md", "markdown", "tex", "html", "htm", "txt"],
            Kind::Deck => &["pptx", "potx", "ppsx", "deckcraft"],
            Kind::Grid => &["xlsx", "xlsm", "xlsb", "ods", "csv", "tsv"],
            Kind::Home | Kind::Settings => &[],
        }
    }

    /// The app that opens `path`, by its extension.
    pub fn for_path(path: &str) -> Option<Kind> {
        let ext = std::path::Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
        Kind::APPS.into_iter().find(|k| k.extensions().contains(&ext.as_str()))
    }

    /// The app's icon at 256 px, for the window and the Settings page.
    pub fn logo_png(self) -> &'static [u8] {
        match self {
            Kind::Word => include_bytes!("../../assets/hicolor/256x256/apps/craft-suite-word.png"),
            Kind::Deck => include_bytes!("../../assets/hicolor/256x256/apps/craft-suite-slide.png"),
            Kind::Grid => include_bytes!("../../assets/hicolor/256x256/apps/craft-suite-sheet.png"),
            Kind::Home | Kind::Settings => include_bytes!("../../assets/hicolor/256x256/apps/craft-suite.png"),
        }
    }

    /// The app's icon as SVG.
    pub fn logo_svg(self) -> &'static str {
        match self {
            Kind::Word => include_str!("../../assets/hicolor/scalable/apps/craft-suite-word.svg"),
            Kind::Deck => include_str!("../../assets/hicolor/scalable/apps/craft-suite-slide.svg"),
            Kind::Grid => include_str!("../../assets/hicolor/scalable/apps/craft-suite-sheet.svg"),
            Kind::Home | Kind::Settings => include_str!("../../assets/hicolor/scalable/apps/craft-suite.svg"),
        }
    }

    pub fn icon_png(self) -> &'static [u8] {
        match self {
            Kind::Word => include_bytes!("../../assets/hicolor/64x64/apps/craft-suite-word.png"),
            Kind::Deck => include_bytes!("../../assets/hicolor/64x64/apps/craft-suite-slide.png"),
            Kind::Grid => include_bytes!("../../assets/hicolor/64x64/apps/craft-suite-sheet.png"),
            Kind::Home | Kind::Settings => include_bytes!("../../assets/hicolor/64x64/apps/craft-suite.png"),
        }
    }

    pub fn large_icon_png(self) -> &'static [u8] {
        match self {
            Kind::Word => include_bytes!("../../assets/hicolor/128x128/apps/craft-suite-word.png"),
            Kind::Deck => include_bytes!("../../assets/hicolor/128x128/apps/craft-suite-slide.png"),
            Kind::Grid => include_bytes!("../../assets/hicolor/128x128/apps/craft-suite-sheet.png"),
            Kind::Home | Kind::Settings => include_bytes!("../../assets/hicolor/128x128/apps/craft-suite.png"),
        }
    }
}
