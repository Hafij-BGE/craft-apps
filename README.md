# Reefora Writer, Slides and Sheets

**Reefora Writer**, **Reefora Slides** and **Reefora Sheets** (earlier Craft Word, Craft PowerPoint and Craft
Excel) as three separate desktop apps (Linux .deb), built from
ArtCraft's [WordCraft](https://github.com/storytold/wordcraft),
[DeckCraft](https://github.com/storytold/deckcraft) and
[GridCraft](https://github.com/storytold/gridcraft) (MIT or Apache-2.0).

Each app has: document tabs (Settings › Window › Document tabs turns them off), Ask AI (F1: chat
and a Web tab, one sign-in shared by all three), the Craft right-click menu, Read aloud with Piper
voices, a font bar and one shared set of fonts (`craft-apps-fonts`).

Craft Suite (the same apps in one tabbed window) stays a separate project.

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
