# Trouver le mod fautif : plan

> Exécution : dans la session, tâche par tâche (`superpowers:executing-plans`). Pas de commit sans demande de l'utilisateur.

**But :** une recherche guidée du mod qui plante ou casse l'affichage, moitié par moitié, vérifiée avant d'accuser.

**Architecture :** `src/culprit.rs` décide (sans fichier ni fenêtre). `Library::only` pose une partie des mods sans toucher aux mods allumés. `main.rs` relie les deux au lancement existant et à un panneau `ui/culprit.slint`.

**Fiche :** `docs/superpowers/specs/2026-12-23-mod-fautif-design.md` (validée le 23/12).

## Contraintes
- `⌈log2 n⌉ + 1` lancements au plus ; au moins 2 mods actifs.
- Mods allumés et profils jamais changés, sauf « Le laisser coupé ».
- Textes en anglais dans le code et en français dans le `.po` ; boutons inclinés ; rien ne bouge au repos.

## À surveiller
1. Deadlock se ferme avant que l'app l'ait vu : on peut répondre quand même.
2. Réponse donnée pendant que Deadlock tourne : refusée, l'essai n'avance pas.
3. « Arrêter » pendant une copie ou un contrôle : le jeu ne doit pas se lancer après.
4. Fermeture de l'app ou mise à jour pendant une recherche : tous les mods reviennent.
5. Mods actifs changés en route : arrêt avec un message.

## Tâche 1 : la recherche (`src/culprit.rs`)
- [x] `Search::new(suspects: Vec<String>) -> Option<Search>` (`None` sous 2)
- [x] `on(&self) -> BTreeSet<String>`, `answer(&mut self, back: bool) -> Option<Outcome>`, `suspects(&self) -> &[String]`, `accused(&self) -> Option<&str>`, `step(&self) -> (usize, usize)`, `all(&self) -> &BTreeSet<String>`
- [x] `enum Outcome { Found(String), NotAlone(String) }`
- [x] Tests : chaque coupable de 2 à 20 mods ; paire ; deux coupables ; jeu cassé.

## Tâche 2 : une partie des mods (`src/library.rs`, `src/health.rs`)
- [x] `pub only: Option<BTreeSet<String>>`, lu par `wanted()` et `synced()` via `loaded()`
- [x] `health::suspects(game, lib) -> Vec<String>` : signes (vieux, interface, mêmes fichiers), puis ordre de chargement
- [x] Tests : fichiers posés, mods allumés inchangés, rechargement puis `sync` remet tout ; ordre des suspects.

## Tâche 3 : le panneau (`ui/culprit.slint`, `ui/home.slint`, `ui/library.slint`, `ui/app.slint`, `.po`)
- [x] `CulpritPanel` (Modal, `layer: 10`, `escape: false`), étapes 0 départ, 1 essai, 2 trouvé, 3 pas seul
- [x] Accueil : bouton de la ligne `quick-exit` ; Mes mods : lien à côté de la Corbeille
- [x] Tests : le focus reste dedans, Échap ne ferme pas, réponses grisées quand Deadlock tourne, lien absent sous 2 mods actifs.

## Tâche 4 : le branchement (`src/main.rs`)
- [x] `make_ready(ui, app) -> bool` sorti de `on_play` ; `try_mods`, `drop_search`, `stop_search`
- [x] `watch_game`, `run_check` (contrôle bloquant), `close_window`, fin de `main`
- [x] Tests : `drop_search` testable sans fenêtre si possible ; sinon à la main.

## Tâche 5 : contrôle
- [x] `fmt`, `clippy -D warnings`, tous les tests, panneau vu en image, doc de reprise et README à jour.
