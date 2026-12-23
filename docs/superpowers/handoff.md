# Reprise du travail (état au 2026-12-23)

## Reprise immédiate — v0.6.1 publiée, nouveau site en ligne

**v0.6.1 publiée le 23/12** (tag sur `1272dcc`, CI de release `51446190542` verte, sommes SHA-256 vérifiées). 363 tests passés, 14 ignorés. Seul changement : le survol de la Boutique. La carte monte avec une ombre nette, les autres ne changent plus (demande de l'utilisateur, qui a confirmé que c'est fluide). Griser les autres cartes redessinait 53 % de la fenêtre à chaque image, contre 2,5 % maintenant ; le test `going_over_the_store_cards_only_redraws_those_two` surveille ça. **Le moteur de dessin par défaut (logiciel) ignore `transform-*`** : pour un effet, bouger `x`, `y` ou la taille.

**Vu sur le PC de l'utilisateur** : la 0.6.0 démarre sur le vrai Deadlock et la mise à jour depuis la 0.5.0 marche. « Essayer seul », la recherche du mod fautif, la ligne pour Steam et deadlock-api.com n'ont pas encore servi en vrai.

**v0.6.0 publiée le 23/12** (tag sur `86c85da`, CI de release `51429120726` verte, sommes SHA-256 vérifiées, notes dans `docs/releases/v0.6.0.md`). 362 tests passés, 14 ignorés. Contenu : les sections « Corrigé après la v0.5.0 », « Trouver le mod fautif » et « Nouveautés du 23/12/2026 » plus bas. Publiée sans essai à la main sous Windows. Une copie de la liste de mods de l'utilisateur (13 mods) s'ouvre avec la 0.6.0.

**Nouveau site en ligne le 23/12** : décors repeints par `site/scripts/city.py`, `matter.py` et `paint.py` (jusqu'à 3840 px), une fonction par étage, l'appli sur un panneau dès l'accueil. Pas mesuré : la fluidité avec une vraie carte graphique, surtout à la porte. Limites connues : les quatre décors de Valve s'arrêtent à 1920 px, le haut de l'écran est presque noir un instant avant la porte sur téléphone.

**Avant : v0.5.0**

**v0.5.0 publiée le 23/12** (`27d4b35`) : CI verte sous Linux et Windows, sommes SHA-256 vérifiées, notes dans `docs/releases/v0.5.0.md`. 329 tests passés, 14 ignorés. Site en ligne avec les nouveaux textes et les captures de Mes mods. Une vraie partie jouée sous Linux avec la version d'essai, juste avant la dernière correction (mod supprimé pendant une copie vers un autre disque) : les deux arrêts du jeu venaient de `systemd-oomd` (RAM et swap pleins), l'appli n'a montré aucune erreur.

**Où est quoi**
- `master` : l'appli et le site (`site/`). Dans la v0.4.2 : sur la fiche d'un mod installé, « Mettre à jour » montre la progression jusqu'au bout et ses messages s'affichent dans la fiche. 313 tests passés, 14 ignorés, `fmt` et `clippy` propres.
- **Le site** : https://cursed-apple-deadlock.vercel.app (EN `/`, FR `/fr/`), l'adresse gardée par l'utilisateur. **La production suit la branche `feat/site-jeu`** : un push sur `master` ne donne qu'un aperçu ; pour mettre en ligne, `git push origin master:feat/site-jeu`. Fonctionnement et scripts : `site/README.md`.
- `feat/site-hero` : l'ancien site en pixel art, encore en ligne sur https://cursed-apple-mod.vercel.app. Remplacé.
- Essayé en jeu le 23/12 : les mods marchent sur le build `27610422` (`tested_build` dans `compat.json`).

**Site refait le 23/12** : transitions peintes entre les étages (immeubles, fenêtre, arche, terre, feu, porte), défilement doux vers « Installer », ascenseur utilisable (dans la marge dès 1100 px, en bas de l'écran en dessous), couleurs nuit et ambre, captures refaites. Sur téléphone : ville fixée au premier écran, « M'envoyer le lien » à la place des téléchargements, mur peint au-dessus de la porte. Contrôlé dans Chromium et Firefox, et le site en ligne avec un téléphone simulé.

**À faire**
1. Site : le regarder sur un **vrai téléphone** et dans **Safari** (jamais fait). Surtout la fluidité de l'entrée par la fenêtre et de la montée du feu. Recueillir l'avis de l'utilisateur sur la version mobile.
2. Site : Mes games est dans le texte, sans capture. Les nouveautés de la v0.6.0 n'y sont pas encore.
3. RAM à remesurer depuis le fond à la craie (environ 3 Mo de plus, estimés). Le site annonce environ 40 Mo.
4. Appli, petits défauts connus : un mod sans numéro de fichier GameBanana connu n'a pas de recherche de mise à jour (6 des 13 mods de l'utilisateur).
5. Sur le PC de jeu : `cargo test assets::tests::real -- --ignored` (images des héros et des objets dans le vrai `pak01`), et voir si un `.meta.bz2` apparaît après une partie sans ouvrir ses détails.
6. Windows : toujours pas essayé à la main.

**Âmes dans Mes games : ne pas y toucher.** Vérifié le 23/12 sur 6 vrais matchs : le chiffre est bien le total du joueur, pas celui de la partie. L'utilisateur a dit de laisser comme ça.

**Refaire les captures du site** : en-têtes de `site/scripts/crops.py` et `site/scripts/fake-store.py`. Jamais de vraie Boutique ni de portraits. Un vrai fichier de match ne va jamais sur GitHub.

**Jeu sur un autre disque (23/12)** : `Library::sync` ne copie jamais lui-même quand `defer_copies` est vrai (fenêtre ouverte). Il remplit `waiting()`, et `copy_waiting` (`main.rs`) copie en fil séparé vers `addons/cursed-*.ready`, puis relance `sync`, qui renomme. Jouer et le contrôle de l'Accueil attendent (`home-state` 4). À la fermeture, la fenêtre reste ouverte jusqu'à la fin de la copie ; une seconde fermeture quitte tout de suite et le lancement suivant finit la copie. Reste synchrone : la reprise de DMM (déplacement unique des fichiers vers `store/`).

**Corrigé après la v0.5.0, publié dans la v0.6.0 (23/12)**
- `gameinfo.gi` et l'ancien `autoexec.cfg` : si le repère de fin de notre bloc manque, rien n'est écrit (`cfg::apply_convars` rend `None`), au lieu d'effacer la suite.
- Import `.cursed` : le fichier de l'expéditeur, sinon le seul de la page, sinon le mod est à choisir dans la Boutique (`shared_files`, message `import-pick`). Jamais tous les fichiers.
- Export `.cursed` : le nombre annoncé est celui des mods mis dans le fichier.
- Langue au premier lancement sous Windows : `LocaleName` du registre. Pas essayé sous Windows.
- Page web des sons (`gamebanana::web_url`), et même règle « un modèle de héros est un skin » pour la Boutique et la reprise de DMM (`classify::kind_with_hero`).
- Fermeture pendant une copie : voir « Jeu sur un autre disque ». Pas essayée dans la vraie fenêtre. Le ménage des copies (`sweep_ahead`) ne touche plus aux fichiers du joueur.

**Trouver le mod fautif (v0.6.0)** : fiche `docs/superpowers/specs/2026-12-23-mod-fautif-design.md`, plan à côté. `src/culprit.rs` décide (moitié par moitié, puis un essai de contrôle avec tous les mods sauf l'accusé) ; `Library::only` pose une partie des mods sans rien éteindre et n'est jamais enregistré ; `try_mods`, `answer_search`, `drop_search`, `stop_search` et `finish_search` sont dans `main.rs` ; panneau `ui/culprit.slint`. Entrées : la ligne « fermé moins d'une minute après » de l'Accueil et le lien de Mes mods, dès 2 mods actifs. Vu dans un écran virtuel (`kwin_wayland --virtual`, faux jeu, `xdg-open` neutralisé) ; **pas essayé avec le vrai Deadlock**. Au passage : `App::new` rend `App` constructible dans les tests, et un panneau ouvert sous un autre ne lui prend plus le clavier (`Trap`).

**Mes games en bref** : lit les `.meta.bz2` du cache HTTP de Steam (zstd malgré le nom), garde un petit JSON par match dans `data/matches/`. Jamais la mémoire du jeu. Depuis la v0.6.0, au choix du joueur et éteint par défaut : les games passées par deadlock-api.com (`src/online.rs`). Il faut ouvrir les détails du match dans Deadlock pour que Steam garde le fichier. Têtes de minimap (`<codename>_mm`) et images d'objets sont extraites de `pak01`.

**Perf (22/12)** : environ 40 Mo en fenêtre sous Linux, 50 avec la Boutique en plein écran, polices et portraits du jeu non comptés. Images de mods gardées à la taille affichée : 0,4 s de calcul au lancement au lieu de 5 avec 60 mods. Sous Windows le jeu est cherché toutes les 10 s (non essayé).

---

## Reprise précédente — v0.3.6 publiée, site prêt mais pas en ligne

**Où est quoi** (tout est sur GitHub, rien en local seulement)
- `master` : l'appli, **v0.3.6 publiée**. 304 tests passés, 14 ignorés, `fmt` et `clippy` propres, CI verte (Linux, Windows, audit).
- `feat/site-hero` (`9d1bb07`) : **le site**, dossier `site/`, EN `/` et FR `/fr/`. Trois tours faits. L'utilisateur a adoré le premier ; son avis sur les tours 2 et 3 reste à recueillir. **Ne pas le mettre en ligne ni ouvrir de PR sans sa demande.** Tout est expliqué dans `site/README.md`. Cette branche part d'avant la v0.3.6 : y fusionner `master` avant de la fusionner.
- `feat/site` : anciennes maquettes A, B et C du site, remplacées par `feat/site-hero`.
- Les autres branches (`fix/*`, `feat/store-panel`, `feat/mymods-update-image`, `integrate/app-fixes`, `polish/v0.3.6`…) sont déjà dans `master`.

**Reprendre sur un autre PC**
- Appli : `git clone`, puis `cargo run` et `cargo test` (Rust fixé par `rust-toolchain.toml`).
- Site : `git switch feat/site-hero && cd site && npm install && npm run dev` → http://localhost:5199/fr/ (Node 22).

**À faire**
1. **L'utilisateur essaie Deadlock avec ses mods** sur la v0.3.6. Si tout marche, monter `tested_build` dans `compat.json` sur `master` (aujourd'hui `27334807`, build installé chez lui le 22/12 : `27545739`). Pas de release à faire : les applis le lisent au lancement et toutes les 6 h.
2. Site : choisir l'hébergement quand il le demande (`SITE_URL=… npm run build` ajoute les adresses absolues). Le regarder avant sur un vrai téléphone et dans Safari. Petit défaut connu : sur téléphone, les noms de mods dans l'image de la Boutique font environ 8 px.
3. Essai à la main sous Windows : mise à jour de l'appli et choix de fichier avec un accent dans le chemin (corrigés en v0.3.6, seulement compilés par la CI).

**Limites connues** : deux mods du même nom téléchargés en même temps partagent une ligne de progression ; RAM pas remesurée depuis le nouveau fond (le site annonce environ 39 Mo sous Linux, mesurés avant : à refaire avant la mise en ligne).

**Habitudes de l'utilisateur** : le PC de dev est aussi son PC de jeu, donc pas de fenêtre visible (captures dans un `kwin_wayland --virtual`, voir l'en-tête de `tools/shots.sh`, un seul à la fois) et compilations avec `nice -n 19`. Chaque bouton garde sa propre inclinaison. Les polices et images de Valve ne sont jamais livrées, ni dans l'appli ni sur le site. Notes de version en anglais puis en français (`## Nouveautés…`).

