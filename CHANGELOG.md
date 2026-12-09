# Changelog

All notable changes to goz-win7-gui are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1] - 2026-12-09

### Fixed

- About, Help and Website open the fork's repository instead of the upstream one, and the README's syntax link points to the goz-win7 engine. Upstream attribution stays in NOTICE, LICENSE and past release notes.

## [0.4.0] - 2026-12-06

### Added

- **New Window** in the tray icon's right-click menu (Show Window, New Window, Options, Exit).

### Changed

- A tray click brings the window forward, as notification-area icons conventionally do, instead of hiding a window that is already in front. Everything's `toggle_window_from_tray_icon` (off by default) restores click-to-toggle: a click hides a window on screen and shows a hidden one. A double click opens in either click mode.
- A new settings file starts with run in background, the tray icon, minimize to tray and single-click tray on, as in Everything. A settings file written by an earlier version (all four tray keys 0 and no `toggle_window_from_tray_icon`) gets those defaults once; a file with the toggle key keeps every value as written.

## [0.3.1] - 2026-12-06

Unofficial Windows 7 SP1 x64 fork of [goz-gui](https://github.com/mustafaahci/goz-gui) and the [goz](https://github.com/mustafaahci/goz) engine; not affiliated with or endorsed by the upstream authors. MIT-licensed; see NOTICE. Engine commit `b27fdb3`.

### Fixed

- On Windows 7 the daemon's FILE_LAYOUT bootstrap pass is unsupported, so the ENUM fallback left sizes and dates unknown and `metadata_pending` was never cleared: the status bar kept saying "Reading sizes and dates…" forever and the 大小 / 修改日期 columns stayed blank. The daemon now stats the unresolved FRNs after a build or rebuild, fills the sizes and dates, clears the flag and sums folder sizes, so the columns populate and the status clears.

## [0.3.0] - 2026-12-06

### Changed

- Renamed the fork to **goz-win7**: `goz-win7-gui.exe`, `goz-win7.exe` (CLI) and `goz-win7d.exe` (daemon); service `goz-win7`; pipe `\\.\pipe\goz-win7-v1`; `goz-win7:` URL scheme; `%APPDATA%\goz-win7-gui`; `goz-win7-gui.ini` / `[goz-win7-gui]`; Run value and Explorer verb `goz-win7-gui`; `.efu` ProgID `goz-win7-gui.FileList`; AUMID `goz-win7.<key>`. The upstream names are not used, so the fork can coexist with an upstream install.
- Delivery is portable only: `goz-win7-vX.Y.Z-win7-x64.zip` built by `cargo xtask dist`, installed with `goz-win7d.exe install`. The MSI/WiX path is gone.
- Windows 7 SP1 x64 is the target platform: `x86_64-win7-windows-msvc`, `-Z build-std`, static CRT, PE import gate for Windows 8+ symbols.

### Added

- **Tools → Install goz-win7 Service**: installs or repairs the bundled `goz-win7d.exe` service from the GUI, asking Windows for elevation (UAC) and reporting a failed install. When the service is missing, the not-installed message points to it; Start is disabled until it is installed.
- `NOTICE` (upstream attribution and modification statement) and `THIRD_PARTY_LICENSES.txt` (all statically linked crates), both included in the portable zip.

## [0.2.0] - 2026-11-30

### Added

- Simplified Chinese (`zh-CN`) for the interface, with Options → General → Language (the system's language, English, or Chinese) applied at once: menus, dialogs, the status bar, the panes and Help → Search Syntax. Terms follow Everything 1.5's Chinese; settings values and the files goz-win7-gui keeps stay English.

### Changed

- Every `unsafe` is now in `src/win`, a safe layer over the Win32 API, and the rest of the crate is `#![deny(unsafe_code)]`. Window, dialog and subclass procedures are Rust closures, control messages are typed, and handles, GDI objects, image lists and COM objects are owned. The rules and what the layer trusts are in [docs/WIN.md](docs/WIN.md).

### Fixed

- Another program could crash goz-win7-gui by posting one of its internal messages with a made-up pointer: values sent between goz-win7-gui's threads now travel as tickets the window claims by type, never as pointers.

## [0.1.0] - 2026-11-11

The first release: a native Windows front end for [goz-win7](https://github.com/mustafaahci/goz), the instant NTFS file search engine, with the window, menus, keys and options of Everything 1.5.

### Requirements

- 64-bit Windows 10 or 11.
- goz-win7d, goz-win7's search service, installed and running. goz-win7-gui works with goz-win7d v0.6.0; [goz-win7d v0.7.0 or newer](https://github.com/mustafaahci/goz/releases/latest) is needed for the newest features (see the last item below). goz-win7-gui asks goz-win7d what it supports and does without what it does not.

### Added

- A single exe in Rust on plain Win32 and the common controls: no UI framework, no web view, no runtime to install.
- Talks to goz-win7d over its named pipe with goz-win7's own protocol crates, after checking that the pipe belongs to the elevated service.
- Search as you type in goz-win7's query syntax, in a virtual results list that stays fast and small with millions of matches; match case and match path, filters, sorting, search history, Advanced Search and a find bar.
- Live results: new, changed and deleted files show up without searching again.
- Tabs and multiple windows; details and thumbnail views; zoom; Name, Path, Size, Extension, Type and Date Modified columns.
- Folders, Filters, Bookmarks and Preview panes; bookmarks, run history and a taskbar jump list.
- Work on the results: open, Explorer's context menu, copy, cut and paste, delete, rename in place, Advanced Rename, Copy and Move to Folder, New Folder, Set File Time and Create Shortcut, with undo and redo.
- File lists: open, edit and create Everything file lists (`.efu`, CSV or plain text); export results as EFU, CSV or text.
- A background mode with a tray icon and global hotkeys, one instance per data folder, Everything's command-line switches and `goz-win7:` links.
- Options on Everything's pages, including Start menu, desktop, Explorer and start-with-Windows integration for the current user, keyboard shortcuts, fonts and colours.
- Follows the system's light or dark theme and per-monitor DPI, and tells screen readers about the parts it draws itself.
- `content:` searches file contents, read by goz-win7-gui under the user's own account.
- Settings in `%APPDATA%\goz-win7-gui`, or beside the exe for portable use (a `goz-win7-gui.ini` there with `app_data=0`).
- With goz-win7d v0.7.0 or newer: live results from goz-win7d's change notifications instead of polling; Date Created, Date Accessed, Attributes and Date Recently Changed columns and sorting by them; folder sizes; Options → Indexes; and Everything 1.5's search syntax (OR, NOT, groups, modifiers, macros), with `content:` terms anywhere in it.

[Unreleased]: https://github.com/realxumai/goz-win7/compare/v0.4.1...HEAD
[0.4.1]: https://github.com/realxumai/goz-win7/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/realxumai/goz-win7/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/realxumai/goz-win7/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/realxumai/goz-win7/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/mustafaahci/goz-gui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/mustafaahci/goz-gui/releases/tag/v0.1.0
