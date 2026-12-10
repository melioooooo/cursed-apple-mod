# Accueil, verre, Jouer — plan

Spec : `../specs/2026-12-10-home-glass-play-design.md`. Exécution : dans la session, test d'abord pour la logique.

1. `assets::backdrop(game) -> Option<(Image, Image)>` (fond net + flouté) ; `ui/glass.slint` : global `Backdrop`, composant `Glass`.
2. `health.rs` : `check(game, lib, cfg) -> Vec<Problem>`, `repair(game, lib, cfg) -> io::Result<()>` ; tests sur faux dossier de jeu.
3. `ui/home.slint`, bouton Jouer (`xdg-open` / `cmd /C start`), navigation : Accueil en premier.
4. Pages existantes sur panneaux `Glass` ; chaînes FR.
5. Vérifications : tests, clippy, captures, RAM < 50 Mo.

## À surveiller
Pas de jeu trouvé (accueil explicite, Jouer inactif) ; pas d'art (fond uni) ; bibliothèque vide ; contrôle de gros fichiers hors du thread d'interface ; réparation sans perte.
