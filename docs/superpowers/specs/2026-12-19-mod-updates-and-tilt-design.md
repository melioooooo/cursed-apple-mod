# Mod update prompt and Deadlock-style tilted cards

Approved by the user on 2026-12-19 (in chat). The page background stays as it is: the user will pick one later. The website comes later.

## Why
The app already checks GameBanana once per launch (`store::check_updates`) but only shows a yellow line on Home and My mods, and says nothing when the check fails. The player wants to be told at every launch, and to update in one click. Play and the sidebar tabs should move like Deadlock's tilted cards.

## Update prompt
- After the launch check, when at least one mod needs an update, a panel opens over any page. It lists the mods, with "Update all" and "Later". Nothing to update: no panel.
- A mod whose page has several files cannot be updated alone: its row has a "Choose" button that opens the mod's page. "Update all" leaves those mods alone, as today.
- Once per launch. Onboarding and "What's new" come first. Escape and "Later" close it. The yellow lines stay.
- If no mod could be checked (offline), a notice says so. If only some failed, the log says so (a mod deleted from GameBanana must not nag at every launch).
- `update_need` is unchanged: mods taken over from DMM (no file ids) are still never flagged.

## Tilted cards
Measured on the user's reference video, frame by frame: no easing at all. A card appears at once, holds a pose for about 0.55 s, then cuts to another angle, between about -6 and +4 degrees. The text turns with the card.
- Only while the pointer is over Play or a sidebar tab (user's decision, 2026-12-19: always moving was too much). At rest nothing moves: Play and the active tab keep one still tilted pose.
- Stops while Deadlock runs.
- The software renderer cannot rotate elements: the card is a `Tilt` path, the label an SVG `<text>` image rotated in Rust. Icons stay upright and follow the slope.

## Approaches
- Text: rotated SVG label (picked) / upright text on a moving card (cheaper, but not the game's look) / GPU renderer (about 109 MB of RAM, over the 50 MB target).
- Prompt: a panel over the window (picked) / a sidebar card like the app's own update (easy to miss, no room for the list).

## New Deadlock build, not tested yet (added 2026-12-19, asked by the user)
Deadlock updates often. What already holds: gameinfo.gi, the addons folder and the FPS settings are put back on Play; an unknown gameinfo.gi layout switches mods off with a message instead of breaking the game. What is missing: telling players that nobody has checked the app against the new build yet.
- `compat.json` on the public repo's master branch holds the last Steam build the user has checked: `{"tested_build": 27334807}`. Declaring a new build good is a one-line edit on GitHub, no release needed.
- The app reads it at launch and with the 6-hourly app update check, and remembers the last value for offline launches.
- Installed build newer than the tested one: a Home warning, and on Play with mods on, a question advising to play without mods. Asked once per build; the Home warning stays until the build is declared good.
- Value never read: no warning, since the app cannot know.
- Approaches: file on the repo (picked) / tested build inside the app (needs a release after every Deadlock patch, and old versions warn forever) / warn after any build change (cannot be cleared by the user).

## Page titles (added 2026-12-19, asked by the user)
The torn, jagged bottom edge of the page title labels goes. Every page title becomes a plain tilted block, the same look as the sidebar cards, with its text turned the same way. Titles never move, not even on hover. Same component on all six pages: it is part of the design system.

## A living Home page (added 2026-12-19, design approved by the user in chat)
Today Home only says that everything is fine: with no mod on, more than half of it is empty.
- Order: state title and one line (active mods, profile, FPS) / warnings only when there are some / "New in Deadlock" beside "New in the app" / "Your loadout" / "Just released".
- New in Deadlock: official Steam announcements only (no press articles). The latest one large, with its picture when it has one; the two before it as lines with their dates. A click opens the Steam page. Valve's text stays in English.
- New in the app: the notes of the installed version, readable at any time with "Read all" (the existing "What's new" panel).
- Just released: the newest GameBanana mods, four at most; a click opens the mod's sheet. With an empty loadout they take its place.
- Offline: the last news are kept on disk. A block with nothing to show disappears.
- Style: the still tilted blocks; nothing loops. RAM target unchanged (about 50 MB).

## Whole audit and responsive layout (added 2026-12-19, asked by the user)
Everything the audit of 2026-12-19 found gets fixed, and every part of the app adapts to its window. Rules that decide the open points:
- Player data comes first: no operation may lose a mod, a setting or a game file when it fails halfway.
- Anything coming from someone else (a `.cursed` file, a 1-click link) is shown before it is applied.
- One design system, the tilted "La planque" look, on all pages, onboarding included. No rounded card, bounce, pulse or glow.
- Responsive: from 860x480 to 2560x1400 logical pixels, at any size in between, sidebar open or folded, in French and English, with 0, 3 and 60 mods: nothing cut, overlapping or out of reach, and large windows use their room.
- Out of reach here: real Windows, the real game, code signing. They stay on the user's checklist.
