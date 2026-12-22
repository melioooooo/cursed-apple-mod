# Cursed Apple's Mods — où on en est

Mis à jour le 2026-12-21. Branche de travail : `master` (**les 13 tâches du plan du 19/12 sont faites** ; état et reprise dans [`docs/superpowers/handoff.md`](superpowers/handoff.md)). La **v0.3.4 est publiée** le 21/12/2026 (tag `v0.3.4` sur `c1672a1`, CI `50822754561` verte : audit, builds Linux et Windows, installeurs, release ; 4 fichiers + `SHA256SUMS` + notes en français ; bouton « Vérifier les mises à jour » sur Mes mods). Avant : **`v0.3.3`** (tag `v0.3.3` sur `e313656`, CI `50812261934` verte : les 13 tâches du plan, notes en français). Auparavant : **`v0.3.2`** (correctifs Boutique, « Sans mods », Quoi de neuf ; voir `docs/releases/v0.3.2.md`). Avant : **`v0.3.1`** (tag sur `ff7dbbd`, CI `50110735869` verte, fichiers vérifiés) : corrections P1 de l'audit (fichiers corrompus, i18n, mise en page, CI, plafonds) ; détail dans le handoff et `docs/releases/v0.3.1.md`. **Audit et liste de fonctionnalités : [`docs/AUDIT-2026-12-17.md`](AUDIT-2026-12-17.md).**

## Le projet en bref

Un gestionnaire de mods Deadlock en Rust + Slint, sans navigateur embarqué, pour remplacer Deadlock Mod Manager (trop gourmand en RAM). Windows + Linux.

- Boutique GameBanana, installation en un clic
- Bibliothèque pour tous les types de mods (skins, audio, UI, QoL, cartes, modèles), recherche, un skin actif par héros, conflits signalés
- Profils : listes de mods activés et ordre, sans dupliquer les fichiers ; sélecteur dans la barre latérale
- Mises à jour : badge selon les fichiers installés, « Tout mettre à jour » en un clic
- Corbeille 7 jours avec « Annuler » et restauration (dans les profils où le mod était actif)
- Partage en deux boutons : envoi d'un `.cursed`, chargement chez un ami vers un nouveau profil
- Cfg d'optimisation FPS (préréglages + lignes perso), configs communautaires
- Reprise automatique des mods déjà installés par DMM
- DA « La planque » : aplats charbon, étiquettes papier, formes inclinées en `Path`, couleurs et pictos par type, barre latérale repliable, fiche de mod, « Quoi de neuf » après mise à jour
- Interface FR + EN, licence MIT, dépôt privé

Documents complets :
- Design initial : [`docs/superpowers/specs/2026-12-08-cursed-apple-mod-design.md`](superpowers/specs/2026-12-08-cursed-apple-mod-design.md)
- Plan initial (17 étapes) : [`docs/superpowers/plans/2026-12-08-cursed-apple-mod-v1.md`](superpowers/plans/2026-12-08-cursed-apple-mod-v1.md)
- Refonte UI/UX : [`docs/superpowers/specs/2026-12-15-ui-ux-revamp-design.md`](superpowers/specs/2026-12-15-ui-ux-revamp-design.md) et [`docs/superpowers/plans/2026-12-15-ui-ux-revamp.md`](superpowers/plans/2026-12-15-ui-ux-revamp.md)

## État réel au 2026-12-21

