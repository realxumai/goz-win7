# goz-win7 on Windows 7 SP1

This branch (`win7`) ships goz-win7-gui v0.4.0 + goz-win7 v0.7.0 built for
`x86_64-win7-windows-msvc` (Tier-3 target, `-Z build-std`, static CRT).
Win7 support is a fork feature: the upstream READMEs still list Windows
10/11 only.

## Renamed from goz / goz-gui

This fork uses its own names so it can coexist with an upstream install:

| Old (upstream) | New (this fork) |
| --- | --- |
| `goz.exe` | `goz-win7.exe` |
| `goz-gui.exe` | `goz-win7-gui.exe` |
| `gozd.exe` | `goz-win7d.exe` |
| service `goz` | service `goz-win7` |
| `\\.\pipe\goz-v1` | `\\.\pipe\goz-win7-v1` |
| `goz:` links | `goz-win7:` links |
| `%APPDATA%\goz-gui` | `%APPDATA%\goz-win7-gui` |
| `goz-gui.ini` / `[goz-gui]` | `goz-win7-gui.ini` / `[goz-win7-gui]` |
| `HKCU\...\Run` value, Explorer verb `goz-gui` | `goz-win7-gui` |
| `.efu` ProgID `goz-gui.FileList` | `goz-win7-gui.FileList` |
| AUMID `goz.<key>` | `goz-win7.<key>` |
| `%SystemRoot%\Logs\goz\gozd.ini` | `%SystemRoot%\Logs\goz-win7\goz-win7d.ini` |

The old service is not removed automatically (different service name). If
you had the upstream build installed, run its `gozd.exe uninstall` once
before or after installing this one. Settings are not migrated: the fork
starts with its own `%APPDATA%\goz-win7-gui` folder.

## Requirements

- **Windows 7 SP1, 64-bit.** 32-bit Windows is not supported.
- **KB2670838** (Platform Update) — the Win7.1 API-set forwarders (DirectWrite,
  Direct2D, WIC) that the preview/thumbnail path relies on. The reference VM
  was tested with it installed and nothing else beyond SP1.
- NTFS volumes. The service reads the MFT and USN journal directly, so it
  needs an elevated (administrator) context once, at install time.
- No Visual C++ redistributable: every exe links the static CRT.

## Install (portable)

1. Unzip the release archive wherever you like (per-user, no admin needed
   for this step). The archive contains `goz-win7-gui.exe`, `goz-win7.exe`,
   `goz-win7d.exe`, this file, the README, `LICENSE`, `NOTICE` and
   `THIRD_PARTY_LICENSES.txt`.
2. Run `goz-win7-gui.exe`. Without the service it shows *"goz-win7 service is not
   installed"* — search needs the indexer.
3. Install the service. In the GUI, choose **Tools → Install goz-win7
   Service** and approve the UAC prompt; it runs the bundled
   `goz-win7d.exe install` elevated. Or do that yourself from an elevated
   command prompt:

   ```
   goz-win7d.exe install
   ```

   `install` is idempotent: it (re)registers the auto-start service, points
   it at *this* `goz-win7d.exe`, and starts it. It prints
   `goz-win7 service installed and started.`

4. `goz-win7d.exe status` reports `Running` / `Stopped` / `NotInstalled`.

Settings, search history and bookmarks live in `%APPDATA%\goz-win7-gui`; they
survive replacing the program folder.

## Upgrading

Replace the program folder with the new build, then run `goz-win7d.exe install`
again from the new folder — the service's image path is refreshed to the
new `goz-win7d.exe` (the data folder is untouched).

## Uninstall

```
goz-win7d.exe uninstall     # stops and deletes the service; safe if not installed
```

Then delete the program folder. Integration items are per-user registry keys
(Run entry, Explorer verbs, `goz-win7:` protocol, `.efu` association, Start
Menu/Desktop shortcuts) and can be switched off in *Options → General*
before deleting the files. `%APPDATA%\goz-win7-gui` (settings/history/bookmarks)
can be removed by hand.