## Détail des v0.3.4 à v0.3.6

- 21/12 : `e7f9699` ajoute sur Mes mods un bouton « Vérifier les mises à jour » (relance le contrôle GameBanana des mods installés sans rien télécharger ; « Vérification… » pendant la recherche ; panneau des mises à jour s'il y en a ; notice à jour / vérification partielle / rien à vérifier ; une page illisible garde la mise à jour déjà connue ; icône seule sur fenêtre étroite). `c1672a1 chore: v0.3.4` monte la version et ajoute `docs/releases/v0.3.4.md`. CI master `50821274131` verte (Linux, Windows, audit), tag `v0.3.4` sur `c1672a1`, CI de release `50822754561` verte (4 fichiers + `SHA256SUMS` + notes), release publiée : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.4. Tests : **294 passés, 14 ignorés**. Toujours pas essayé à la main sous Windows ni dans le vrai jeu.
- 21/12, branche `fix/home-fps` (fusionnée dans master, v0.3.5) : l'Accueil range ses contrôles par urgence, avec un titre en mots par groupe (« N choses à régler avant de jouer » en `ember-ink`, « N points à vérifier » en jaune, « Pour info » discret sans barre) ; tout va bien = une seule ligne « Tout est en ordre : rien à régler. ». Le classement vient de `health::Code::level()` (0 bloquant, 1 à vérifier, 2 info : `Outdated`, `SteamUpdating`) et de `home_rows` dans `main.rs`, qui ajoute les mises à jour (`updates-choose` niveau 1, `updates-auto` niveau 2) et le build non testé en tête du niveau 1 ; `ProblemRow` gagne `level` et `count`, `home-untested` et les `updates-*` de `HomePage` sont retirés. FPS : la fiche de la config choisie a `space-xxl` en haut et `space-xl` ailleurs (l'inclinaison du panneau mangeait ~10 px), le titre passe à la ligne.
- Branche `fix/store` (fusionnée dans master, v0.3.5) : rails de la Boutique en onglets inclinés (fini le papier froissé), tuiles sans ombre ni soulèvement, mods sensibles voilés (`_sInitialVisibility` warn/hide, réglage « Flouter les mods sensibles », « Afficher quand même » sur la fiche), fiche : miniatures qui tiennent dans la colonne et grande image plafonnée à la moitié de la hauteur pour laisser lire la description. Capture d'une fiche boutique : `tools/shots.sh … --view store-sheet-<id GameBanana>` (réseau). Survol non vu à l'image.
- Branche `feat/mymods-update-image` (fusionnée dans master, v0.3.5) : bouton « Vérifier les mises à jour » sur la fiche d'un mod installé (`store::check_one`, `apply_one`, états dans `detail-check`) ; clic sur la grande image de la fiche = visionneuse plein écran (`ui/viewer.slint`, flèches, Échap). Pas essayé contre le vrai GameBanana.
- **v0.3.5 publiée le 22/12** : tag `v0.3.5` sur `868365a`, CI master `50930539099` verte, CI de release `50932132568` verte (4 fichiers + `SHA256SUMS` + notes) : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.5. Contenu : Boutique en panneau (onglets collés, paliers, parchemin hachuré), mods sensibles voilés, vérification par mod + visionneuse d'images, Accueil par urgence, panneau FPS, logo Geist Mono Bold. 302 tests passés, 14 ignorés. Branche `feat/site` (site web) poussée sur origin, ni PR ni déploiement.
- **22/12, v0.3.6** (branche `polish/v0.3.6`, fusionnée dans master) : relecture complète du code par un sous-agent, puis corrections. Bugs : images de mods sensibles non voilées dans Mes mods, l'Accueil et la fiche hors ligne (`InstalledMod.sensitive`, lu une fois par mod déjà installé) ; « Ajouter depuis mon PC » effaçait les téléchargements d'un import `.cursed` (dossier `cache/add`) ; Boutique vide avec « Masquer les installés » ; recherche découpée en paliers ; état de la fiche faux après un refus ou l'échec d'un autre mod ; galerie qui pouvait montrer la mauvaise image ; PowerShell : accents des chemins (dialogues en UTF-8, script de mise à jour avec BOM). Textes : message « Deadlock mis à jour » (essaie avec tes mods, sinon attends), erreurs traduites (`failure_code`), profil « Principal » affiché « Main » en anglais, notes de version dans la langue du joueur (partie anglaise puis `## Nouveautés…` dans `docs/releases/<tag>.md`). Affichage : ligne GameBanana du Comptoir, noms de mods entiers, slogan, Mes mods étroit.
- Fond de l'appli : le sceau à la craie (`tools/oracle.py`) remplace la ville de nuit de la v0.3.6. RAM non remesurée.
- **`compat.json` se met à jour à la main** : quand un build Deadlock a été essayé en jeu, monter `tested_build` sur `master` ; les applis le lisent au lancement et toutes les 6 h, sans nouvelle version.
- **Captures avec la vraie police** : `SHOTS_ASSETS=~/.local/share/cursed-apple-mod/assets tools/shots.sh …` ; sans elle les images montrent la police de secours, pas ce que voit le joueur.
- **Pas vérifié** : Windows (les deux corrections PowerShell ne sont que compilées par la CI), vrai jeu.
- **v0.3.6 publiée le 22/12** : tag sur `0f4c814`, CI de release `51089063906` verte : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.6.

