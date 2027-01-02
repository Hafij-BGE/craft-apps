# Changelog

Newest first. A heading is `## <version> · <date>`; each line starts with New, Improved, Fixed or Removed. Each release's notes on GitHub show its own entry and the two before it.

## 1.21 · 2027-01-02

- Improved: Writer, Slides and Sheets are updated with the latest WordCraft, DeckCraft and GridCraft.
- New: in Writer, **Home**, **Bullets** has **Define New Bullet** and **Change List Level**. Your own bullets stay in the list for next time.
- New: in Sheets, you can choose the column width new workbooks start with.
- Improved: in Writer, page numbers you insert while **Track Changes** is on are marked as a change.
- Improved: in Writer, Enter starts a new line in a reply to a comment.
- Improved: in Sheets, Hindi and Gujarati text shows properly in PDF files, instead of as boxes, when a font for it is installed.
- Fixed: in Writer, a heading keeps its style when you paste text in front of it.
- Fixed: in Slides, pasted slides join the section you paste them into, and copied slides keep their comments.
- Fixed: in Slides, **Pause** and **Reset** work in Presenter View while all slides are shown.
- Fixed: in Sheets, a filter is applied again after you sort.

## 1.20 · 2026-12-28

- Fixed: in Writer, a figure caption in a text box stays below its picture instead of running off the page beside it. The text after it follows, as in Microsoft Word.
- Fixed: on Windows, menus and buttons use the Windows font, Segoe UI, and **Settings** lists the fonts you have installed.
- Fixed: the **Settings** button shows its name on one line.

## 1.19 · 2026-12-27

- New: a pop-up tells you when a new version is out. On Ubuntu and Debian it installs it when you press **Update**. You can skip a version, or turn the daily check off in **Settings**.
- Fixed: **Settings** shows the right version, without "development build".
- Improved: texts about the other apps use their new names, such as Reefora PDF.

## 1.18 · 2026-12-24

- New: each app counts how many devices use it. Once a day it sends its version, the system and a code that changes every month, no name and no documents. Turn it off with **Count this device** in **Settings**.

## 1.17 · 2026-12-24

- New: the apps have new names. Word is now **Reefora Writer**, PowerPoint is **Reefora Slides** and Excel is **Reefora Sheets**. Searching for the old names still finds them.
- Improved: the icon you know stays, with a small coral added.
- Improved: this update installs over the old version. Your settings, recent files, fonts and documents stay as they are.

## 1.16 · 2026-12-22

- Fixed: **What's new** is readable in light and dark mode in Word and PowerPoint. It is a compact card again, long lines wrap, and it shows the right version.
- Fixed: messages, save questions and lists opened from **Settings** use clear text in light and dark mode.
- Improved: stronger text and full-size pill buttons in **Settings**.

## 1.15 · 2026-12-22

- Improved: Word, PowerPoint and Excel now follow the latest upstream editors (WordCraft, DeckCraft and GridCraft as of 22 December 2026), with their newest features and fixes.
- Fixed: Word's Home tab shows one font box, not two.

## 1.14 · 2026-12-15

- Fixed: the Flatpak packages build again.

## 1.13 · 2026-12-15

- Fixed: the Flatpak packages no longer need the full GNOME developer kit to build.

## 1.12 · 2026-12-14

- Improved: the shared fonts come inside each .deb and .rpm package, so one download is enough. They are installed once and updated only by a newer version.

## 1.11 · 2026-12-14

- New: packages for Fedora (.rpm) and Flatpak.

## 1.10 · 2026-12-14

- Fixed: on Wayland, a minimized window comes back to the front when you open another file.

## 1.9 · 2026-12-14

- Fixed: opening another file brings the minimized window back at once, with the file in a new tab.

## 1.8 · 2026-12-14

- Fixed: the title-bar **Settings** button is centred in the row, level with Ask AI and the other buttons.
- Fixed: a file opened from outside raises the window quietly, without the desktop's "is ready" popup.

## 1.7 · 2026-12-14

- New: a file opened while the app is running opens as a **new tab** in that window, not a new window. Turn tabs off in Settings to get a window per file (and no tab bar at all).
- Improved: **Settings** has a new look: logo, pill-shaped menu and buttons, toggle switches and a header card.
- Fixed: the **Settings** button in the title bar is readable in light and dark mode.

## 1.6 · 2026-12-13

- Fixed: the **Settings** button in the title bar is clearly readable in light mode.

## 1.5 · 2026-12-13

- Improved: **Settings** is now a full-screen page with a side menu (Overview, Window and theme, You and your files, Fonts, Ask AI, About). Close it with the Close button or Esc.
- Fixed: scrolling (or zooming with Ctrl + wheel) in Settings no longer moves the document behind it.

## 1.4 · 2026-12-13

- Fixed: the **Settings** button in Word's title bar no longer sits under the Discord button.
- Fixed: the Office settings window is readable in every theme.
- New: **What's new** is also in Office settings, and each change of the newest release has a red NEW tag for 3 days.
- Fixed: scrolling in the Office settings window no longer scrolls the document behind it.

## 1.3 · 2026-12-13

- New: a **What's new** card shows once after an update, with this version's changes and the two before it. Close it with Got it or Esc; it shows only once for all three apps.
- New: every release now has a changelog, here and on its GitHub page.

## 1.2 · 2026-12-13

- Improved: Office settings is easy to reach: a **Settings** button in the title row (next to Ask AI), an **Office settings** row under Options in each app's File menu, and **Ctrl+,**. The Ask AI panel has a Settings button too.

## 1.1 · 2026-12-12

- Improved: Word, PowerPoint and Excel now follow the latest upstream editors (new features and fixes from Wordcraft, Deckcraft and Gridcraft).
- New: **Office settings** window shared by all three apps (what is shared, what stays per app, where the file is, Copy path).
- New: **Extra fonts**: import fonts from a zip file or paste a link (a Google Drive share link works). Fonts you already have are not added again; they go into the shared font folder. You accept a notice first (import on your own responsibility).
- New: Word, PowerPoint and Excel can be installed and updated from App Hub for Windows.

## 1.0 · 2026-12-12

- New: first release: Word, PowerPoint and Excel as three separate apps (Linux .deb, Windows installer and zip).
- New: shared settings file for the three apps, Ask AI, tabs under the ribbon, free fonts package.
