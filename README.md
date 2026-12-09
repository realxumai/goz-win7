<div align="center">

<img src="assets/icon.svg" width="96" height="96" alt="goz-win7 icon: a green asterisk">

# goz-win7

**A Windows 7 SP1 x64 fork of [goz-gui](https://github.com/mustafaahci/goz-gui), powered by the [goz-win7 engine](https://github.com/realxumai/goz-win7-engine), a fork of [goz](https://github.com/mustafaahci/goz).**

[**简体中文**](README.zh-CN.md) | English

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows 7 SP1 x64](https://img.shields.io/badge/platform-Windows%207%20SP1%20x64-0078D6.svg)](#requirements)
[![Rust](https://img.shields.io/badge/rust-1.94%2B-orange.svg)](Cargo.toml)
[![Release](https://img.shields.io/github/v/release/realxumai/goz-win7?label=release)](https://github.com/realxumai/goz-win7/releases/latest)

</div>

goz-win7 is an unofficial, portable Windows 7 SP1 x64 fork of **goz-gui** and its **goz** engine. It is not affiliated with or endorsed by the upstream authors; the original MIT copyright, license and attribution are kept (see [NOTICE](NOTICE) and [LICENSE](LICENSE)). The three programs are renamed: `goz-win7-gui.exe` (this desktop app), `goz-win7.exe` (the `es.exe`-style CLI) and `goz-win7d.exe` (the indexing service). The service is `goz-win7` and links use the `goz-win7:` scheme.

Type a few letters and every matching file and folder appears as you type, in a window that looks, works and keeps its settings like voidtools Everything 1.5.

Download the portable zip from [Releases](https://github.com/realxumai/goz-win7/releases/latest).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/hero-light.png">
  <img src="docs/images/hero-light.png" alt="goz-win7-gui searching for c:\demo\ summer: 33 photos, documents, music files and folders, with the matches in bold and the selected photo in the Preview pane">
</picture>

## Highlights

- **Instant.** goz-win7d answers from its in-memory index while you type. Results go into a virtual list that fetches rows 1,024 at a time, so a million matches scroll as smoothly, and cost as little memory, as ten.
- **Native and small.** Plain Win32 and the common controls in Rust: no UI framework, no web view, no runtime to install. One exe of about 5 MB that idles at about 6 MB of private memory.
- **Everything 1.5's search syntax.** Wildcards, path terms, `ext:`, `size:`, `dm:` and, with goz-win7d v0.7.0, OR (`a|b`), NOT (`!draft`), groups, modifiers and macros. `content:` searches inside files, read by goz-win7-gui under your own account.
- **Everything's window.** Tabs and windows, Folders, Filters and Bookmarks sidebars, a Preview pane (pictures, text and Windows' preview handlers), thumbnail views, Explorer's context menu, Advanced Rename with undo, and Everything file lists (`.efu`) with an editor.
- **Live.** New, changed and deleted files appear without searching again, and the scroll position and selection stay. goz-win7d v0.7.0 says when something changed; with an older goz-win7d the results refresh every 2 seconds.
- **Keyboard-first.** Everything's shortcuts, each one rebindable in Options → Keyboard, plus global hotkeys, a tray icon, a taskbar jump list and `goz-win7:` links.
- **At home on Windows 7.** Uses the classic shell theme, scales to the system DPI, lets you choose the fonts and colours of every part, and tells screen readers about the parts it draws itself. Windows 10/11 features that need newer APIs (per-monitor v2 DPI, dark mode) are documented in [docs/WIN7.md](docs/WIN7.md).
- **Reads Everything's files.** Settings use Everything 1.5's INI keys, and its `Bookmarks.csv`, `Filters.csv`, `Search History.csv`, `Run History.csv` and `Session.json` can be imported or copied over.

## Screenshots

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/thumbnails.png"><img src="docs/images/thumbnails.png" alt="Large thumbnails view showing 90 photos as a grid, dark theme"></a>
      <br><sub>Large thumbnails: <code>c:\demo\photos\ ext:jpg</code> as a grid of 90 photos.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/syntax.png"><img src="docs/images/syntax.png" alt="A search using OR, NOT, ext: and dm: with 18 results, light theme"></a>
      <br><sub>Everything 1.5's syntax: <code>report|invoice !draft ext:pdf;xlsx dm:thisyear</code>, with OR, NOT, <code>ext:</code> and <code>dm:</code>.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/sidebars.png"><img src="docs/images/sidebars.png" alt="Filters and Bookmarks sidebars beside the results, with a text preview of a Rust source file, light theme"></a>
      <br><sub>Filters and Bookmarks sidebars, and the text preview of a source file.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/options.png"><img src="docs/images/options.png" alt="The Options dialog on its Indexes page, dark theme"></a>
      <br><sub>Options → Indexes: goz-win7d's index options, read from and applied to goz-win7d.</sub>
    </td>
  </tr>
</table>

## Requirements

- **Windows 7 SP1, 64-bit**, with KB2670838 (Platform Update). See [docs/WIN7.md](docs/WIN7.md) for the exact requirements, install, service commands and known differences.
- **goz-win7d**, the bundled search service, installed and running. The portable zip contains all three programs; run `goz-win7d.exe install` in an elevated terminal, or choose **Tools → Install goz-win7 Service** in the GUI and approve the UAC prompt. It registers the auto-start Windows service and starts it.

The bundled engine is goz v0.7.0: change notifications, folder sizes, sorting by Date Created, Date Accessed, Attributes and Date Recently Changed, Options → Indexes, and Everything 1.5's OR, NOT and groups. goz-win7-gui asks goz-win7d what it supports, so an older daemon still works for everything else.

## Install

Download the portable zip (`goz-win7-vX.Y.Z-win7-x64.zip`) from this repository's Releases page, then:

1. Unzip it anywhere. It contains `goz-win7-gui.exe`, `goz-win7.exe`, `goz-win7d.exe`, `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.txt`, `README.md` and `WIN7.md`.
2. Run `goz-win7-gui.exe`. Without the service it shows *"goz-win7 service is not installed"*.
3. Install the service: choose **Tools → Install goz-win7 Service** in the GUI (Windows asks for elevation), or run `goz-win7d.exe install` from an elevated command prompt. It is idempotent; on upgrade it refreshes the service path. `goz-win7d.exe status` reports `Running` / `Stopped` / `NotInstalled`.

Settings go to `%APPDATA%\goz-win7-gui`; to keep them next to the exe instead, put a `goz-win7-gui.ini` containing `app_data=0` beside it. `SHA256SUMS.txt` lists the archive checksum; compare it with `Get-FileHash <file>` in PowerShell.

> [!NOTE]
> The binaries are not code-signed yet, so Windows may say "Windows protected your PC". Choose **More info → Run anyway**. For the zip, you can instead right-click it → Properties → **Unblock** before extracting.

There is **no MSI** and no Programs-and-Features entry: the delivery is the portable zip plus `goz-win7d.exe install/uninstall` (ADR-5). Close goz-win7 before upgrading. `goz-win7d.exe uninstall` stops and deletes the service; your settings in `%APPDATA%\goz-win7-gui` and the per-user integration items (start with Windows, Explorer verbs, `goz-win7:` links, `.efu` association, shortcuts) remain until you turn them off in Options → General.

## Quick start

Start goz-win7-gui and type: the results follow every keystroke. Words must all appear in the name, in any order and any case. A few keys to start with (the full list is in [Keyboard shortcuts](docs/KEYBOARD.md)):

| Key | Action |
| --- | --- |
| Up / Down | Move through the results without leaving the search box |
| Enter | Open the selected result (from the search box, the first Enter selects the result you open most often) |
| Ctrl+Enter | Open the containing folder with the item selected |
| Ctrl+Shift+C | Copy the full path |
| F2 | Rename in place (Advanced Rename when several rows are selected) |
| Ctrl+T / Ctrl+W | New tab / close the tab |
| Alt+P | Show or hide the Preview pane |
| Ctrl+Shift+2 / Ctrl+Shift+6 | Large thumbnails / back to details |
| Ctrl+D | Bookmark the search |
| Ctrl+P | Options |

Some searches to try:

| Search | Finds |
| --- | --- |
| `report ext:pdf;docx` | PDF and Word files with "report" in the name |
| `C:\Projects\ *.rs` | Rust source files anywhere under `C:\Projects` |
| `size:>100mb dm:thisyear` | Files over 100 MB modified this year |
| `invoice\|receipt !draft` | Invoices or receipts, but no drafts (goz-win7d v0.7.0 or newer) |
| `*.txt content:"to do"` | Text files that contain "to do" (read by goz-win7-gui, not by goz-win7d) |

Help → Search Syntax lists everything the search box accepts; goz-win7's README has the [full syntax](https://github.com/realxumai/goz-win7-engine#search-syntax).

## How it works

goz-win7-gui talks to goz-win7d over its named pipe with goz-win7's own protocol crates, after checking that the pipe belongs to the elevated goz-win7 service. It asks goz-win7d only for what goz-win7d lists in its greeting, so one goz-win7-gui works with goz-win7d v0.6.0 and v0.7.0 alike. goz-win7d indexes file names, sizes and dates, never contents: `content:` searches are read by goz-win7-gui itself, under your own account. More in the [feature reference](docs/FEATURES.md#how-it-works).

## Documentation

- [Feature reference](docs/FEATURES.md): every menu, pane, dialog, option and settings file, in detail.
- [Keyboard shortcuts](docs/KEYBOARD.md): all the default keys.
- [Building](docs/BUILDING.md): building from source and the portable release.
- [Testing](docs/TESTING.md): the checks, and the test hooks that keep a build under test away from your own files and settings.
- [Changelog](CHANGELOG.md)

## Building from source

You need the pinned toolchain in `rust-toolchain.toml` (nightly with `rust-src`) and the MSVC linker. Clone this repository with the engine checkout beside it as `../goz` (both on the `win7` branch), then:

```
cargo build --release --target x86_64-win7-windows-msvc -Z build-std=std,panic_abort
```

This produces `target\x86_64-win7-windows-msvc\release\goz-win7-gui.exe` with the C runtime linked in. The full Win7 build, import gate and portable zip commands are in [docs/WIN7.md](docs/WIN7.md) and [docs/BUILDING.md](docs/BUILDING.md).

## Contributing

Issues and pull requests are welcome. Before you open a pull request, run the checks CI runs:

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

When you try a change by hand, point `GOZ_GUI_DATA_DIR` and `GOZ_GUI_REG_ROOT` at test locations so the build you are testing leaves your own settings and registry alone; [docs/TESTING.md](docs/TESTING.md) lists every test hook.

## License

The original work is Copyright (c) 2026 Mustafa Ahci and licensed under the [MIT License](LICENSE); that copyright and license text are kept unchanged. Modifications are Copyright (c) 2026 goz-win7 contributors and released under the same MIT terms. See [NOTICE](NOTICE) for the fork attribution and [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) for the statically linked Rust crates.

goz-win7 is an independent, unofficial fork: it is not affiliated with or endorsed by the upstream authors or by voidtools. Everything is a product of voidtools.
