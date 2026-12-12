# Craft Apps

**Word**, **PowerPoint** and **Excel** as three separate desktop apps (Linux .deb), built from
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

## Build

```bash
packaging/build-deb.sh            # all three apps + fonts, into dist/
packaging/build-deb.sh word       # one app
```

Install `craft-apps-fonts` first (the apps depend on it); App Hub does it for you.
Created by Md. Hafijur Rahman.

## Release

```bash
./scripts/release.sh 1.1      # version, tag, Linux .deb and Windows installers, all built on GitHub
```

### The font source (Microsoft fonts)

Apps can fetch missing fonts from a **private** repository of the owner's own Windows fonts. Those fonts are
Microsoft's and protected by copyright: they are not in this repository, not in any release, and never will be.
Public builds carry no access to them. The apps ask every user to accept a warning (use on your own
responsibility) before the source is ever used. `./scripts/set-font-token.sh` stores the owner's read-only
token outside the repository, for builds the owner makes for themselves.