- **v0.3.5 publiée le 22/12** : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.5 (tag `v0.3.5` sur `868365a`, CI `50932132568` verte ; 4 fichiers + `SHA256SUMS`). Boutique en panneau, mods sensibles voilés, vérification par mod, Accueil par urgence, logo Geist Mono Bold. 302 tests passés, 14 ignorés.
- **v0.3.4 publiée le 21/12** : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.4 (tag `v0.3.4` sur `c1672a1`, CI `50822754561` verte ; 4 fichiers + `SHA256SUMS`). Sur Mes mods, bouton « Vérifier les mises à jour » (`e7f9699`) : relance le contrôle GameBanana des mods installés sans télécharger, ouvre le panneau des mises à jour s'il y en a, sinon indique à jour / vérification partielle / rien à vérifier ; une page illisible garde la mise à jour déjà connue. 294 tests passés, 14 ignorés.
- **v0.3.3 publiée le 21/12** : https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.3.3 (tag `v0.3.3` sur `e313656`, CI `50812261934` verte ; 4 fichiers + `SHA256SUMS`). Branche `feat/mod-updates-and-tilt` fusionnée dans `master` (avance rapide). Les notes françaises incluent les 13 tâches.
- **Plan `2026-12-19-mod-updates-and-tilt.md` : tâches 1 à 13 faites et commitées** sur `feat/mod-updates-and-tilt`. En bref : encart de mise à jour au lancement, boutons et onglets inclinés, avertissement de build Deadlock non testé, titres de page, Accueil vivant, placement des `pakNN` journalisé et réparé (fini les fichiers tronqués ou orphelins après une coupure), mods jamais perdus (corbeille, restauration, `library.json` illisible), import `.cursed` confirmé et borné, design system unique, mise en page adaptée à toutes les tailles, clavier et lecteur d'écran, puis tâche 13 d'hygiène.
- **Tâche 13 (`chore: upkeep after the audit`)** : fenêtre mémorisée (taille logique + position physique dans `settings.json`, `WindowPlace::fit` la remet à l'écran si l'écran a disparu ou rétréci, minimum 860 × 480 ; sous Wayland le compositeur place la fenêtre, `CURSED_SIZE` n'est pas enregistré et a priorité) ; `wire()` de `main.rs` découpé en une fonction par page et par coquille (`wire_home`, `wire_library`, `wire_cfg`, `wire_settings`, `wire_shell`, `wire_share`, `wire_onboarding`), `store.rs` découpé en `store/{page,sheet,downloads}.rs` (code déplacé, tests répartis) ; `SECURITY.md`, `rust-toolchain.toml` (Rust 1.100.1, rustfmt + clippy), job CI `audit` (`cargo audit` avec action épinglée par SHA) ; README, STATUS et handoff à jour ; point 8 de la tâche 6 : les numéros d'emplacement ne montent plus sans fin (compaction quand un réordonnancement dépasse l'ancien maximum ou 99, test `put_first_keeps_slots_compact`), la limite des orphelins antérieurs à `slot_meta` reste telle quelle (un fichier d'un mod disparu n'est pas distinguable d'un fichier étranger : on ne le supprime pas).
- **Vérifications** : `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` propres (292 passés, 14 ignorés) ; `cargo audit` (0.23.0) : aucune vulnérabilité, 8 avertissements « unmaintained/yanked » dans des dépendances transitives. Binaire Linux release : 20,5 Mo. Rien d'essayé sous Windows ni dans le vrai Deadlock depuis la tâche 12 ; la fenêtre mémorisée n'a pas été vue à l'écran (seulement `WindowPlace::fit` testé).

## État réel au 2026-12-16

- **Refonte UI/UX : tâches 1 à 11 faites et commitées**, tout est dans `master` au commit `c0de2af` (dernier commit de code `b834bde`, puis `1347c6e` pour les docs, `c0de2af` pour les ajustements). Ajustements du 2026-12-16 : import automatique des portraits et polices dans `data/assets/`, rails de la Boutique en papier froissé. `cargo test` et `cargo clippy --all-targets` propres.
- **Release v0.2.0 : publiée le 2026-12-16.** Le commit de version `chore: v0.2.0` (`6f644d5`) est dans l'historique ; le tag `v0.2.0` pointe sur `c0de2af`. La CI (run `49693946114`) est verte sur Linux et Windows et la release GitHub est en ligne (https://github.com/melioooooo/cursed-apple-mod/releases/tag/v0.2.0) avec `cursed-apple-mod-linux-x86_64` (18 513 000 octets) et `cursed-apple-mod-windows-x86_64.exe` (14 179 840 octets).
- **v0.2.1 (2026-12-16)** : écarts avec la maquette corrigés, Boutique sans cache disque (pages de 50, miniatures 6 par 6, compteur « affichés / total », « Réessayer »), tenue aux mises à jour du jeu (FPS remis par « Jouer », avertissements `gameinfo-unknown`, `steam-updating`, `quick-exit`, notice de nouveau build), icônes animées. Détails dans le handoff. **Publiée le 2026-12-16** : tag `v0.2.1` sur `0eb4464`, CI `49792963561` verte, assets `cursed-apple-mod-linux-x86_64` (18 673 640 octets) et `cursed-apple-mod-windows-x86_64.exe` (14 313 472 octets), notes de version en français. Binaire Linux publié lancé : Accueil 47,8 Mo, Boutique 48,7 Mo à 20 s.
- **v0.2.2 publiée le 2026-12-16** : tag `v0.2.2` sur `e6e2082`, CI `49803369732` verte, assets Linux (18 704 488 octets) et Windows (14 342 144 octets), notes en français. Fondus d'images, molette fluide, pages en fondu, tuiles en cascade/soulevées, fiche qui monte, tuiles fantômes, Raven retiré, loupe, Ko/Mo, Partage, phrase de conflit. Binaire Linux publié : Accueil 48,0 Mo, Boutique 50,7 Mo à 20 s (limite de la cible).
- **v0.2.3 publiée le 2026-12-16** : tag `v0.2.3` sur `fd978fe`, CI `49854678683` verte, assets Linux (18 738 536 octets) et Windows (14 369 792 octets), notes en français. Colonne des héros et titre FPS plus coupés en haut (régression du défilement fluide), lignes de mods compactes en petite fenêtre, notices d'information qui partent après 6 s, encart « Téléchargements » global et progression sur le bouton de la fiche, recherche de la Boutique limitée à la catégorie/au héros (`Generic_Name=contains,…`). RAM non remesurée.
- **v0.3.0 publiée le 2026-12-17** : tag `v0.3.0` sur `e0db790` (commit `chore: v0.3.0 …`), CI `50081618777` verte (Linux et Windows, y compris le test d'icône de l'exe Windows et les deux tests d'installeur). 5 assets : `cursed-apple-mod-linux-x86_64` (18 773 224 o, sha256 `6546d6db…5af7e5`), `cursed-apple-mod-windows-x86_64.exe` (14 428 160 o, `7322975c…729f308`), `cursed-apple-mod-installer-linux-x86_64.run` (8 913 102 o, `7f8afb49…7fc4c`), `cursed-apple-mod-setup-windows-x86_64.exe` (7 578 329 o, `3f95013b…adc2f3`), `SHA256SUMS` (416 o). Notes de version en français sur la release. Vérifié depuis la release : `sha256sum -c` OK sur les 4 fichiers, `.run` téléchargé installé dans un `HOME` temporaire (`--version` → `cursed-apple-mod 0.3.0`, icône présente, désinstallation OK). RAM non remesurée.
- Deadlock est installé sur la machine de dev : les portraits et polices réels sont importés et vérifiés ; les vérifications restantes dans le vrai jeu sont listées plus bas.

### Installeurs et mise à jour intégrée (2026-12-17)

Spec : `docs/superpowers/specs/2026-12-17-installer-and-update-design.md` ; plan : `docs/superpowers/plans/2026-12-17-installer-and-update.md` (tâches 1 à 7 faites ; **v0.3.0 publiée le 2026-12-17**).

- **`--version` / `--help`** (`src/main.rs`, `cli_text`) : réponse sur la sortie standard avant Slint et l'instance unique.
- **`src/update.rs`** : SHA-256 pur (FIPS 180-4, vecteurs NIST, aucun crate ajouté), `Offer`/`parse_release` (asset brut de la plateforme + `SHA256SUMS`, version à trois nombres strictement plus récente), `parse_sums`, `download` en flux (64 Ko) vers `<exe>.new.part` en hachant au passage, vérification de l'empreinte, renommage en `<exe>.new`, suppression du partiel sur erreur ; `install` : Linux `chmod 755` + `rename` atomique par-dessus l'exécutable + `sh` détaché qui attend la fin du PID courant puis `exec` le nouveau binaire ; Windows script `.ps1` caché (PowerShell, `CREATE_NO_WINDOW`) qui attend le PID, `Move-Item -Force`, `Start-Process`. `latest()` lit `/releases/latest` ; `CURSED_UPDATE_API` surcharge la base pour les essais locaux.
- **Barre latérale** : encart cliquable « Passer à la version X » (`update-state` 0 proposé / 1 téléchargement / 2 redémarrage, `update-progress` 0–100, barre de 4 px animée en largeur 200 ms linéaire) ; échec → état 0, notice codée `update-failed` avec action « Ouvrir la page » (`notice-action` entier : 0 rien, 1 Annuler, 2 Ouvrir la page). Traductions FR dans le `.po`.
- **Installeur Linux** (`packaging/installer-linux.sh`, `make-linux-installer.sh`, `cursed-apple-mod-uninstall.sh`) : `.run` auto-extractible (en-tête `sh` avec `@VERSION@` + ligne `__CURSED_PAYLOAD__` + `tar.gz`), installation par utilisateur dans `${CURSED_BIN_DIR:-$HOME/.local/bin}` et `${XDG_DATA_HOME:-$HOME/.local/share}` (appli, `.desktop` avec `Exec` échappé selon la spec Desktop Entry, icône SVG, désinstalleur), `xdg-mime default` / `update-desktop-database` s'ils existent, options `--no-launch`/`--launch`/`--help`, messages EN/FR ; désinstalleur `--purge` optionnel (données + cache), les mods Deadlock restent.
- **Installeur Windows** (`packaging/cursed-apple-mod.iss`, `packaging/cursed-apple-mod.ico` 16–256 px) : Inno Setup 6, `PrivilegesRequired=lowest`, `DefaultDirName={autopf}\Cursed Apple's Mods`, langues EN/FR, raccourci menu Démarrer + bureau optionnel, lien `cursed-apple-mod:` sous HKCU, désinstalleur dans Paramètres → Applications, données du joueur conservées.
- **Icône partout la même** : `ui/brand/icon.png` (icône de la fenêtre), `packaging/cursed-apple-mod.svg` (icône du menu Linux, rendu identique à `icon.png` en 256 px) et `packaging/cursed-apple-mod.ico` (16–256 px, générée depuis ce SVG ; icône de l'installeur Inno Setup). L'exécutable Windows brut porte aussi l'icône dans ses ressources : `build.rs` lie `packaging/cursed-apple-mod-icon.obj` (COFF généré par `packaging/make-windows-icon.sh` avec `llvm-rc` + `llvm-cvtres`) pour Windows ; la CI vérifie l'icône extraite de l'exe installé.
- **CI** (`.github/workflows/ci.yml`) : chaque job construit binaire + installeur, teste l'installation silencieuse (Linux : `--no-launch`, `--version`, `.desktop`, désinstallation ; Windows : Inno Setup 6.7.1 préinstallé sur `windows-latest`, `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=...`, `--version`, clé HKCU, désinstallation silencieuse), puis envoie deux artefacts ; job `release` séparé sur tag `v*` qui télécharge les 4 fichiers, écrit `SHA256SUMS` (`sha256sum`) et publie `dist/*` avec `softprops/action-gh-release@v2`.

Vérifié localement le 2026-12-17 : `cargo test --locked` (153 passés, 14 ignorés), `cargo clippy --all-targets --locked` propre ; installeur Linux dans un `HOME` temporaire (chemin avec espace, guillemets, `$` et `%`) : installation, `Exec` correct, `--version`, réinstallation, désinstallation sans perte des données, `--purge` ; flux de mise à jour complet sur une copie du binaire debug dans `/tmp` avec un faux serveur local : clic sur l'encart → téléchargement → vérification SHA-256 → remplacement → relance du nouveau fichier ; échec (mauvaise empreinte) : binaire inchangé, encart revenu à 0, notice « Échec de la mise à jour : … » et action « Ouvrir la page » (URL de la release transmise à `xdg-open`) ; captures FR de l'encart proposé, du téléchargement à 42 % et de l'échec.

Correction post-v0.3.0 : le SVG de l'icône (`packaging/cursed-apple-mod.svg`) contenait un `<svg>` imbriqué que le moteur SVG de Qt/KDE ignore, d'où une icône réduite au carré sombre dans le menu et la barre des tâches sous Plasma. Le SVG est maintenant plat (même rendu qu'avant avec rsvg, vérifié avec Qt6Svg) ; la CI vérifie qu'il n'a qu'un seul `<svg>`. À publier dans une v0.3.1.

Reste à faire pour cette étape : essai de l'installeur Windows sur une vraie machine ; vérification d'une mise à jour réelle depuis la fenêtre lors d'une release ultérieure ; RAM non remesurée après l'ajout de l'encart.

### Ce que la refonte a livré (plan `2026-12-15-ui-ux-revamp.md`)

| # | Tâche | Commit |
|---|---|---|
| 1 | Règle de mise à jour par ids de fichiers + badge « Choisir » | `079767a` |
| 2 | Profils dans `Library` | `98fb4e2` |
| 3 | Corbeille 7 jours | `9d3c933` |
| 4 | Mise à jour en un clic + « Tout mettre à jour » | `cffa087` |
| 5 | Barre latérale (Jouer, sans mods, profils) et accueil allégé | `43278c2` |
| 6 | Mes mods : recherche, ajouter depuis le PC, corbeille, Annuler, messages traduits | `b1d269f` |
| 7 | Partage en deux boutons, import vers un nouveau profil | `0236083` |
| 8 | Textes sans jargon (Boutique, FPS, Réglages) | `bc4fc45` |
| 9 | Raccourcis clavier | `ae9fb91` |
| 10 | « Quoi de neuf » après une mise à jour | `b834bde` |
| 11 | Animations, mesure RAM, README, STATUS, handoff | commit de docs de cette tâche |

## Mesures RAM

**21/12/2026 — build release local, 1200×800, rendu logiciel, X11 (`env -u WAYLAND_DISPLAY`), `smaps_rollup`, 3 lancements, faux jeu + profil à 3 mods, mêmes fixtures pour les deux builds.** Accueil et Mes mods lus à 6 s, Boutique à 10 s (chargement réseau des miniatures).

| Page | v0.3.2 (e850f41) | `feat/mod-updates-and-tilt` du 21/12 (tâche 13 incluse) | Écart |
|---|---|---|---|
| Accueil | 35,8–36,0 Mo RSS (35840–36040 kB ; ~30,0 Mo PSS) | **35,3–35,7 Mo RSS** (35296–35736 kB ; ~30,0 Mo PSS) | −0,2 Mo |
| Mes mods | 37,6–37,7 Mo RSS (37656–37700 kB ; ~32,3 Mo PSS) | **33,9–34,2 Mo RSS** (33908–34220 kB ; ~28,8 Mo PSS) | −3,6 Mo |
| Boutique | 42,2–42,4 Mo RSS (42284–42436 kB ; ~37,0 Mo PSS) | **39,5–39,7 Mo RSS** (39500–39716 kB ; ~34,4 Mo PSS) | −2,7 Mo |

La cible ≤ ~50 Mo est tenue partout, avec plus de 10 Mo de marge au pire (Boutique).

Mesures antérieures (contexte) : binaire release, Fedora X11, rendu logiciel, fenêtre **1200×800**, `smaps_rollup` (kB Linux ; Mo = /1024).

| Moment | Avant refonte (STATUS 2026-12-10) | Après refonte (2026-12-16) |
|---|---|---|
| Accueil, à 5 s | ~41–43 Mo RSS en fenêtre | **38,3–38,7 Mo RSS** (39212–39596 kB ; 30,0–30,3 Mo PSS), 3 lancements |
| Boutique, à 5 s | ~41–43 Mo RSS en fenêtre | **39,0 Mo RSS** (39952 kB ; 30,6 Mo PSS) |
| Boutique, à 5 min | ~41–43 Mo RSS en fenêtre | **39,0 Mo RSS** (39980 kB ; 30,7 Mo PSS) |
| Profil changé (Mes mods) | non mesuré | **37,8 → 38,0 Mo RSS** (38732 → 38864 kB ; 30,8 → 30,9 Mo PSS), « Principal » → « Fun », paks resynchronisés |
| Plein écran 1080p | ~56–61 Mo RSS (ancienne interface) | non remesuré après la refonte |

v0.2.1, build release local, fenêtre 1280×800, à 20 s : **Accueil 47,6–48,0 Mo RSS, Boutique 49,1 Mo**. Le même protocole donne 43–45 Mo pour `feacf9c` (avant la Boutique rapide) ; l'écart vient surtout des 6 fils de miniatures (réserves malloc par fil). Un build local mesure ~4 Mo de plus que le binaire de la CI (v0.2.0 : 38,8 Mo en CI, ~43 Mo en local).

La cible **≤ ~50 Mo RSS** est tenue en fenêtre, avec ~11 Mo de marge. Le rendu GPU (`SLINT_BACKEND=winit-femtovg`, ~109 Mo en 2026-12-09) reste hors cible et hors défaut. Les pics pendant les animations n'ont pas été mesurés séparément (seules les positions au repos le sont) ; les animations ajoutées ne créent pas de nouvelle allocation d'image.

## Décisions de la refonte (2026-12-15/16)

- **Mise à jour** : un mod est signalé seulement si un fichier installé (par id GameBanana) a quitté la page. Tous les ids installés encore présents → rien ; un id disparu et un seul fichier sur la page → `Auto` (mis à jour par « Tout mettre à jour ») ; un id disparu et plusieurs fichiers → `Choose` (ouvre la fiche, sauté par « Tout mettre à jour ») ; mods sans ids connus (repris de DMM) jamais signalés. Plus de comparaison par date ou par nom.
- **Profils** : `Profile { name, enabled: Vec<String> }` dans `library.json` ; un profil retient les ids activés dans l'ordre de chargement, pas de copie des VPK. `save()` réécrit le profil actif depuis l'état des mods. Changer de profil refuse pendant que Deadlock tourne (`ensure_closed`), applique états + ordre, garde un skin actif par héros (le premier du profil gagne), resynchronise `addons`. Un `library.json` sans profils reçoit « Principal ». Un mod ajouté est éteint dans les autres profils ; un mod supprimé disparaît de tous. Impossible de supprimer le dernier ; supprimer l'actif bascule sur le premier restant.
- **Corbeille** : `data/trash/<id>/` contient le dossier du mod et `entry.json` (`mod`, noms des profils où il était actif, `removed_at`). `remove` y déplace le mod ; « Annuler » ou « Restaurer » le remet avec son état et son ordre dans chaque profil où il était ; restaurer refuse si le même id est réinstallé (entrée gardée). Purge au lancement après 7 jours (`TRASH_DAYS = 7`).
- **Mise à jour en un clic** : file `VecDeque` dans `StoreState` ; à la fin de chaque téléchargement (succès, échec, annulation) le suivant démarre ; les lignes de téléchargement de la boutique montrent chaque mod. « Tout mettre à jour » ne prend que les `Auto`.
- **Partage** : `local::save_file` (dialogue « Enregistrer sous » système : kdialog, zenity, PowerShell) et `pick_file_with` ; plus de champ de chemin ni de « plain JSON » dans l'écran. L'import crée un profil `unique_name("Config de <stem>")` via `create_profile_with`, y applique l'import et bascule dessus ; les profils existants restent intacts. Barre « mod i sur n » + annulation entre deux mods ; les mods déjà téléchargés sont gardés. Les mods locaux ne sont jamais dans le `.cursed`, seulement comptés et signalés.
- **Recherche Mes mods** : `matches` sur nom, héros et type, insensible à la casse et aux accents simples ; champ de recherche en direct et bouton « Ajouter depuis mon PC » à la place du champ de chemin.
- **Textes** : plus de nom de fichier du jeu, de chemin à taper ni de jargon hors du bloc « Avancé » replié des Réglages. Noms de fichiers de la fiche boutique nettoyés (`readable_name` : extension, suffixe hexadécimal de 5–8 caractères, `_`/`-` en espaces). FPS inchangé dans le fond, bouton « Appliquer » toujours visible. Messages de la barre de message touchés par la refonte : Rust envoie un code + valeur, Slint choisit la phrase `@tr` ; les autres messages Rust restent en anglais.
- **Raccourcis** : `FocusScope` racine ; `Ctrl+1…6` → pages 0…5 (Accueil, Mes mods, Boutique, FPS, Partage, Réglages) ; `Ctrl+F` → focus de la recherche de la Boutique ou de Mes mods (via `TextField.focus-token`) ; `Échap` ferme dans l'ordre « Quoi de neuf », menu des profils / confirmation, panneau corbeille, fiche de mod (la fiche remet d'abord à zéro une confirmation de suppression) ; aucun raccourci pour Jouer.
- **Quoi de neuf** : `Settings.last_seen: Option<String>` est toujours enregistré au lancement avec la version courante ; `should_show` n'affiche que si une version plus récente a été vue et que ce n'est pas un premier lancement ; `notes` lit le corps de la release GitHub `v{version}` et `plain_notes` simplifie le Markdown (titres sans `#`, listes en `•`) ; hors ligne, rien. Les notes ne s'affichent pas pour une mise à jour depuis une version qui ne retenait pas `last_seen`.
- **DA « La planque »** (plan `2026-12-15-da-planque.md`, commits D1–D6) : jetons charbon/crème/bleu/jaune/braise/cyan, formes inclinées en `Path` (le texte reste droit), titres sur étiquette papier déchirée, couleurs et pictos par type de mod (nouveau type « Modèles »), barre latérale 236 ↔ 84 px, Accueil avec loadout en captures, Mes mods en choix du héros, Boutique « Le comptoir » avec rails de type, fiche de mod par-dessus la fenêtre floutée, polices du jeu lues dans l'installation.
- **Animations** : `Reveal` 300 ms `ease-out` sur chaque changement de page (Accueil inclus) ; survol des cartes : bord animé 140 ms et soulèvement de 3 px 160 ms (Accueil et Boutique) ; interrupteurs : position/peinture/fond animés ; barres de progression : largeur animée 200–220 ms `ease-out` ; `NoticeBar` : hauteur animée 200 ms. Toutes dans 120–360 ms, aucune boucle au repos.
- **Rails de la Boutique** : onglets inclinés comme ceux de la barre latérale (`Tilt`, une pose par onglet), `ash` au repos avec l'icône à la couleur du type, `smoke-lit` et à plat au survol, couleur du type et icône noire quand il est ouvert (plus haut) ; appui 1 px plus bas, rien d'autre ne bouge. Les tuiles s'éclaircissent et se bordent de noir au survol, sans ombre ni soulèvement. (`CrumpledPaper` et ses couleurs `paper-shadow/light/fold` sont supprimés.)
- **Mods sensibles** : `_sInitialVisibility` de GameBanana (« show », « warn », « hide », présent dans les listes, la recherche et la fiche) ; « warn » et « hide » voilent les images (`images::veil` : réduite à 6 px de large puis agrandie et assombrie, les vrais pixels ne s'affichent jamais) dans la grille, la fiche et « Tout juste sortis » de l'Accueil. Sur la fiche, « Afficher quand même » lève le voile pour ce mod jusqu'à la fermeture de l'appli. Réglages, « Flouter les mods sensibles » (`show_sensitive`, faux par défaut).
- **Images et polices** : au démarrage (ou dès qu'un dossier de jeu est choisi), les 4 fichiers de police utiles (Reaver regular/semibold/bold, VALVE Pulp bold) et les cartes de héros (`_card_psd.vtex_c` → PNG) sont copiés dans `data/assets/fonts/` et `data/assets/heroes/` ; les lancements suivants lisent ces copies, même sans dossier de jeu résolu. Un tampon `.source` invalide le cache quand le `pak01_dir.vpk` change. Aucun fichier Valve n'est versionné ni livré.
- **Réglages** : chemins de données et de cache rangés dans un bloc « Avancé » replié ; dossier du jeu, langue, version, journal restent visibles.

## Vérifications restantes — checklist de l'utilisateur (vrai Windows, vrai jeu)

Rien de ce qui suit n'a été vu par une personne sur une vraie machine Windows ni dans le vrai Deadlock depuis les tâches 6 à 13 ; la CI ne compile et n'installe que sous Windows (installation silencieuse, `--version`, registre, icône, désinstallation). À cocher au fur et à mesure :

**Vrai Windows (machine ou VM avec Deadlock installé)**
- [ ] Lancer `cursed-apple-mod-setup-windows-x86_64.exe` : SmartScreen, installation par utilisateur (pas d'admin), raccourci menu Démarrer, raccourci bureau optionnel, icône dans le menu, le bureau et la barre des tâches, entrée dans *Paramètres → Applications*.
- [ ] Premier lancement : détection Steam/Deadlock (chemins avec espaces), import des portraits et polices dans `%LOCALAPPDATA%\cursed-apple-mod\`, onboarding, bascule FR/EN, dossier du jeu choisi à la main via le sélecteur PowerShell.
- [ ] Ajouter un `.vpk` et une archive depuis le PC (sélecteur PowerShell lisible, pas caché derrière la fenêtre) ; enregistrer un `.cursed` (*Enregistrer sous*) et en charger un ; manette/lecteur d'écran Windows (Narrateur) au clavier.
- [ ] Lecture d'un aperçu sonore (MediaPlayer Windows) ; ouvrir le journal et un lien externe depuis Réglages (`rundll32`/`explorer`, chemins et URL avec `&` ou espaces).
- [ ] Lien `cursed-apple-mod:` depuis un navigateur : première confirmation, mod ouvert dans la fenêtre déjà ouverte, rien d'installé sans accord ; protocole enregistré et retiré proprement à la désinstallation.
- [ ] Installer, activer, réordonner (« Passer devant »), changer de profil, mettre à jour, supprimer puis restaurer depuis la corbeille (noms de fichiers avec espaces/accents) ; vérifier `game/citadel/addons/` et `gameinfo.gi` (copie `.cursed-backup`).
- [ ] Taille et position de la fenêtre mémorisées après fermeture/réouverture ; écran débranché ou résolution changée → fenêtre ramenée dedans ; échelle Windows 125 %, 150 %, 200 % ; multi-écrans et coordonnées négatives ; plein écran 1920 × 1080 (RAM à revérifier).
- [ ] Désinstaller : données et mods conservés ; réinstaller et retrouver ses mods.
- [ ] Mise à jour réelle depuis la fenêtre (nécessite une release plus récente que la version installée) : téléchargement, SHA-256, remplacement, relance, « Quoi de neuf ».
- [ ] Faire un essai avec Deadlock lancé : toute action sur les mods est refusée pendant que le jeu tourne (`tasklist`), reprise à la fermeture.

**Vrai Deadlock (Linux et Windows)**
- [ ] Lancer le jeu par **Jouer** avec des mods (skin, audio, interface, modèle, plusieurs fichiers) : les mods sont visibles en partie, le loadout/les sons/le HUD correspondent.
- [ ] « Sans mods » : le jeu démarre sans mods, puis les mods sont remis au retour (vérifier `addons/` et le relancement Steam).
- [ ] Crans et configs FPS : appliquer chaque niveau et une config communautaire, vérifier `gameinfo.gi` (bloc `ConVars`, commentaires d'origine restaurés) et l'effet en jeu ; « Réparer » et « Jouer » remettent les réglages.
- [ ] Mise à jour du jeu par Steam : avertissement de nouveau build (non testé), `gameinfo.gi` réappliqué, mods toujours chargés ; vérifier la notice `Steam met à jour` et la restauration après mise à jour.
- [ ] Deux mods qui partagent des fichiers : l'avertissement de conflit s'affiche, « Passer devant » change bien le gagnant.
- [ ] Disque plein ou coupure pendant une copie (deux disques si possible) : pas de `pakNN` tronqué dans `addons/`, reprise au lancement suivant.
- [ ] Compte rendu : noter la version testée, Windows/SteamOS, X11/Wayland, et joindre `cursed-apple-mod.log` en cas de souci.

**Autres points connus**
- v0.2.3 et avant ne savent pas se mettre à jour seules : la v0.3.0 s'installe une fois avec l'installeur.
- Deadlock est installé sur la machine de dev : les 44 portraits de héros et les 4 polices du jeu ont été importés et vérifiés (`assets::tests::real`, captures Mes mods / Boutique avec les vrais visuels). Restent à confirmer sur une machine de test : le flou derrière la fiche, les crans et configs FPS en jeu, la comparaison du `gameinfo.gi` réel, la bascule FR sur session déverrouillée.
- Windows n'a jamais été essayé par une personne (dialogue de fichier, lecture audio, chemins) ; seuls les tests unitaires et la CI tournent.
- RAM plein écran 1080p non remesurée après la refonte ; pics d'animation non mesurés.
- Limite connue laissée telle quelle (tâche 6 point 8) : un `pakNN` placé par une version antérieure à `slot_meta` dont le mod n'existe plus dans `store/` ne peut pas être distingué d'un fichier étranger ; il reste dans `addons/` (seuls les orphelins dont le contenu correspond encore à un fichier de `store/` sont retirés quand `library.json` est illisible).

## Historique utile (2026-12-08 → 2026-12-14)

- **Rendu logiciel par défaut** : tient la cible de RAM ; le GPU reste dispo via `SLINT_BACKEND=winit-femtovg`. `mallopt` (`M_ARENA_MAX=2`, `M_MMAP_THRESHOLD=128 Ko`) rend la mémoire libérée à l'OS.
- **Game detection** : `steam_roots()` + `validate()` acceptent `Deadlock/`, `Deadlock/game/` ou `game/citadel/`, Steam natif/Flatpak/Snap et `libraryfolders.vdf`.
- **`gameinfo.gi`** : montage `Game citadel/addons` en première entrée de `SearchPaths`, sauvegarde `.cursed-backup` ; convars FPS dans un bloc `ConVars` entre marqueurs, lignes écrasées sauvegardées `// cursed-apple-mod-orig:` et restaurées à la désactivation ; réécrit à chaque lancement pour survivre aux mises à jour ; ancien bloc `autoexec.cfg` retiré.
- **VPK** : lecteur v1/v2 avec précharges et archives externes `pak01_NNN.vpk` ; garde-fous taille/arbre ; tests réels `#[ignore]` sur le vrai `pak01_dir.vpk` (158 721 fichiers).
- **DMM** : reprise de son manifeste, fichiers déplacés dans notre store, `.dmm.json` renommé `.dmm.json.cursed-adopted` (jamais supprimé) ; ligne de compatibilité `citadel/dmm_localization_default` commentée après reprise car elle masquait les nouveaux skins. Reste à voir : les mods qui avaient besoin de sa réparation de sons (Rem, Mina).
- **Polices et portraits** : lus dans `game/citadel/panorama/fonts/` et `pak01_dir.vpk` (Reaver + VALVE Pulp ; portraits `_card_psd.vtex_c` BGRA, table des noms de code dans `src/assets.rs`), puis copiés dans `data/assets/` pour les lancements suivants ; jamais versionnés. Retail Demo écartée (glyphes manquants).
- **FPS** : 6 crans cumulatifs (Off, Pretty, Balanced, Lean, Sweaty, Potato) définis dans `src/cfg.rs`, convars vérifiées sur le dump Valve (pas `gameinfo_cannot_override`, pas `cheat`), configs communautaires OptimizationLock / GameBanana 656341 (GPL-3.0, seules les convars qui diffèrent du jeu, jamais `sv_cheats`). Pas encore confirmé en jeu que les crans changent les FPS.
- **Boutique** : l'API de liste ne donne pas les téléchargements → cartes avec likes, fiche avec téléchargements ; filtre héros = sous-catégories Skins ; onglet Audio sur la rubrique « Sounds » (ids décalés `SOUND_BASE`) ; écoute via `ffplay`/`mpv`/`pw-play` ; miniatures gardées autour de l'écran seulement.
- **Mods locaux** : « Ajouter depuis mon PC » (`local.rs`) via sélecteur système ; pas de glisser-déposer (winit ne le fait pas sous Wayland).
- **Corbeille / undo** : un mod local part aussi à la corbeille et peut être restauré.
- **v0.1.1** : corrige un plantage sur un `gameinfo.gi` d'origine (bloc `SearchPaths` sans `Mod`/`Write`).
- **v0.1.2** : « Jouer sans mods » retire nos `pakNN` d'`addons` puis lance le jeu ; l'ouverture de l'appli ou « Jouer avec mes mods » les remet.
- **Marque** : fond ville (`ui/brand/city.jpg`), symbole + wordmark dans la barre et au premier lancement, icône de fenêtre, `packaging/` (`.desktop` + SVG). Icône `.ico` Windows à faire.
- **Bugs ouverts** : « Minecraft Skeleton Talon » repris de DMM n'a pas de héros (majorité de particules) ; fenêtre blanche vue une fois le 2026-12-09 sur le PC de travail, jamais reproduite depuis (cause inconnue) ; comparaison avec DMM non faite (DMM pas installé).
- **Onboarding** au premier lancement : détection Steam, dossier du jeu, montage `gameinfo.gi`, reprise DMM proposée avec rappel de quitter DMM. Aides de capture debug (`#[cfg(debug_assertions)]`) : `CURSED_PAGE`, `CURSED_SIZE`, `CURSED_SNAPSHOT`, `CURSED_WAIT`, `CURSED_INPUT`, `CURSED_EXPORT`, `CURSED_IMPORT`, `CURSED_TAKEOVER`.

## Compiler

```
git clone https://github.com/melioooooo/cursed-apple-mod && cd cursed-apple-mod
cargo run --release
```

Prérequis Linux : Rust + fontconfig et xkbcommon en paquet dev (`sudo dnf install fontconfig-devel libxkbcommon-devel` sur Fedora, `fontconfig libxkbcommon` sur CachyOS/Arch). Si `pkg-config` vient de Homebrew, `.cargo/config.toml` ajoute déjà les chemins système de Fedora.
