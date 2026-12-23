# 02 · Enseigne

The shop front at night: sign lettering, lit windows, night blue. Blunt, readable from across the street, a bit fairground. The ground moves from warm coal to night blue; action and logo are sign orange.

![board](board.png)

## Logo
- Wordmark: **CURSED / APPLE** on two lines in Bungee 400 (David Jonathan Ross's typeface made for vertical street signs), tracking +30, outlined (`src/word-1.svg`, `word-2.svg`; one-line version `src/word.svg`). The block shape is the sign.
- Tagline: Instrument Sans 600 uppercase, tracking +40, as wide as CURSED.
- Lockup: symbol as tall as the two lines, 40 units of air. Files in `logo/` (EN/FR × dark/light/mono, symbol, favicon).
- On night: symbol and tagline orange, name cold neon. On light: brick `#c8401a` symbol, ink name, `#a8341a` tagline.

## Colour (WCAG contrast, measured)
| Token | Hex | Use | Pairs |
|---|---|---|---|
| Nuit | `#0e121a` | ground 55 % | text 16.0, mute 7.4 |
| Façade | `#171d28` | panels 15 % | mute 6.7, menthe 9.4 |
| Néon froid | `#f3ece0` | text 12 % | |
| Enseigne | `#ff6b3d` | action + logo 10 % | nuit on enseigne 6.6 |
| Menthe | `#57d6b4` | active, up to date | |
| Brique | `#a8341a` | orange text on light | 5.6 |

Note: the "skin" mod-kind orange (`#f29a2e`) sits close to the action orange; in this direction it would move to a yellow (`#ffd23f`).

## Type
- App: titles Bungee 400 (caps only, 22–30, never under 18), buttons/labels Instrument Sans 600 uppercase tracking .1em (11–13), big buttons (Jouer) Bungee, body Instrument Sans 400 (13).
- Site: hero Bungee (clamp 44–74 px), body Instrument Sans 400 17–20 px.
- Licences: Bungee (David Jonathan Ross), Instrument Sans (Instrument): SIL OFL 1.1, texts in `fonts/`.

## App background
A two-stop Slint gradient plus `app-background-skyline.png` (1280x220, transparent) along the foot of the window: rooftops one step lighter than the ground, a few lit windows. About 1.1 MB decoded.
```slint
background: @linear-gradient(180deg, #0e121a 40%, #151b29 100%);
Image { source: @image-url("brand/bg-skyline.png"); x: 0; y: parent.height - self.height;
        width: parent.width; height: 220px; horizontal-tiling: repeat; }
```
