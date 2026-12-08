# Cursed Apple Mod

Native mod manager for Deadlock. 100% Rust + Slint, one binary per platform, no WebView. MIT licensed. Never ships Valve files.

## Build

    cargo run --release

Linux needs fontconfig and xkbcommon dev packages (Fedora: `fontconfig-devel libxkbcommon-devel wayland-devel`; Debian/Ubuntu: `libfontconfig1-dev libxkbcommon-dev`).

The default renderer is femtovg (GPU). Low-RAM fallback: `SLINT_BACKEND=winit-software ./cursed-apple-mod`.

## RAM (idle, release build)

| Platform | Renderer | RSS |
|----------|----------|-----|
| Linux    | femtovg  | 97 MB |
| Linux    | winit-software | 74 MB |

Target: under ~50 MB. Both renderers are above it at idle (measured 3 s after launch, Wayland/Fedora); to revisit.
