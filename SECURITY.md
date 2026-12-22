# Security

Cursed Apple's Mods is a local desktop app for Windows and Linux. Please report
security problems privately so a fix can ship before details are public.

## Reporting a vulnerability

Use GitHub's **private vulnerability reporting** on this repository:
<https://github.com/melioooooo/cursed-apple-mod/security/advisories/new>.
Do not open a public issue for an unfixed vulnerability.

Include:

- the app version (`cursed-apple-mod --version`) and where it came from;
- your system (Windows or Linux, version, X11 or Wayland, and compositor or
  terminal if relevant);
- steps to reproduce and the impact you expect;
- the relevant part of `cursed-apple-mod.log` (Settings → Open the log), with
  any personal paths or names removed if you prefer.

This is a personal project maintained on a best-effort basis; there is no
bug bounty. Reports are read and answered as soon as possible, and credit is
given in the release notes if you want it.

## Supported versions

Only the latest release is supported. Fixes are not backported to older
versions; the app can update itself from a release's GitHub assets.

## What the app does, and what it does not protect against

- **Network:** the app talks to GameBanana (browsing, previews, mod downloads)
  and GitHub (update check, release notes, app update). It has no account
  system and sends no telemetry. Its access is the user's own network access.
- **Updates:** an app update is a download of one of this repository's release
  assets over HTTPS, checked against the `SHA256SUMS` file from the same
  release before it replaces the executable. That catches a truncated or
  modified download, but the checksum is served by the same origin as the
  binary and the Windows and Linux binaries are **not code-signed**. Anyone
  who can replace files in a GitHub release, or control the network/TLS trust
  store of the machine, is outside that protection.
- **Files:** the app reads the user's Deadlock install and writes only what
  is listed in the README ("What it touches"): `pakNN_dir.vpk` files it placed
  in `game/citadel/addons/`, its own `gameinfo.gi` changes with a backup, and
  its own data and cache folders. Mod archives, `.vpk` files, `.cursed` files
  and GameBanana metadata are treated as untrusted input (path checks, size
  caps, bounded archive extraction); a bug in one of those parsers is in
  scope.
- **Links and local files:** `cursed-apple-mod:` links and share files are
  untrusted input. A local attacker who can already run code as the user, or
  write to the user's app data or Deadlock folder, is outside the threat
  model.
- **Third-party content:** mods themselves, GameBanana pages, community FPS
  configs and Deadlock are third parties. A bad mod or a compromised
  GameBanana download is not a vulnerability in this app, though a missing
  validation or confirmation before the app applies such content is.