---

## Reprise précédente — les 13 tâches du plan sont faites

- 21/12, tâche 13 (entretien, `chore: upkeep after the audit`) : fenêtre mémorisée (`Settings.window: Option<WindowPlace>`, `WindowPlace::fit` pure et testée dans `src/config.rs` ; capture `Moved`/`Resized` par `WindowMemory` dans `main.rs`, restauration avant `ui.run()` puis ajustement aux écrans 50 ms après ; `CURSED_SIZE` a priorité et n'est pas enregistré ; sous Wayland la position reste au compositeur). `wire()` découpé en `wire_home`, `wire_library`, `wire_cfg`, `wire_settings`, `wire_shell`, `wire_share`, `wire_onboarding` ; `store.rs` en `store/{page,sheet,downloads}.rs` avec les tests par module (code déplacé). Ajoutés : `SECURITY.md`, `rust-toolchain.toml` (1.100.1 + rustfmt/clippy), job CI `audit` (`cargo audit`, action épinglée par SHA), docs et checklist utilisateur (vrai Windows / vrai jeu) dans `docs/STATUS.md`. Point 8 de la tâche 6 : compaction des emplacements quand `put_first` dépasserait l'ancien maximum (test `put_first_keeps_slots_compact`) ; limite des orphelins sans `slot_meta` laissée (un fichier dont le mod a disparu n'est pas distinguable d'un fichier étranger), notée dans STATUS et dans `task-6-fix-1-report.md`.
- **RAM release du 21/12, 1200×800, faux jeu + 3 mods, 3 lancements, X11** — Accueil 35,3–35,7 Mo (v0.3.2 : 35,8–36,0), Mes mods 33,9–34,2 (37,6–37,7), Boutique 39,5–39,7 (42,2–42,4). Détail dans `docs/STATUS.md`.
- `fmt`, `clippy -D warnings`, tests : propres (**292 passés, 14 ignorés**) ; `cargo audit` : aucune vulnérabilité (8 avertissements transitifs). Binaire Linux release : 20,5 Mo.
- **Non vérifié pour la tâche 13** : la fenêtre mémorisée à l'écran (seuls les tests de `fit` et la compilation couvrent), retour à l'écran après changement d'écran, Windows, vrai jeu, relecture finale de toute la branche. **Publié le 21/12 à la demande de l'utilisateur** : branche poussée, notes `v0.3.3` complétées, fusion dans `master`, CI master `50810497537` verte (Linux, Windows, audit), tag `v0.3.3` sur `e313656`, CI de release `50812261934` verte (5 assets + `SHA256SUMS` + notes).
- 21/12, tâche 12 (clavier et lecteur d'écran) : `702fa86`, `1fad101`, `06ae799`. Tab, Entrée/Espace, flèches dans les listes, focus gardé dans les panneaux puis rendu, rôles et noms partout, « Réduire les animations » dans Réglages. La fonction `accessibility` de Slint n'était pas activée : aucun rôle n'arrivait à un lecteur d'écran avant. Binaire Linux : 19,9 → 20,9 Mo. Règles dans `docs/DESIGN.md`.
- **Piège vu deux fois : un élément invisible posé par-dessus un panneau ou un texte défilant avale les clics**, et les tests au clavier ne le voient pas. `a_click_at_the_centre_of_every_control_presses_it_exactly_once` (`src/ui_tests.rs`) clique partout ; la suite de tests dure environ 40 s à cause de lui.
- `fmt`, `clippy -D warnings`, tests : propres (287 passés, 14 ignorés). Relue deux fois par un sous-agent (jusqu'à `1fad101`) ; `06ae799` relu par l'orchestrateur seulement.
- **Non vérifié pour la tâche 12** : rien vu à l'écran (contour bleu, panneaux, survol), vrai lecteur d'écran, vrai départ et retour de fenêtre au lancement du jeu, compilation Windows (la CI ne tourne que sur `master`, un tag ou une PR). Limites connues : la page derrière un panneau reste lisible par un lecteur d'écran ; au retour d'un panneau, une liste peut défiler un peu si le contrôle était à moitié visible.
- **Site web** (une page, React, FR/EN) : branche `feat/site`, dossier `site/`, dans le worktree `../cursed-apple-mod-site`. Commité en local (`53a3679`), ni poussé ni en ligne. Les captures sont provisoires (faux jeu, mods inventés, français) : il faut de vraies captures FR et EN, une page Boutique sans images de mods non autorisées, et la vidéo des cinq étapes. Liste dans `site/src/shots.ts` et `site/README.md`.

### Tâche 11

- 21/12, tâche 11 (mise en page) : `3f061d4`, `2c7338f`, `0c33777`, `1edb239`, `e4392d1`. Relue par un sous-agent (jusqu'à `0c33777`), corrections vues sur captures. Mes mods : compteurs dans les filtres, noms de héros entiers sur deux lignes, deux colonnes dès 1100 px de liste. Accueil : annonces à côté du loadout dès 1500 px. Fiche : fichiers défilants, « Type de mod » épinglé (dans le défilement si la fenêtre est basse). `Tilt.max-drop` : la pente des boutons et puces est plafonnée à 22 % de leur hauteur.
- **Captures : `tools/shots.sh <dossier>`** (options `--size --lang --side --mods --view --no-build`). Profils temporaires et faux jeu, mais de vraies fenêtres s'ouvrent : demander à l'utilisateur s'il joue. Tout capturer prend environ 2 h, donc filtrer. Le 2560×1400 passe par `SLINT_SCALE_FACTOR=0.75`.
- Non vérifié pour la tâche 11 : l'anglais hors 860×480 et 1200×680 (et pas depuis les dernières corrections), un héros avec sa vraie carte et sa vraie police, une mise à l'échelle Windows à 150 %. Pas fait : images plus grandes sur grand écran (tailles préparées côté Rust).

- 21/12, tâche 10 (design system) : `014ac38` (`docs/DESIGN.md`), `9f125e6` (refactor de tout `ui/`), `37c6a5d` (corrections de relecture et des captures). Jetons uniques dans `Theme` (espacements, textes, 3 durées, `Theme.ease`, un voile `#100e0efa`), composants `Hit`/`Panel`/`Modal`/`Message`, `Chip` unique ; supprimés : `glass.slint`, `TileCard`, `PaperChip`, `GroupButton`, `LanguageOption`, `Alert`, `NoticeBar`, les 10 alias.
- **Inclinaison voulue par l'utilisateur** : avant, tous les boutons avaient -2° et la pente variait seulement avec la largeur (`Tilt` dessine `largeur × tan(angle)` plafonné). Maintenant `Theme.poses` (7 angles) et `Theme.pose(n)` ; chaque contrôle d'une rangée reçoit une `pose` explicite (index du repeater + décalage), jamais déduite du texte ; le contrôle survolé se met à plat. Règle dans `docs/DESIGN.md`.
- Captures avant/après vues (recette `shots10/recipe.sh` dans le scratchpad de la session, non gardée) : niveaux FPS entiers, voile opaque, voisins différents. Reste pour la tâche 11 : « Plus fluide » déborde un peu à droite du panneau de l'étape 2 ; noms de héros qui se chevauchent dans Mes mods ; décalage du dock de téléchargements fixe (`bars * 54px`, app.slint ~988) alors qu'un `Message` sur deux lignes est plus haut. Non vu : le survol, 860×480, l'anglais.


**La v0.3.3 est publiée le 21/12/2026** (tag `v0.3.3` sur `e313656`, CI `50812261934` verte, https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.3). La branche `feat/mod-updates-and-tilt` est fusionnée dans `master` (avance rapide) et `master` est poussé.

- Le 20/12 : DeepSeek (opencode, autre PC) a fait les tâches 6 à 8, puis Opus (orchestrateur) avec des sous-agents Sonnet a relu 6 à 8, corrigé la 8, fait la 9, l'a fait relire et corriger.
- Commits du 20/12 : `08fd3ee` + `fd1a49f` (tâche 6 + corrections), `64200f2` + `7110125` (tâche 7 + corrections), `dd663f3` + `2967342` (tâche 8 + corrections : contrôle RAR avant écriture, plafonds `.cursed`, erreurs typées), `5e11610` + `cafcd44` (tâche 9 + corrections : drapeau hors ligne, `open_url` limité à https/steam, `open_path` pour le journal, `trusted_host` strict, `.err` de mise à jour Windows seulement, chemins PowerShell par `$env:CAM_START`).
- `fmt`, `clippy -D warnings`, tests : propres (254 passés, 14 ignorés). Rien d'essayé sous Windows (`explorer.exe`, `rundll32`, dialogues PowerShell : à vérifier, la CI Windows compile).
- `.superpowers/` (hors git) a été **reconstitué depuis les logs opencode** sur le PC `elios-cachyos` : l'audit (~85 lignes perdues, surtout la section 2.6 « petit système cible » utile à la tâche 10) et les fiches des tâches 6 à 8. Sur l'autre PC, l'original complet existe encore.
- Captures de la tâche 9 vues (profil temporaire, faux jeu) : rien de coupé. Reste vu à l'image : le premier point de la ligne FPS dit « off » en anglais ; le voile derrière le premier lancement laisse lire la page (tâche 10, un seul voile) ; noms de héros qui débordent dans Mes mods (tâche 11) ; bulle des filtres icône seule non vérifiée, pas bornée au bord de la fenêtre.
- Reporté : tâche 6 point 8 (numéros d'emplacement qui montent, limite des orphelins anciens) → tâche 13.

### Choix de l'utilisateur pour la tâche 10 (20/12)

**Chaque bouton a sa propre légère inclinaison** (vu sur la capture du premier lancement : UTILISER, PARCOURIR…, DÉTECTER, CONFIGURER PLUS TARD, SUIVANT penchent chacun un peu différemment). L'utilisateur adore : « très organique, ça épouse parfaitement ce que ce mod manager doit être ». **À garder et à étendre à tous les boutons et contrôles de l'appli** dans le design system unique. Toujours valable : rien ne bouge au repos, pas de bord déchiré, pas de halo, pas de pulsation, pas de carte arrondie.

---

## Reprise immédiate — branche `feat/mod-updates-and-tilt` (suite de la v0.3.3)

**La v0.3.3 est publiée le 21/12/2026** (tag `v0.3.3` sur `e313656`, CI `50812261934` verte). La branche `feat/mod-updates-and-tilt` est fusionnée dans `master` (avance rapide) et `master` est poussé.

- Plan : `docs/superpowers/plans/2026-12-19-mod-updates-and-tilt.md` (13 tâches). Spec : `docs/superpowers/specs/2026-12-19-mod-updates-and-tilt-design.md`.
- Méthode : un sous-agent Sonnet par tâche, puis une relecture par un autre, puis les corrections. Une seule tâche à la fois (mêmes fichiers, 7 Go de RAM).
- Sur la machine de dev seulement, hors git : l'audit du 19/12 (`.superpowers/AUDIT-2026-12-19.md`), le journal des tâches et le texte complet du plan (`.superpowers/sdd/2026-12-19-mod-updates-and-tilt/` : `progress.md`, `plan-full.md`, rapports). À lire avant de reprendre. Ne pas publier l'audit avant les corrections.

### Fait (tâches 1 à 13)

| # | Tâche | État |
|---|---|---|
| 1 | Encart au lancement : mods à mettre à jour, « Tout mettre à jour » | relu |
| 2 | Jouer et onglets de la barre latérale inclinés, mouvement au survol seulement | relu |
| 3 | Avertissement quand Deadlock est plus récent que le dernier build testé (`compat.json`, `src/compat.rs`) | relu et corrigé |
| 4 | Titres de page : même bloc incliné immobile partout (`TitleTag`) | relu |
| 5 | Accueil vivant : annonces Deadlock, nouveautés de l'appli, loadout, derniers mods (`src/news.rs`, `ui/news.slint`) | relu et corrigé |

Dernier commit de code de cette étape : `1e51a5e`. Les tâches 6 à 13 ont suivi du 20 au 21/12 (commits listés dans les sections par tâche et dans `progress.md` hors git). Dernier état vérifié : 292 tests passés, 14 ignorés, `fmt`/`clippy`/`cargo audit` propres. RAM release après la tâche 13 dans `docs/STATUS.md`.

### Fait ensuite (tâches 6 à 13)

6. Placement des mods journalisé et réparé (fini les `pakNN` tronqués/orphelins) — `08fd3ee`, `fd1a49f`
7. Mods jamais perdus : corbeille, restauration, `library.json` illisible — `64200f2`, `7110125`
8. Contenu d'un fichier partagé ou d'un lien montré avant application — `dd663f3`, `2967342`
9. Premier lancement, hors ligne, textes — `5e11610`, `cafcd44`
10. Un seul design system — `014ac38`, `9f125e6`, `37c6a5d`
11. Responsive partout, de 860×480 à 2560×1400 — `3f061d4`, `2c7338f`, `0c33777`, `1edb239`, `e4392d1`
12. Clavier et lecteur d'écran — `702fa86`, `1fad101`, `06ae799`
13. Entretien, fenêtre mémorisée, découpage, CI, RAM — `chore: upkeep after the audit`

Déjà repéré pour la tâche 11 : sur grand écran l'annonce de l'Accueil reste à 400 px et la moitié droite est vide ; les deux alertes de mise à jour doivent tenir sur une ligne ; le panneau « Quoi de neuf » est trop grand quand il y a peu de texte ; `DeadlockNews` et `AppNotes` sont écrits deux fois dans `ui/home.slint`. Pour la tâche 12 : `Text` cachés (`ghost`, `play-ghost`) à exclure du lecteur d'écran, onglet survolé quand le jeu se ferme. Après la tâche 13 : relecture de toute la branche.

### Avant une release

- `compat.json` doit être sur `master` pour que l'avertissement marche (404 avant). Le numéro `27334807` est à confirmer par l'utilisateur après une vraie partie avec mods. Après une mise à jour de Deadlock sans souci, changer ce numéro sur `master` suffit.
- À vérifier par l'utilisateur : la vraie police de Deadlock dans Jouer, les onglets et les titres ; Windows ; le vrai jeu.
- Décisions en attente : le fond de l'appli. Le site web du gestionnaire vient ensuite.
- Choix de l'utilisateur à garder : rien ne bouge au repos, pas de bord déchiré sous les titres, pas de halo, de pulsation ni de carte arrondie.

---

## v0.3.3 (état précédent)

- Depuis v0.3.2 : `2a4c849` l'offre de mise à jour s'affiche aussi barre repliée (icône) et l'appli revérifie toutes les 6 h ; PR Dependabot n°4 à 8 fusionnées (sevenz-rust2 0.28, checkout 7, upload-artifact 7, download-artifact 8, action-gh-release 3 : premier passage du job release avec elles en v0.3.3) ; `acf82cd` + `c0546f6` « Trouver des mods pour X » → `store-find-hero(lib-hero)` : Skins + héros (`store::show_hero_skins`, `hero_position` via `classify::canonical_hero`), en attente dans `wanted_hero` si la liste des héros n'est pas arrivée ; `reload` l'efface.
- Branches : nettoyées, seul `master` reste.
- Connu : si `gamebanana::categories()` échoue au démarrage, rien ne réessaie (Boutique sans sous-catégories ni filtre héros). Non vérifié à l'image (pas de captures demandées) ; revue par sous-agent Sonnet sans bug.

---

## v0.3.2 (état précédent)


## Reprise immédiate — v0.3.2

- La mise à jour intégrée v0.3.0 → v0.3.1 a été validée par l'utilisateur sur sa machine.
- Depuis la v0.3.1 (`893cb0f`) : `bee92a5` « Quoi de neuf » sans `**`/backticks (`update::plain_notes`), `9dd7dce` « Sans mods » remet les mods à la fermeture du jeu (`App::vanilla_run`, `put_mods_back`, aussi à la sortie de l'appli si le jeu est fermé), `4555431` rail de la Boutique proportionnel à la hauteur (`scrap`) et minimum 860×480, `397c750` papier du rail atténué par la couleur et non l'opacité (le moteur logiciel laissait voir ombre et facettes : scintillement), `5e01f16` miniatures : la grille envoie `view(from, to)` = rangées à l'écran ± 1 (au lieu de blocs fixes de 20 qui laissaient vides les rangées basses sur un écran 2K). Puis `chore: v0.3.2` + `docs/releases/v0.3.2.md`.
- **Non vérifié à l'image** (l'utilisateur jouait, puis a demandé « pas de captures, aie foi en ton code ») : scintillement du rail et miniatures 2K. Seuls les tests unitaires et clippy couvrent ces changements.
- Crash rapporté par un ami : `FATAL ERROR: Unable to find child 'mod_christmas_broker' in layout file 'panorama/layout/citadel_hud_bar_player.xml'`. Le jeu de base n'a pas ce fichier (il a `citadel_hud_top_bar_player`) et aucune de ses interfaces ne contient cet id : vient d'un mod, très probablement deux variantes de Top Bar Plus mélangées fichier par fichier. Idée de vérification santé : deux mods actifs qui partagent presque tous leurs fichiers → « sans doute deux versions du même mod ».
- Captures : ne jamais ouvrir de fenêtre pendant que l'utilisateur joue (pas de Xvfb sur la machine) ; builds en `nice -n 19`.

---

## v0.3.1 (état précédent)


## Reprise immédiate — v0.3.1 publiée

- Décision prise : **on regroupe les P1 de l'audit dans la v0.3.1** (« on lance tout »). Fait depuis `ff07b2b`, un commit par sujet :
  - `6d55e11` fichiers corrompus : `config::write_atomic` (temp + fsync + `.bak` + sync du dossier), `config::quarantine` (`<nom>.corrupt-<horodatage>`), utilisés par `Settings` et `Library`. Testé aussi en vrai (XDG temporaire, `library.json` tronqué → mis de côté, notice en français).
  - `95de398` `cargo fmt` sur tout le dépôt (le code n'était pas formaté ; la CI le vérifie maintenant).
  - `1b05b57` i18n : `struct Notice { code, arg, error }` dans `main.rs`, `say_code` / `say_error`, statuts d'onboarding et de Partage en codes ; Slint traduit tout dans `say(code, arg)` (`ui/app.slint`). 55 entrées `.po` mortes retirées. Test `every_ui_text_has_a_french_translation_and_every_code_a_text`. Le détail brut (erreur OS, serde) reste en anglais en fin de message ou dans le journal.
  - `7f17a0c` + `3b4e459` mise en page : barre de défilement dans `SmoothFlick`, barre latérale serrée sous 640 px de haut + défilement de secours + repli auto sous 1000 px de large (`narrow-open`, sans toucher au réglage enregistré), Mes mods (panneau héros après la liste, filtres sur 2 lignes `Kinds.all-first/rest`, lignes compactes < 600 px, « Passer devant » en flèche `icons/first.svg`, titre qui rétrécit), Réglages défilable. Fenêtre : défaut 1200×680, minimum 860×520 (sous ~512 px la Boutique impose sa hauteur). `ActionButton` a un rôle et un libellé accessibles (`spoken`).
  - `a9b4dd1` CI : push sur `master`, `fmt --check` + `clippy -D warnings` (Linux), `contents: read` sauf le job release, actions épinglées par SHA, `.github/dependabot.yml`, notes de version lues dans `docs/releases/<tag>.md` (le job échoue si le fichier manque). `docs/releases/v0.3.0.md` archivé.
  - `b375bd9` plafonds : 8 Gio décompressés par archive (`archive::extract_within`, `ArchiveError::TooBig`), téléchargement GameBanana coupé au-delà de 2× la taille annoncée + 16 Mio.
  - `0631041` `local::NoDialog` (notice `no-dialog` sans kdialog/zenity), pulsation Boutique 320 ms ease-out / 900 ms, README FR.
  - Commit de version `chore: v0.3.1` + `docs/releases/v0.3.1.md`.
- Outil de captures : `CURSED_SIZE`, `CURSED_PAGE`, `CURSED_SNAPSHOT` sur le profil `/tmp/opencode/audit/frfull` et le faux jeu `/tmp/opencode/audit/game/Deadlock` (toujours `CURSED_GAME_DIR` vers le faux jeu : sinon l'appli trouve le vrai Deadlock et `sync()` le dossier addons).
- **v0.3.1 publiée le 2026-12-17** : tag `v0.3.1` sur `ff7dbbd`, CI master `50106928168` puis release `50110735869` vertes (premier passage du nouveau workflow : fmt, clippy, notes depuis `docs/releases/v0.3.1.md`). Vérifié depuis la release : `sha256sum -c` OK sur les 4 fichiers, `.run` installé dans un HOME temporaire (`--version` → `cursed-apple-mod 0.3.1`, icône à un seul `<svg>`, désinstallation OK), `releases/latest` → `v0.3.1`.
- **Prochaine vérification (à faire par l'utilisateur)** : ouvrir la v0.3.0 installée sur la machine de dev → l'encart « Passer à la version 0.3.1 » doit apparaître ; clic → téléchargement, SHA-256, relance en 0.3.1. Et l'installeur Windows sur une vraie machine.
- **Pas fait (audit, à garder pour la suite)** : navigation clavier / focus visible, signature des binaires, `rust-toolchain.toml`, `cargo audit`, captures UI en CI, « SANS MODS » quand on relance par Steam, barre de notice qui recouvre le bas des pages, rail de catégories de la Boutique coupé sous ~560 px, restauration depuis `.bak` proposée dans l'appli, détails d'erreurs bas niveau en anglais.

---


## Audit du 17/12 (avant la v0.3.1)

- **Commit actuel : `e2cdb01`** (`fix: flat SVG icon so Qt and KDE render it`), poussé sur `origin/master`. Working tree propre. **Aucune release ni tag au-delà de `v0.3.0`.** La v0.3.0 publiée contient encore l'ancien SVG (icône cassée sous KDE).
- **Audit complet fait avant toute nouvelle release : `docs/AUDIT-2026-12-17.md`** (à lire en premier). Rien n'a été corrigé d'autre que l'icône. Points saillants :
  1. **Mise en page cassée aux tailles réelles** : à la taille par défaut `1060×680`, titre « TOUS MES MO… » tronqué, lignes « LONG … »/bouton « PASSER DEVANT », rangée Loadout de l'Accueil coupée en bas, carte FPS coupée au ras de la barre du bas ; `compact` masque les libellés de type (filtres en icônes seules, nom du type dans les lignes) pour toute fenêtre < ~1440 px. À `860×560` (minimum déclaré), Mes mods/Boutique/Partage débordent à droite, « SANS MODS » et le bas des Réglages sont coupés, et 560 px dépasse la hauteur logique d'un 1366×768 à 150 %.
  2. **Fichiers corrompus écrasés au démarrage** : `library.json` invalide → bibliothèque vide réécrite par `sync()` ; `settings.json` invalide → défauts réécrits aussitôt (`last_seen`). Aucune sauvegarde `.corrupt`. Testé dans un XDG temporaire.
  3. **Anglais dans l'UI française** : 52 `app.notice = Some((…))` bruts en anglais dans `main.rs`/`store.rs`, statuts d'onboarding codés en dur en anglais, détail anglais des erreurs de mise à jour (« checksum mismatch… » tronqué), résumés Partage et erreurs des couches basses en anglais. Les 246 `@tr` des `.slint` sont traduits ; les codes `notice-code` aussi.
  4. **CI / release** : la CI ne se déclenche pas sur `master` (`branches: [main, v1]`), pas de clippy en CI, `contents: write` global, actions non épinglées par SHA, notes de release non automatisées (`body_path` absent, `gh release edit` manuel). Pas de `rust-toolchain.toml` ni d'audit de dépendances.
  5. **Divers** : pulsation 650 ms en boucle dans la Boutique (hors spec 120–360 ms ease-out) ; accessibilité quasi absente (10 attributs `accessible-*`, pas de navigation Tab/focus) ; sélecteur de fichiers Linux silencieux sans `kdialog`/`zenity` ; archives/téléchargements sans plafond de taille ; « SANS MODS » laisse le jeu sans mods si on relance par Steam ; ~49 entrées `.po` mortes ; README français dit encore « Première version. » ; RAM v0.3.0 au repos ~17 Mo RSS.
- **Décision en attente (utilisateur)** : sortir une **v0.3.1** rapide avec le seul correctif d'icône, ou regrouper d'abord les P1 (sauvegarde des fichiers corrompus, i18n des notices, mise en page). Ne pas taguer/pousser de release sans son accord.
- **Si v0.3.1** : bumper `Cargo.toml` (+ `Cargo.lock` via build), vérifier `cargo test --locked` + `cargo clippy --all-targets --locked`, commit `chore: v0.3.1 …`, tag `v0.3.1`, pousser tag + master, CI, ajouter les notes françaises (`gh release edit` ou `docs/releases/v0.3.1.md` + `body_path` une fois la CI améliorée), télécharger et vérifier `sha256sum -c` + `.run` dans un HOME temporaire, installer sur la machine de dev et vérifier l'icône dans Plasma. Une mise à jour depuis la fenêtre (v0.3.0 → v0.3.1) réécrira `~/.local/share/icons/.../cursed-apple-mod.svg` au lancement suivant via `desktop::install` (SVG embarqué neuf), donc l'icône se corrige sans réinstallation.
- **Machine de dev** : v0.3.0 installée dans `~/.local/bin/cursed-apple-mod` (+ `cursed-apple-mod-uninstall`), icône SVG déjà remplacée à la main par la version plate dans `~/.local/share/icons/hicolor/scalable/apps/cursed-apple-mod.svg`. Captures et outils d'audit dans `/tmp/opencode/audit/` et `/tmp/opencode/icons/render_qt` (Qt6Svg, `QT_QPA_PLATFORM=offscreen ./render_qt <svg> <png>`) — temporaires.

---

## Où on en est (v0.3.0)

- Branche `master`, commit de version `e0db790`, tag `v0.3.0` : **la release v0.3.0 est publiée** (CI `50081618777` verte, 5 assets + `SHA256SUMS` vérifiés, notes de version en français). Dernier commit sur `master` : `e2cdb01` (icône plate, non publiée).
- **Installeurs et mise à jour intégrée : tâches 1 à 7 du plan `docs/superpowers/plans/2026-12-17-installer-and-update.md` faites et commitées** (spec `docs/superpowers/specs/2026-12-17-installer-and-update-design.md`).
  - 1 (`9828d70`) : `--version` / `--help` sans fenêtre (`cli_text` dans `src/main.rs`).
  - 2 (`6269c1f`) : `src/update.rs` : SHA-256 pur (sans dépendance), `Offer`/`parse_release`/`parse_sums`, `download` en flux vérifié par SHA-256, `install` Linux (rename atomique + `sh` détaché qui attend le PID puis relance) / Windows (`.ps1` caché : attend le PID, `Move-Item -Force`, `Start-Process`), `latest()`, `CURSED_UPDATE_API` pour un faux serveur local. `newer()`/`LATEST`/`TAGS` remplacés par `latest()`/`api_root()`.
  - 3 (`524864c`) : installeur Linux `.run` par utilisateur + désinstalleur (`packaging/installer-linux.sh`, `make-linux-installer.sh`, `cursed-apple-mod-uninstall.sh`).
  - 4 (`2d33f83`) : Inno Setup (`packaging/cursed-apple-mod.iss`) + icône `.ico` 16–256 px.
  - 5 (`86b3603`) : CI : chaque job construit et teste son installeur, envoie binaire brut + installeur en artefacts ; job `release` séparé sur tag `v*` qui écrit `SHA256SUMS` et publie les 4 fichiers + checksums.
  - 6 (`2e52a54`) : encart de mise à jour dans la barre latérale (« Passer à la version X » → « Téléchargement… N % » + barre → « Redémarrage… »), notice d'échec codée `update-failed` avec action « Ouvrir la page » (`notice-action` entier 0/1/2), traductions FR.
  - 7 : `README.md`, `docs/STATUS.md`, ce handoff.
- **Icône unifiée** (commit `fix: embed the app icon in the Windows exe`) : `ui/brand/icon.png` = rendu de `packaging/cursed-apple-mod.svg` (icône du menu Linux), `.ico` générée depuis ce SVG, et `packaging/cursed-apple-mod-icon.obj` (généré par `packaging/make-windows-icon.sh`, lié par `build.rs` sous Windows) incruste l'icône dans l'exe Windows brut ; la CI Windows vérifie l'icône de l'exe installé.
- **Correction icône Linux (après v0.3.0)** : `packaging/cursed-apple-mod.svg` contenait un `<svg>` imbriqué ignoré par Qt/KDE (icône = carré sombre dans Plasma). SVG aplati (rendu rsvg identique à `icon.png`, vérifié avec Qt6Svg), test CI `un seul <svg>` ajouté. **À sortir en v0.3.1** (la v0.3.0 publiée contient l'ancien SVG).
- **v0.3.0 est sortie le 2026-12-17** (tag `v0.3.0` sur `e0db790`, CI `50081618777` verte). Vérifié depuis la release : `sha256sum -c` OK sur les 4 fichiers, `.run` installé dans un `HOME` temporaire (`--version` → `cursed-apple-mod 0.3.0`, icône présente, désinstallation OK), notes de version en français sur GitHub.
- **Prochaine étape : essayer l'installeur Windows sur une vraie machine** (installation, raccourcis, icône, lien `cursed-apple-mod:`, `--version`, désinstallation) ; le `.run` v0.3.0 est déjà installé sur la machine de dev (icône Plasma cassée → cause trouvée et corrigée dans `e2cdb01`, voir l'audit) ; puis, à la prochaine version, vérifier la mise à jour réelle depuis la fenêtre (v0.3.0 → v0.3.x). Ne jamais pousser, taguer ni publier sans demander (le commit de docs/audit du 17/12 soir a été poussé sur `master` uniquement pour permettre la reprise ailleurs).
- La mise à jour réelle depuis la fenêtre (v0.3.0 → version suivante) reste à voir à la sortie d'une version plus récente (ou d'un tag de test) ; le flux complet a été validé localement avec un faux serveur : encart, clic, téléchargement, SHA-256, remplacement, relance, et échec d'empreinte (binaire inchangé, notice + « Ouvrir la page »). Pour refaire l'essai : `CURSED_UPDATE_API=http://127.0.0.1:<port>` sert `/latest` et `/tags/v<version>` avec des assets pointant vers le serveur, dont `SHA256SUMS`.
- RAM non remesurée depuis l'ajout de l'encart (a priori négligeable).

---

# Historique — reprise au 2026-12-16 (v0.2.x)

À lire en premier dans une conversation neuve, avec la spec et les plans
cités plus bas.

## Où on en est

- Branche de travail **`master`**, commit **`c0de2af`** (= tag **`v0.2.0`**,
  = `origin/master` et `origin/feat/ui-revamp`). La PR #3 (`feat/one-click`)
  est fusionnée dans `v1` (commit de fusion `0de5142`) ; tout `feat/one-click`
  et tout `feat/ui-revamp` sont dans `master`. La branche locale `v1` est
  restée en retard sur `origin/v1` : ne pas s'en servir sans la mettre à jour.
- **Refonte UI/UX terminée : tâches 1 à 11 du plan
  `docs/superpowers/plans/2026-12-15-ui-ux-revamp.md` faites et commitées.**
  - 1 : règle de mise à jour par ids (`store::update_need`), badge « Choisir » ;
  - 2 : profils dans `Library` (`Profile`, migration « Principal ») ;
  - 3 : corbeille 7 jours (`data/trash/<id>/entry.json`, `trash`, `restore`,
    `purge_trash` au démarrage) ;
  - 4 : mise à jour en un clic (file `VecDeque`, `update_one`, `update_all`,
    `updates-auto` / `updates-choose`) ;
  - 5 : Jouer + menu des profils dans la barre latérale, wordmark entier,
    accueil allégé ;
  - 6 : Mes mods (recherche `matches`, ajout depuis le PC, corbeille avec
    panneau « Restaurer », messages codés `notice-code`/`notice-arg`) ;
  - 7 : partage en deux boutons (`local::save_file`, `pick_file_with`), import
    vers un nouveau profil `Config de <nom>`, progression + annulation ;
  - 8 : textes sans jargon (Boutique, FPS, Réglages avec bloc « Avancé »),
    `readable_name` pour les fichiers de la fiche boutique ;
  - 9 : raccourcis clavier (`Ctrl+1…6`, `Ctrl+F`, `Échap` dans l'ordre
    « Quoi de neuf » → menu/confirmation → corbeille → fiche ; pas de raccourci
    Jouer) ;
  - 10 : « Quoi de neuf » (`Settings.last_seen`, `should_show`, `notes`,
    `plain_notes`, fenêtre avec « Compris », rien au premier lancement ni hors
    ligne) ;
  - 11 : animations (Accueil aussi en `Reveal`, survol des cartes de la
    Boutique avec bord + soulèvement 3 px), mesure RAM, `README.md`,
    `docs/STATUS.md`, ce handoff.
- **Ajustements du 2026-12-16** : import automatique des polices et des
  portraits dans `data/assets/` (`assets::load_fonts`, `Portraits::new`),
  rails de la Boutique en papier froissé (`CrumpledPaper` dans
  `ui/widgets.slint`, utilisé par `ui/store.slint`).
- **DA « La planque »** (plan `docs/superpowers/plans/2026-12-15-da-planque.md`,
  D1 à D6) : faite et commitée avant la refonte.
- **Release v0.2.0 : publiée le 2026-12-16.** Le commit de version
  `chore: v0.2.0` (`6f644d5`) est dans l'historique ; le tag `v0.2.0` pointe
  sur `c0de2af` et est poussé sur `origin`. La CI (run `49693946114`,
  https://github.com/melioooooo/cursed-apple-mod/actions/runs/49693946114)
  est verte sur Linux et Windows ; la release GitHub est en ligne
  (https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.2.0) avec
  `cursed-apple-mod-linux-x86_64` (18 513 000 octets) et
  `cursed-apple-mod-windows-x86_64.exe` (14 179 840 octets). Rien à refaire
  côté git : PR #3 fusionnée, `master` poussé, tag poussé, release publiée.
  Les binaires publiés n'ont pas encore été lancés après téléchargement.

## v0.2.1, partie 1 : écarts avec la maquette (2026-12-16)

Binaire Linux de la release lancé après téléchargement : OK (6 pages,
38,8 Mo RSS). Puis écarts avec la maquette « La planque » corrigés sur
`master` (`660a596`…`feacf9c`) :
- noms des héros dans le lettrage du jeu : SVG en clair dans
  `panorama/images/heroes/hero_names/*.vsvg_c`, découpé par
  `Portraits::name_art` et gardé en `data/assets/heroes/<nom>_name.svg`
  (table `name_file` pour les codenames) ; les 44 héros vérifiés
  (`assets::tests::real`) ;
- Accueil : 3 photos du loadout à 1280×800, phrase « N mods actifs dans le
  profil X. Les FPS… », avertissement « mods plus anciens » réduit à un
  nombre (pluriels `@tr(… | … % n)`) ;
- Mes mods : nom du type à côté de chaque mod ;
- Boutique et fiche : « par auteur » (`ModSummary.author`), description
  sous la galerie avec ses paragraphes (`strip_html` garde les retours),
  stats à droite, avertissement « en partie masqué par » dans la fiche.
Écart laissé : filtres de Mes mods à droite (ne tiennent pas dans la
colonne de gauche à 1280 px). Corrigés ensuite (`104e949` et suivant) :
loupe dans les champs de recherche, tailles en Ko/Mo, page Partage,
phrase de conflit « « A » passe devant « B » : mêmes fichiers. »
(`Problem.other` porte le perdant). Finitions : images en fondu
(`FadeImage`), molette fluide (`SmoothFlick`), pages en fondu, tuiles en
cascade et soulevées au survol, fiche qui monte, tuiles fantômes pendant
le chargement d'une catégorie.

## v0.2.1, partie 2 : Boutique, mises à jour du jeu, animations (2026-12-16)

- **Boutique sans rien sur le disque** (`d6f5800`) : miniatures et images
  des fiches restent en mémoire (`images::thumb`/`full` passent par
  `fetch`, plus de `cached_bytes`). Seules les images des mods installés
  sont gardées, dans `cache/pictures`, triées au lancement par
  `images::prune`. Les anciens `cache/thumbs` (19 Mo chez Elio) et
  `cache/previews` sont supprimés au lancement.
- **Boutique plus rapide** : pages de 50 (`gamebanana::PER_PAGE` ; la
  recherche reste à 15, GameBanana ignore la taille), miniatures 6 par 6
  (`THUMB_WORKERS`, une page en ~3 s au lieu de ~8 s), page suivante
  demandée 3 rangées avant la fin. Compteur « 250 / 7 831 » à côté de
  l'étiquette de catégorie (`_aMetadata._nRecordCount`, `parse_total`),
  message après 5 s d'attente, bouton « Réessayer » sur erreur.
- **Mises à jour du jeu** (`835a3ca`) : « Jouer » remet aussi les convars
  FPS (plus besoin de « Réparer »). Nouveaux avertissements de l'Accueil :
  `gameinfo-unknown` (gameinfo.gi sans `SearchPaths` lisible : avant, les
  mods étaient coupés sans rien dire), `steam-updating` (`StateFlags` ≠ 4
  dans `appmanifest_1422450.acf`), `quick-exit` (le jeu s'est fermé moins
  d'une minute après le lancement avec des mods). Le `buildid` Steam est
  gardé dans `settings.last_build` : à un nouveau build, notice « Deadlock
  a été mis à jour… ». Les mises à jour GameBanana des mods étaient déjà
  vérifiées à chaque lancement.
- **Icônes animées** (`3a1eb69`) : barre latérale et rail de la Boutique,
  survol = icône soulevée (+ rangée décalée / papier sorti), clic = icône
  écrasée, sélection = petit rebond (`cubic-bezier(0.34, 1.56, 0.64, 1)`).
  Le survol n'apparaît pas dans les captures `CURSED_INPUT` (le pointeur
  réel du compositeur l'annule) : à vérifier à la main.
- Raven (`operative`) n'est jouable que dans les Hero Labs : retiré des
  sélecteurs de Mes mods et de la Boutique (`classify::lab_hero`), ses mods
  vont dans « Sans héros ». Un héros sans lettrage dans le jeu a son nom
  tapé en VALVE Pulp (`e7da6f0`).
- Pas testé dans le vrai jeu : la notice de nouveau build, `quick-exit`,
  `steam-updating` (pas d'install Steam dans le dossier de test isolé).

## Dernière vérification (2026-12-16)

- `cargo test` : 139 tests passés, 13 ignorés ; `cargo clippy --all-targets`
  propre.
- Captures debug `CURSED_PAGE=0,1,2` conformes (Accueil, Mes mods, Boutique),
  menu des profils ouvert, survol d'une tuile de la Boutique : bord noir et
  tuile soulevée de 3 px. Avec le vrai dossier Deadlock : 44 cartes de héros et
  4 polices importées dans `assets/` (test ignoré `assets::tests::real` et
  captures Mes mods / Boutique avec les vrais visuels et les rails en papier
  froissé). `Portraits` relit ses PNG sans dossier de jeu ; `load_fonts` retombe
  sur le dossier du jeu si la copie échoue.
- Bascule de profil réelle sur binaire release (fixture à 2 profils, clic
  XTEST) : « Principal » → « Fun », `active` passe à 1, mods 3–4 activés,
  paks resynchronisés.
- RAM release (fenêtre 1200×800, `smaps_rollup`, rendu logiciel) : Accueil
  38,3–38,7 Mo RSS / 30,0–30,3 Mo PSS ; Boutique 39,0 Mo RSS à 5 s et à 5 min ;
  après bascule de profil 37,8 → 38,0 Mo RSS. Cible ≤ ~50 Mo tenue ; plein
  écran non remesuré.

## Vérifications restantes après la release

Deadlock est installé sur la machine de dev
(`/home/elio/.steam/steam/steamapps/common/Deadlock`) : les 44 portraits et les
4 polices ont été importés et vérifiés. Restent à tester sur une machine avec
le jeu : le flou derrière la fiche, les crans et configs FPS en jeu, la
comparaison du `gameinfo.gi` réel, la bascule FR sur session déverrouillée.
Les binaires publiés dans la release v0.2.0 (Linux glibc 2.35, Windows)
restent à lancer après téléchargement. Windows n'a jamais été utilisé par une
personne. Le plein écran 1080p n'a pas été remesuré après la refonte.

## Nouveautés du 23/12/2026 (v0.6.0)

- **Essayer seul** : `try_alone` (`src/main.rs`) réutilise `Library::only`, qui
  vaut maintenant aussi pour un mod éteint. `vanilla_run` remet le reste.
- **Depuis Steam** : `src/steam.rs`, drapeau `--before-game`. Ne touche que
  `gameinfo.gi`, jamais `library.json`. Lit `localconfig.vdf`, ne l'écrit pas.
  Pas essayé avec le vrai Steam, ni sous Windows.
- **Mods touchés par une mise à jour** : `src/originals.rs`, sommes de contrôle
  dans `data/originals.json`. `outdated` (par date) ne sert plus que pour les
  mods installés après la mise à jour.
- **Choisir qui gagne** : `Library::choices` (fichier -> mod) ; les fichiers
  choisis sont réunis dans `data/picks/<empreinte>.vpk`, placé en premier.
- **Faire de la place** : `Library::unused`, `off_since`, `empty_trash`.
- **Mes games en ligne** : `src/online.rs`, éteint par défaut. Scores dans
  `data/matches-online.json`, matchs complets dans `data/matches/` comme avant.
  Testé contre un faux site, pas contre le vrai.

## Outils de vérification sans le jeu

L'appli sait se capturer seule en build debug (`#[cfg(debug_assertions)]`) :
`CURSED_PAGE` (0 accueil … 5 réglages), `CURSED_SIZE` (ex. `1200x800`),
`CURSED_SNAPSHOT=<png>`, `CURSED_WAIT=<s>`, `CURSED_INPUT="1.5:c:x,y;3:s:x,y,-900;4:t:texte;5:k:ctrl+2"`
(coordonnées logiques = pixels de la capture pour `CURSED_SIZE=1200x800`),
`CURSED_GAME_DIR`, `CURSED_BIG`. Avec un faux dossier de jeu et des XDG séparés
pour ne rien toucher de réel :

```sh
O=/tmp/fake   # contient Deadlock/game/citadel/{gameinfo.gi,addons/}
env XDG_DATA_HOME=$O/share XDG_CACHE_HOME=$O/cache XDG_CONFIG_HOME=$O/config \
  CURSED_GAME_DIR=$O/Deadlock CURSED_PAGE=1 CURSED_SIZE=1200x800 \
  CURSED_SNAPSHOT=/tmp/shot.png LANG=fr_FR.UTF-8 LANGUAGE=fr cargo run
```

Un faux dossier de jeu ne fournit ni polices ni cartes : pour voir les vrais
visuels sans toucher à l'installation réelle, fabriquer un dossier avec
`game/citadel/addons/`, `gameinfo.gi`, `panorama/fonts` et `pak01_*.vpk` liés
en symbolique vers le vrai Deadlock, et le passer à `CURSED_GAME_DIR` avec des
XDG séparés (le cache d'images est dans `data/assets/heroes/`).

Pour piloter le **binaire release** (sans `CURSED_INPUT`) sur X11
(`env -u WAYLAND_DISPLAY`) : le lancement release est unique par dossier de
données (`single::claim`), donc utiliser un dossier XDG par instance. Clics
via Python Xlib + XTEST (`root.warp_pointer` puis `xtest.fake_input`) sur la
fenêtre trouvée par `_NET_WM_PID` = pid du processus. Repères 1200×800 :
sélecteur de profil `(118, 636)`, lignes du menu Profil `(100, ~458)` pour le
premier, `(100, 492)` pour le deuxième. Les coordonnées du menu dépendent de la
hauteur de la fenêtre (`y = max(12, height - menu_height - 176)`).

## Règles du projet

- Rust 2024 + Slint 1.19, **rendu logiciel** (RAM ≤ ~50 Mo au repos) : pas de
  rotation (formes inclinées = `Path`, composant `Tilt`), images préparées en
  Rust à la taille exacte (le rendu les agrandit sans lissage).
- Slint écrit les nombres avec la virgule de la langue : ne jamais construire
  un `commands` de `Path` en concaténant des nombres, utiliser `MoveTo`/`LineTo`.
- Le `max-width` d'un layout est le plus petit de ses lignes : une ligne de
  boutons à largeur fixe doit finir par `Rectangle { horizontal-stretch: 1; }`.
- Chaque texte `@tr` a sa traduction ajoutée à la main dans
  `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` (contexte vide).
- Boutons : marge ≥ 10 px vertical, ≥ 18 px horizontal, ≥ 8 px entre voisins ;
  animations 120–360 ms, `ease-out` (sauf barre de progression linéaire),
  jamais en boucle au repos.
- `cargo test` et `cargo clippy --all-targets` propres à chaque commit. Le repo
  n'est pas propre sous `cargo fmt` : ne formater que ses propres lignes.
- Pas de nouvelle dépendance. Ne jamais pousser, fusionner, taguer ni publier
  sans demander.
- Un commit par tâche avec le message exact du plan.

## Liens

- **Audit du 17/12/2026 (fonctionnalités, glitches, bonnes pratiques) : `docs/AUDIT-2026-12-17.md`**
- Spec installeurs et mise à jour : `docs/superpowers/specs/2026-12-17-installer-and-update-design.md`
- Plan installeurs et mise à jour : `docs/superpowers/plans/2026-12-17-installer-and-update.md`
- Spec refonte : `docs/superpowers/specs/2026-12-15-ui-ux-revamp-design.md`
- Plan refonte : `docs/superpowers/plans/2026-12-15-ui-ux-revamp.md`
- État détaillé et mesures : `docs/STATUS.md`
- Maquette validée (Design artifact) :
  https://claude.ai/artifact/14WCRt7zBdefQywjDP2jnu
