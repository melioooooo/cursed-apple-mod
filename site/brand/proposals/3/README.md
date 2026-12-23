# 03 · Pomme

The apple first: wide lowercase, apple red and leaf green, warm paper. More pop and friendlier than the other two, still clean. The only direction with a light site (paper) and a dark app (ink); the symbol gets two colours (red fruit, green leaf).

![board](board.png)

## Logo
- Wordmark: **cursed apple** in Unbounded 800, lowercase, tracking −25, outlined (`src/word.svg`).
- Tagline: "Mods for Deadlock" / "Mods pour Deadlock", Familjen Grotesk 500, sentence case.
- Lockup: symbol as tall as the word with its descenders, 36 units of air. Files in `logo/`.
- On paper: red `#c42a22` fruit, green `#376b2b` leaf, ink name. On ink: `#ef4a3f` fruit, `#7fb35a` leaf, cream name.

## Colour (WCAG contrast, measured)
| Token | Hex | Use | Pairs |
|---|---|---|---|
| Papier | `#f2ebdd` | site ground | ink 15.3, ink-mute 6.3 |
| Encre | `#1a1414` | site text, app ground family | |
| Pomme | `#c42a22` | action on paper | paper on pomme 4.8 |
| Feuille | `#376b2b` | active on paper | 5.4 |
| App ground / panel | `#161112` / `#211a1a` | app | text 16.4, mute 9.9 / 9.1 |
| Pomme vive | `#ef4a3f` | action on dark | ground on it 5.1 |
| Feuille vive | `#7fb35a` | active on dark | 6.9 on panel |

## Type
- App: titles Unbounded 600 lowercase (24–30), buttons/labels Familjen Grotesk 700 uppercase tracking .06em (11–13), body Familjen Grotesk 400 (13).
- Site: hero Unbounded 800 sentence case (clamp 44–76 px), body Familjen Grotesk 400 17–20 px.
- Licences: Unbounded (NaN / Google Fonts), Familjen Grotesk (Familjen STHLM): SIL OFL 1.1, texts in `fonts/`.

## App background
No file: a radial gradient, a red glow in the top-left corner fading into ink. Zero memory cost.
```slint
background: @radial-gradient(circle, #3a1a19 0%, #161112 60%);
```
(Slint's radial gradient is centred; for the corner glow put it on a Rectangle twice the window's size anchored at the top-left, or use `@linear-gradient(160deg, #2a1515 0%, #161112 45%)`.)