There is **no MSI**: the delivery is a portable zip plus `goz-win7d.exe
install/uninstall` (ADR-5), so Windows' *Programs and Features* lists
nothing. This keeps the build free of the .NET SDK + WiX toolchain.

## Differences from Windows 10/11

| Area | On Windows 7 |
| --- | --- |
| DPI | Per-monitor v2 is unavailable; the process runs at the single system DPI. Layout and fonts are correct at that DPI. |
| Dark mode | Not available; the classic shell theme is used. |
| Volume arrival/removal | `CM_Register_Notification` (Win8+) is a no-op here; the indexer does not get device-change events. Indexes are rebuilt on service start/restart. |
| Clock | `GetSystemTimePreciseAsFileTime` falls back to `GetSystemTimeAsFileTime` (~15 ms). |
| Thumbnails | HEIF/AVIF codecs are not available (Win10+ WIC components). |
| `content:` search | Reads files with the ANSI code page first (zh-CN = 936, en-US = 1252). Non-ASCII content can therefore match differently between Win7 and Win10/11 — a known, documented difference. |
| Installer | No MSI / no Programs-and-Features entry (see above). |

Everything else — Everything 1.5 search syntax, bookmarks, filters, sidebars,
preview, advanced rename, file lists, `goz-win7:` links, tray and global hotkey,
jump lists, Explorer integration — behaves as on Windows 10/11; see
`docs/FEATURES.md` and `docs/KEYBOARD.md`.

## Building

Toolchain: `nightly-2026-12-04` with `rust-src` (pinned by
`rust-toolchain.toml`). Build the engine checkout as a sibling directory
(`../goz`, branch `win7`), then:

```
# host tests (Windows 10/11; the target has no test runner on Win7)
cargo test --locked

# the Win7 build
cargo build --locked --release --target x86_64-win7-windows-msvc ^
  -Z build-std=std,panic_abort

# PE import gate: fails if any Win8+ symbol is imported
cargo run --manifest-path tools/win7-import-gate/Cargo.toml -- ^
  target/x86_64-win7-windows-msvc/release/goz-win7-gui.exe ^
  --check tools/win7-import-gate/win7-forbidden-imports.txt

# portable zip + SHA256SUMS.txt in dist/ (needs ../goz built too)
cargo xtask dist
```

`cargo xtask dist` takes the version from `Cargo.toml` and packages
`goz-win7-gui.exe`, `goz-win7.exe`, `goz-win7d.exe`, `LICENSE`, `NOTICE`,
`THIRD_PARTY_LICENSES.txt`, `README.md` and this file as
`dist/goz-win7-v<version>-win7-x64.zip`. `WIN7_DIST_GUI`, `WIN7_DIST_GOZ`,
`WIN7_DIST_GOZD` override the inputs (the default paths are
`target/x86_64-win7-windows-msvc/release/` here and
`../goz/target/x86_64-win7-windows-msvc/release/`).

## Troubleshooting

| Symptom | Cause / fix |
| --- | --- |
| `0xC0000139` on start | A Win8+ symbol is linked statically. The import gate names it; rebuild after the dynamic-load fix. |
| *"goz-win7 service is not installed"* (error 1060) | Run `goz-win7d.exe install` elevated. |
| Install fails with error 5 | Not elevated. Use an administrator prompt (or the GUI's service button, which raises UAC). |
| Search empty right after install | The index is still building; results appear while it runs and complete within seconds on a normal system volume. |
| Volume changes not noticed | Expected on Win7 (no `CM_*` notifications); restart the service (`goz-win7d.exe uninstall` + `install`, or the GUI's restart). |

## Security

The service runs as `LocalSystem` and reads raw NTFS volumes; only an
elevated daemon is allowed to serve the query pipe. Shell extensions used
for context menus, icon and thumbnail handlers load third-party code into
goz-win7-gui's process, exactly as in Explorer.