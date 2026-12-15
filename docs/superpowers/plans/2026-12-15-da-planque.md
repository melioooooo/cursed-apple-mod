# DA « La planque » — plan de mise en œuvre

> **Pour les agents :** sous-skill requis : superpowers:executing-plans, tâche par tâche. Cases `- [ ]` pour le suivi.

**But :** passer l'appli à la direction artistique « La planque » (spec, section « Direction artistique ») : aplats sombres, formes légèrement inclinées, types de mods colorés avec picto, Mes mods en choix du héros, comptoir filtrable, fiche de mod par-dessus un fond flouté.

**Architecture :** les jetons et formes vivent dans `ui/theme.slint` et `ui/widgets.slint` ; chaque page garde son fichier. Rust pousse des données déjà prêtes (images à la bonne taille, couleurs de type par id). Les formes inclinées sont des `Path` (le rendu logiciel ne tourne pas les éléments).

**Stack :** Rust 2024, Slint 1.19 (rendu logiciel), `image` (flou de la capture).

**Spec :** `docs/superpowers/specs/2026-12-15-ui-ux-revamp-design.md`. Ordre : ce plan d'abord (D1 à D6), puis `2026-12-15-ui-ux-revamp.md` (Tâches 1 à 11), dont l'interface suit cette DA.

## Contraintes globales

- Celles du plan de refonte (RAM ≤ ~50 Mo RSS au repos, pics ≤ ~10 Mo, rien en boucle, `@tr` + `.po`, pas de nouvelle dépendance, tests et clippy propres).
- Boutons : rembourrage ≥ 10 px vertical, ≥ 18 px horizontal (texte), ≥ 8 px entre voisins ; l'inclinaison ne touche jamais le texte.
- Animations : 120–360 ms, `ease-out` (linéaire seulement pour une progression), sans saut de mise en page.
- Couleurs de type : skin `#f29a2e`, audio `#7bd84a`, ui `#c43ad8`, qol `#60cde3`, model `#ff6f91`, map `#8f9bff`, other `#cdbb98`.

## Points de vigilance

1. Polices du jeu absentes (pas de dossier Deadlock) → tout reste lisible en police système, rien ne déborde (D1).
2. Mod sans capture ni héros → la vignette montre le picto du type sur sa couleur, jamais un trou (D3, D4).
3. Fenêtre petite (860×560) → la grille de héros et le comptoir se replient sans couper de bouton (D4, D5).
4. Ancien `library.json` avec des skins venus de « Model Replacement » → ils restent « skin » ; seuls les nouveaux classements donnent « model » (D1).
5. Fiche ouverte puis fenêtre redimensionnée → le flou est refait ou retiré, pas d'image étirée de travers (D6).

---

### D1 : jetons, formes inclinées, pictos et type « Modèles »

**Fichiers :** `ui/theme.slint`, `ui/widgets.slint`, `ui/icons/*.svg` (créer), `ui/kinds.slint` (créer), `src/classify.rs`.

**Interfaces :**
- `Theme` : `coal, char, ash, smoke, cream, mute, ink, blue, yellow, ember, cyan` (+ alias des anciens noms le temps de la migration).
- `component Tilt inherits Path` : `in property <float> angle` (degrés), `in property <brush> fill-color`, dessine le rectangle `width × height` tourné de `angle` autour de son centre, inscrit dans la boîte (marge calculée pour ne pas sortir).
- `component TornTag` : étiquette crème, bas déchiré, `in property <string> text`, `font-size`.
- `global Kinds` : `pure function color(id: string) -> color`, `pure function icon(id: string) -> image`, `pure function name(id: string) -> string` (`@tr`).
- `Kind::Model` (`#[serde(rename = "model")]`) ; `kind_from_category("model replacement") == Some(Kind::Model)`.
- `ActionButton`, `Chip`, `Switch`, `TextField`, `NoticeBar` redessinés (mêmes propriétés publiques).

- [ ] **Test** `model_replacement_is_model` : `kind_from_category("Model Replacement") == Some(Kind::Model)` ; un `library.json` avec `"kind":"skin"` se relit en `Kind::Skin`.
- [ ] Échec, implémentation, succès. Tous les `match` sur `Kind` couvrent `Model`.
- [ ] Pictos : skin, audio, ui, qol, model, map, other, close, link, trash, dl, refresh, home, mods, store, fps, share, settings, play, chevron.
- [ ] Capture `CURSED_PAGE=1` : boutons et puces au nouveau style, texte non coupé.
- [ ] Commit `feat: La planque tokens, tilted shapes and mod kind icons`.

### D2 : fond et barre latérale repliable

**Fichiers :** `ui/app.slint`, `src/main.rs`, `src/config.rs`.

