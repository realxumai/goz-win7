# Building goz-win7

Back to the [README](../README.md). Testing and the test hooks are in [TESTING.md](TESTING.md); the Windows 7 specifics are in [WIN7.md](WIN7.md).

## Requirements

- **Windows 7 SP1, 64-bit** to run the build (a Windows 10/11 host can also build it).
- The pinned `nightly-2026-12-04` toolchain in [`rust-toolchain.toml`](../rust-toolchain.toml), with `rust-src` (for `-Z build-std`), rustfmt and clippy, plus the MSVC linker from the Visual Studio Build Tools.
- The engine checkout as a sibling directory: `../goz`, branch `win7`. The GUI's `Cargo.toml` uses path dependencies on `../goz/crates/goz-core` and `../goz/crates/goz-winfs`, so no network fetch of the engine is involved.

No resource compiler is needed: [`build.rs`](../build.rs) embeds the manifest (common controls v6, per-monitor DPI v2, UTF-8), the icon from `assets/goz-win7.ico` and the version information through the linker. [`.cargo/config.toml`](../.cargo/config.toml) links the C runtime statically, so `goz-win7-gui.exe` runs without `vcruntime140.dll`.

## Build

Build the engine first (it produces `goz-win7.exe` and `goz-win7d.exe`), then the GUI:

```
# in ../goz
cargo build --release --target x86_64-win7-windows-msvc -Z build-std=std,panic_abort

# in this repository
cargo build --release --target x86_64-win7-windows-msvc -Z build-std=std,panic_abort
```

This produces `target\x86_64-win7-windows-msvc\release\goz-win7-gui.exe`. The release profile uses fat LTO, one codegen unit, `panic = "abort"`, stripped symbols and the static CRT. For quicker host-only builds while testing, `cargo build --profile fast` writes `target\fast\goz-win7-gui.exe`.

The engine's PE import gate checks that no Windows 8+ symbol is linked statically:

```
cargo run --manifest-path tools/win7-import-gate/Cargo.toml -- ^
  target/x86_64-win7-windows-msvc/release/goz-win7-gui.exe ^
  --check tools/win7-import-gate/win7-forbidden-imports.txt
```

## Portable release

`cargo xtask dist` collects the three binaries (this repository's `goz-win7-gui.exe`, and `goz-win7.exe` + `goz-win7d.exe` from `../goz/target/x86_64-win7-windows-msvc/release`), `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.txt`, `README.md` and `docs/WIN7.md` into a reproducible stored zip with a fixed timestamp:

```
cargo xtask dist
```

It writes `dist/goz-win7-v<version>-win7-x64.zip` and `dist/SHA256SUMS.txt`. `WIN7_DIST_GUI`, `WIN7_DIST_GOZ` and `WIN7_DIST_GOZD` override the three input paths.

## Releases

Releases are made by [`.github/workflows/release.yml`](../.github/workflows/release.yml) when a version tag is pushed:

1. Set the version in `Cargo.toml` and move the `[Unreleased]` notes in [`CHANGELOG.md`](../CHANGELOG.md) under a section for it.
2. Tag and push: `git tag v0.3.0 && git push origin v0.3.0`.

The workflow checks that the tag matches `Cargo.toml`, checks out the engine fork `goz-win7-engine` as `../goz` (branch `win7`), builds both for `x86_64-win7-windows-msvc`, runs the import gate, runs `cargo xtask dist`, and publishes a GitHub Release with `goz-win7-vX.Y.Z-win7-x64.zip`, `SHA256SUMS.txt`, `LICENSE`, `NOTICE` and `THIRD_PARTY_LICENSES.txt`. The release text is that version's section of `CHANGELOG.md` followed by GitHub's generated notes; a tag with a `-` (`v0.3.0-rc.1`) is marked as a pre-release. There is no MSI/WiX path.