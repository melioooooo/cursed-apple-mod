# 01 · Chantier

The neighbourhood workshop: stencilled crate, yellow ribbon, raw concrete. Rough in the letters, tidy in the grid. Closest to today's app (coal ground, light text); the action colour moves from blue to ribbon yellow, and the logo uses that same yellow (brass is gone).

![board](board.png)

## Logo
- Wordmark: **CURSED APPLE** in Big Shoulders Stencil Display 900, tracking +15, outlined (`src/word.svg`). The stencil cuts are the "gritty" note; they rhyme with the symbol's square windows.
- Tagline: MODS FOR DEADLOCK / MODS POUR DEADLOCK, Barlow Semi Condensed 700, tracking +160, about 62–66 % of the name's width.
- Lockup: symbol as tall as name + tagline, 44 units of air. Files: `logo/lockup-{en,fr}-{dark,light,mono}.svg`, `symbol.svg`, `symbol-light.svg`, `favicon.svg` (windowless under 48 px).
- On dark: symbol and tagline yellow, name chalk. On concrete: everything ink, tagline `#6a4f00`.

## Colour (WCAG contrast, measured)
| Token | Hex | Use | Pairs |
|---|---|---|---|
| Charbon | `#121110` | ground 55 % | chalk 15.2 |
| Établi | `#1c1a17` | panels 15 % | chalk 14.0, mute 6.6 |
| Craie | `#efe6d2` | text 12 % | |
| Ruban | `#ffc82e` | action + logo 10 % | charbon on ruban 12.2 |
| Mute | `#a89f8c` | secondary text | 7.2 on charbon |
| Béton | `#d9d2c3` | light ground | ink 12.3, `#6a4f00` 5.1 |
| Rouille | `#ff7a4a` | broken | 6.7 on établi |

## Type
- App: page titles Big Shoulders Display 800 uppercase (30), sections 22, buttons/labels Barlow Semi Condensed 700 uppercase tracking .12em (11–13), body Barlow 400 (13).
- Site: hero Big Shoulders Stencil Display 900 (clamp 56–104 px), h2 Big Shoulders Display 800, body Barlow 400 17–20 px.
- Licences: Big Shoulders (Patric King / XO Type), Barlow (Jeremy Tribby): SIL OFL 1.1, texts in `fonts/`.

## App background
`app-background.png`, 256x256 opaque tile: coal with a fine grain and a registration cross every 128 px (stencil sheet). About 0.25 MB decoded.
```slint
Image { source: @image-url("brand/bg-chantier.png"); width: parent.width; height: parent.height;
        horizontal-tiling: repeat; vertical-tiling: repeat; }
```