**Interfaces :** `Settings.sidebar_open: bool` (`#[serde(default = "yes")]`) ; propriété `sidebar-open` + callback `set-sidebar(bool)`.
- [ ] Fond charbon + lignes de fuite (`Path` statique) à la place de `Backdrop`/`Glass` (garder `Glass` comme simple panneau `char` pour les pages pas encore revues).
- [ ] Barre : logo, « Replier », 6 entrées picto + nom (actif = bloc bleu incliné, texte encre), badge jaune du nombre de mises à jour sur Mes mods, bas : « Jouer » (bleu, grand) et « Sans mods » (même logique d'état que la Tâche 5 du plan de refonte) ; repliée : pictos seuls, `animate width 250ms ease-out`. Le sélecteur de profil s'ajoute en Tâche 5.
- [ ] Captures ouverte / repliée ; l'état survit au redémarrage.
- [ ] Commit `feat: collapsible sidebar with Play`.

### D3 : accueil

**Fichiers :** `ui/home.slint`, `src/main.rs` (`refresh_home`).

**Interfaces :** `PicTile` gagne `kind: string` et `wide: image` (capture 16:9 préparée à 200×113) ; `home-alerts: [Alert]` avec `Alert { tone: string /* "update"|"conflict"|"problem" */, text: string, action: string, target: string }`.
- [ ] Étiquette d'état (`TornTag`), phrase sous l'étiquette, alertes inclinées avec leur bouton (conflit → Mes mods sur le héros), loadout = 3 photos crème scotchées (capture entière, pastille de type) + case « +N » vers Mes mods ; clic photo → fiche (D6, en attendant Mes mods).
- [ ] Problèmes bloquants : « Réparer » / « Jouer quand même » gardés.
- [ ] Commit `feat: home in the new style`.

### D4 : Mes mods en choix du héros

**Fichiers :** `ui/library.slint`, `src/main.rs`.

**Interfaces :** `HeroTile { key: string, name: string, mini: image, kinds: [string] }` ; propriétés `lib-heroes: [HeroTile]`, `lib-hero: string` (`"all"`, `"misc"` ou clé), `lib-kind: string`, `lib-status: string` (`all|on|off|check`), `lib-rows: [ModRow]`, `lib-card: image`, `lib-counts: [int]` (états) ; callbacks `lib-pick-hero(string)`, `lib-filter(string, string)`. `ModRow` gagne `kind-color`, `note`, `warn: string` (`""|update|conflict`). Filtrage en Rust : `fn lib_rows(mods, hero, kind, status) -> Vec<..>`.
- [ ] **Test** `lib_filters` : héros + type + état se cumulent ; « all » prend tout ; « misc » = mods sans héros ; « check » = mise à jour ou conflit.
- [ ] Grille 8 colonnes de mini-portraits (carte du jeu recadrée, 48 px), pastilles de type, puces de type, rangée d'état avec nombres, « Tous les héros » / « Hors héros ».
- [ ] En-tête : carte du héros, nom en capitales grasses avec ombre, étiquettes « 2 skins », « 1 actif ». Liste qui défile ; ligne = capture, pastille, nom, type, note colorée, interrupteur ; clic → fiche (D6). Le menu « ⋯ » (type, désinstaller) passe dans la fiche.
- [ ] Commit `feat: My mods as a hero select`.

### D5 : le comptoir

**Fichiers :** `ui/store.slint`, `src/store.rs`, `src/main.rs`.

**Interfaces :** rails = nos 7 types (mappés vers les catégories GameBanana ; Audio garde son filtre actuel) ; `store-hero` devient une clé de héros avec `store-hero-counts: [HeroTile]` (nombre de mods chargés par héros) ; `store-hide-installed: bool` (filtre côté Slint) ; tri existant renommé Téléchargés / Récents / Mieux notés si l'API le permet, sinon les 3 tris actuels avec ces textes.
- [ ] Rails (ouvert = grand avec nom, autres = carrés picto), panneau crème, titre « Le comptoir », recherche, barre de filtres, tuiles (capture, pastille, taille, « Installé »), état vide « Retirer les filtres », téléchargements en bas.
- [ ] Commit `feat: the store as a counter with filters`.

### D6 : fiche de mod par-dessus un fond flouté

**Fichiers :** `ui/sheet.slint` (créer), `ui/app.slint`, `ui/store.slint` (l'ancien `Detail` part), `src/main.rs`, `src/store.rs`.

**Interfaces :** `fn blurred_snapshot(window: &slint::Window) -> Option<Image>` (capture, réduction ×4, `image::imageops::fast_blur`, assombrissement) ; propriétés `sheet-open`, `sheet-bg: image`, `sheet: Sheet { name, by, kind, hero, downloads, likes, version, updated, text, installed, enabled, update, mod-id }`, `sheet-images: [image]`, `sheet-files: [FileRow]` ; callbacks `open-sheet(string)` (mod installé) et `store-open(int)` (déjà là), `sheet-close()`, `sheet-toggle()`, `sheet-trash()`, `sheet-web()`.
- [ ] **Test** `blur_shrinks_and_darkens` sur un tampon 64×40 : sortie 16×10, luminance moyenne plus basse.
- [ ] Panneau centré (galerie + flèches + vignettes, « À propos », stats, fichiers, actions), clic sur le fond ou Échap → ferme. Redimensionnement → refaire le flou.
- [ ] Commit `feat: mod sheet over a blurred window`.
