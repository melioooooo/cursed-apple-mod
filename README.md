# Cursed Apple's Mods

Native mod manager for Deadlock. 100% Rust + Slint, one binary per platform, no WebView. MIT licensed. Never ships Valve files.

## Build

    cargo run --release

Linux needs fontconfig and xkbcommon dev packages (Fedora: `fontconfig-devel libxkbcommon-devel wayland-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`).

The default renderer is software (low RAM). GPU option: `SLINT_BACKEND=winit-femtovg ./cursed-apple-mod` (any `SLINT_BACKEND` value overrides the default).

## RAM (idle, release build)

| Platform | Renderer | RSS | PSS |
|----------|----------|-----|-----|
| Linux | software (default) | 24 MB | 14 MB |
| Linux | femtovg (`SLINT_BACKEND=winit-femtovg`) | 74 MB | 36 MB |

Target: under ~50 MB. Measured 4 s after launch via smaps_rollup (Fedora, desktop session).
