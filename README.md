# Reefora Writer, Slides and Sheets

**Reefora Writer**, **Reefora Slides** and **Reefora Sheets** (earlier Craft Word, Craft PowerPoint and Craft
Excel) as three separate desktop apps for Linux and Windows, built from
ArtCraft's [WordCraft](https://github.com/storytold/wordcraft),
[DeckCraft](https://github.com/storytold/deckcraft) and
[GridCraft](https://github.com/storytold/gridcraft) (MIT or Apache-2.0).

Each app has: document tabs (Settings › Window › Document tabs turns them off), Ask AI (F1: chat
and a Web tab, one sign-in shared by all three), the Craft right-click menu, Read aloud with Piper
voices, a font bar and one shared set of fonts (`craft-apps-fonts`).

Craft Suite (the same apps in one tabbed window) stays a separate project.

## Reefora Writer

<img src="docs/screenshots/writer.webp" alt="Reefora Writer" width="860">

Reefora Writer is a word processor for letters, reports, school papers and CVs. It opens the Word documents people send you and saves them in the same format. It also handles OpenDocument, RTF, plain text and Markdown.

The window looks familiar: a ribbon with fonts, styles, tables, pictures, references and review tools, a ruler, and page view with zoom. Several documents stay open in tabs.

- **Opens common formats**: Word (.docx), OpenDocument (.odt), .rtf, .txt and Markdown.
- **Saves back to Word**: Keep working on the same file with people who use other programs. PDF export is included.
- **Full ribbon**: Styles, tables, pictures, page layout, references, comments and review.
- **Document tabs**: Keep several documents open in one window, or turn tabs off.
- **Ask AI**: Press F1 to ask about your text, with your own account or key.
- **Read aloud**: Natural voices that work offline once downloaded.
- **Shared fonts**: One set of free fonts for all three office apps, and you can add your own from a zip file.
- **Pen on Android**: Write and draw with a stylus while fingers scroll.
- **Works offline**: Documents never leave your device by themselves.
- **Light and dark**: Follows your system, or choose one.

## Reefora Slides

<img src="docs/screenshots/slides.webp" alt="Reefora Slides" width="860">

Reefora Slides makes presentations. Start with an empty one or open a PowerPoint file, change it, and present it. It saves in the same format, so others can open it in their own program.

Each slide appears in a list at the side, and the ribbon has layouts, text boxes, shapes, pictures, charts, transitions and animations. There is room for speaker notes under every slide.

- **Works with PowerPoint files**: Opens and saves .pptx. The Android app also opens .ppsx slide shows.
- **Presenter view**: See your notes while the audience sees the slide.
- **Design tools**: Layouts, shapes, pictures, charts, quick styles, transitions and animations.
- **Speaker notes**: Write notes under each slide.
- **PDF export**: Share your slides with anyone.
- **Document tabs**: Keep several presentations open in one window.
- **Ask AI**: Press F1 for help with your slides, with your own account or key.
- **Read aloud**: Natural voices that work offline once downloaded.
- **Shared fonts**: The same fonts as Writer and Sheets, and you can add your own.
- **Phone and tablet**: Touch and stylus control on Android.

## Reefora Sheets

<img src="docs/screenshots/sheets.webp" alt="Reefora Sheets" width="860">

Reefora Sheets is for budgets, lists, timetables and calculations. It opens Excel workbooks, shows their formatting and charts, and saves them back in the same format. It also reads OpenDocument and CSV files.

Type a formula and the result updates whenever a number changes. Charts stay linked to the cells they come from. Conditional formatting colours cells or draws bars in them, so you see at once what stands out.

- **Works with Excel files**: Opens and saves .xlsx, .ods and .csv. The Android app handles .xlsx and .csv.
- **Formulas**: Results update as you type.
- **Charts**: Stay linked to the cells they come from.
- **Conditional formatting**: Colours and data bars show what matters.
- **Sort, filter and tables**: Put long lists in order.
- **Number formats**: Money, dates, percentages and your own formats.
- **PDF export**: Share a sheet with someone who only needs to read it.
- **Document tabs**: Keep several workbooks open in one window.
- **Ask AI**: Press F1 for help with a formula or a table, with your own account or key.
- **Stylus on Android**: Pick cells precisely with a pen while fingers scroll.

## Layout

- `apps/<app>/` one cargo workspace per app (own `Cargo.lock`): `word`, `powerpoint`, `excel`
- `shell/src/` window, tabs, settings, Ask AI panel, right-click menu: shared source, built into each app
- `crates/ai-core` egui-free Ask AI core (providers, keys, config); `crates/font-files`, `crates/gallery`
- `upstream/` the three ArtCraft apps as git subtrees, with the Craft Suite changes
- `packaging/build-deb.sh` builds the .deb files; `scripts/check-fixes.sh` checks `docs/FIXES.md`

## Privacy

Once a day the app tells the developer that one more device uses it, so the number of users is known. It sends four things: the app's name, its version, the system and a code. The code is a hash of the app, the month and the device's own machine number, so it cannot be turned back into a device and is a different one every month. No name, account, file or address is sent or stored. A new device waits 24 hours before the first time. Turn it off with **Count this device** in **Settings**; it is one switch for the three apps.

## Build

```bash
packaging/build-deb.sh            # all three apps + fonts, into dist/
packaging/build-deb.sh word       # one app
```

Install `craft-apps-fonts` first (the apps depend on it); Reefora Hub does it for you.
Created by Md. Hafijur Rahman.

## Release

```bash
./scripts/release.sh 1.1      # version, tag, Linux .deb and Windows installers, all built on GitHub
```

### Extra fonts

The apps bring free fonts only. Settings has **Extra fonts**: paste a link (a Google Drive share link or a direct
link to a zip) or import a zip file, and its fonts go into the shared font folder, never twice. No font and no
access to any font is in this repository or in any release; a user asks the developer for a link. Every user
accepts a notice first (import on your own responsibility).
