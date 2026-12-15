# Refonte UI/UX — plan de mise en œuvre

> **Pour les agents :** sous-skill requis : superpowers:subagent-driven-development ou superpowers:executing-plans, tâche par tâche. Cases `- [ ]` pour le suivi.

**But :** rendre l'appli claire pour un joueur non technique (Jouer toujours visible, zéro jargon, partage en deux gestes) et ajouter profils, tout mettre à jour, corbeille, recherche, raccourcis, « quoi de neuf », en corrigeant le badge « update ».

**Architecture :** la logique (règle de mise à jour, profils, corbeille, nom lisible, « quoi de neuf ») vit dans des fonctions pures ou dans `Library`, testées en premier. Rust pousse l'état dans des propriétés Slint ; Slint garde l'affichage, les textes `@tr` et les animations.

**Stack :** Rust 2024, Slint 1.19 (rendu logiciel), serde_json, ureq ; fenêtres de fichier via programmes système (`local.rs`).

**Spec :** `docs/superpowers/specs/2026-12-15-ui-ux-revamp-design.md` (à lire avec ce plan).

## Contraintes globales

- RAM au repos ≤ ~50 Mo RSS (Linux, rendu logiciel, binaire release) ; une animation ne fait pas de pic > ~10 Mo ; aucune animation en boucle au repos ; durées 120–360 ms.
- Aucun nom de fichier du jeu, chemin à taper ou terme technique dans l'interface hors du bloc « Avancé » des Réglages. Les crans FPS ne changent pas (seulement leurs textes et le bouton « Appliquer » visible).
- Tout ce qui écrit dans le jeu passe par les fonctions déjà gardées par `game::ensure_closed()` ; un skin actif par héros ; slots étrangers jamais touchés.
- Chaque texte visible ajouté a sa traduction dans `i18n/fr/LC_MESSAGES/cursed-apple-mod.po` (termes de jeu en anglais).
- Pas de nouvelle dépendance. `cargo test` et `cargo clippy --all-targets` propres à chaque commit.
- Un `library.json` / `settings.json` existant se charge sans perte.

## Points de vigilance (à tester dans la tâche indiquée)

1. Ancien `library.json` sans profils → un profil « Principal » égal à l'état actuel, rien de perdu (Tâche 2).
2. Changer de profil pendant que Deadlock tourne → refusé, profil actif inchangé, message clair (Tâche 2).
3. Restaurer depuis la corbeille un mod réinstallé entre-temps → erreur claire, l'entrée reste dans la corbeille (Tâche 3).
4. Supprimer le dernier profil → refusé ; supprimer le profil actif → bascule sur le premier restant (Tâche 2).
5. Fenêtre « Enregistrer sous » / « Ouvrir » annulée → rien n'est écrit, aucun message d'erreur (Tâche 7).

---

### Tâche 1 : règle de mise à jour (bug 9) et badge « Choisir »

**Fichiers :** modifier `src/store.rs`, `src/main.rs` (`refresh_library`, `mod_row`), `ui/library.slint`, `ui/cards.slint` si le badge y vit.

**Interfaces :**
- Produit : `pub enum UpdateNeed { Auto(GbFile), Choose }` et `pub fn update_need(installed: &[u64], page: &[GbFile]) -> Option<UpdateNeed>` dans `store.rs` ; `StoreState.updates: HashMap<u64, (ModProfile, UpdateNeed)>` (clé = mod id GameBanana) à la place du `HashSet<u64>`.

- [ ] **Test `update_need_rules`** :
  - `update_need(&[], page)` → `None` (mods repris de DMM sans ids) ;
  - tous les ids installés présents dans `page` (même avec d'autres fichiers plus récents) → `None` ;
  - un id installé absent et `page.len() == 1` → `Some(Auto(page[0]))` ;
  - un id installé absent et `page.len() >= 2` → `Some(Choose)` ;
  - `page` vide → `None`.
- [ ] Vérifier qu'il échoue (`cargo test update_need`), écrire `update_need`, vérifier qu'il passe.
- [ ] `check_updates` : prendre tous les mods GameBanana (plus de filtre `version > 0`), appeler `gamebanana::profile`, garder `(profile, need)` quand `update_need` renvoie `Some`. Tous les usages de `updates.contains(&id)` deviennent `updates.contains_key(&id)`.
- [ ] Ligne de bibliothèque : badge « Mettre à jour » pour `Auto`, « Choisir la nouvelle version » pour `Choose` (nouveau champ `choose: bool` à côté du champ « updatable » existant). Clic : `Choose` → fiche du mod (`store::open`, comme aujourd'hui) ; `Auto` → Tâche 4 (`update_one`), en attendant la fiche.
- [ ] Vérifier sur le jeu factice (`/tmp/.../oneclick`, Yamato rouge installé) avec une capture `CURSED_PAGE=1` : plus de badge.
- [ ] Commit `fix: only flag an update when an installed file left the mod page`.

### Tâche 2 : profils dans `Library`

**Fichiers :** modifier `src/library.rs` (tests dans son module).

**Interfaces :**
- Produit : `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] pub struct Profile { pub name: String, pub enabled: Vec<String> }` (ids activés, dans l'ordre de chargement) ; dans `Index` : `#[serde(default)] profiles: Vec<Profile>`, `#[serde(default)] active: usize`.
- Méthodes : `profiles(&self) -> &[Profile]`, `active(&self) -> usize`, `create_profile(&mut self, name: &str) -> io::Result<usize>` (copie l'état courant, nom unique via `unique_name`), `create_profile_with(&mut self, name: &str, enabled: Vec<String>) -> io::Result<usize>` (pour l'import, Tâche 7), `rename_profile(&mut self, index: usize, name: &str) -> io::Result<()>`, `delete_profile(&mut self, index: usize, game: &GamePaths) -> io::Result<()>`, `switch_profile(&mut self, index: usize, game: &GamePaths) -> io::Result<()>`, `fn unique_name(&self, base: &str) -> String` (« X », « X (2) », « X (3) »…).
- Règle de synchro : `save()` réécrit d'abord `profiles[active].enabled` depuis l'état des mods (activés, triés par `order`). Ainsi toute action existante (activer, ordre, ajout désactivé) met à jour le profil actif sans code en plus.

- [ ] **Tests** :
  - `old_library_gets_a_main_profile` : un `library.json` sans `profiles` → un profil « Principal » contenant les ids activés dans l'ordre ;
  - `switch_applies_enabled_and_order` : deux profils aux états différents, `switch_profile` → `enabled`/`order` des mods identiques au profil, paks resynchronisés (vérifier `addons`) ;
  - `switch_refuses_while_game_runs` : couvert par `ensure_closed` (désactivé sous `cfg(test)`) → vérifier seulement que `switch_profile` commence par `crate::game::ensure_closed()?` (relecture) ;
  - `new_mod_is_off_in_other_profiles` ; `removed_mod_leaves_every_profile` ;
  - `cannot_delete_last_profile` (erreur) ; `deleting_active_switches_to_first` ;
  - `unique_names` : « Fun », « Fun (2) », « Fun (3) ».
- [ ] Les faire échouer, implémenter, les faire passer.
- [ ] `switch_profile` : `ensure_closed`, applique `enabled` (ids absents ignorés), met `order` = position dans le profil puis les autres à la suite dans leur ordre actuel, garde la règle un skin par héros (le premier du profil gagne), `sync`.
- [ ] Commit `feat: mod profiles in the library`.

### Tâche 3 : corbeille

**Fichiers :** modifier `src/library.rs`.

**Interfaces :**
- Produit : `pub struct TrashItem { pub id: String, pub name: String, pub removed_at: u64 }` ; `Library::remove` met désormais le mod à la corbeille ; `trash(&self) -> Vec<TrashItem>` (plus récent d'abord), `restore(&mut self, id: &str, game: &GamePaths) -> io::Result<()>`, `purge_trash(&self, now: u64)` ; `const TRASH_DAYS: u64 = 7`.
- Format : `data/trash/<id>/` = le dossier du store du mod + `entry.json` `{ mod: InstalledMod, profiles: Vec<String> /* noms des profils où il était activé */, removed_at: u64 }`. Les chemins `stored` des VPK sont réécrits au retour.

- [ ] **Tests** : `remove_moves_to_trash` (dossier store vide, entrée dans `trash()`) ; `restore_brings_back_state_in_each_profile` (activé dans « A » et « B », désactivé dans « C » → pareil après restauration, paks replacés) ; `restore_refuses_when_reinstalled` (même id présent → erreur `AlreadyExists`, entrée gardée) ; `purge_drops_old_entries` (`removed_at` vieux de 8 jours supprimé, 6 jours gardé).
- [ ] Échec → implémentation → succès. `remove` garde `ensure_closed` en tête.
- [ ] `main.rs` : `purge_trash(now)` au lancement, après le chargement de la bibliothèque.
- [ ] Commit `feat: removed mods go to a 7-day trash`.

### Tâche 4 : mise à jour en un clic et « Tout mettre à jour »

**Fichiers :** modifier `src/store.rs`, `src/main.rs`, `ui/home.slint`, `ui/library.slint`, `ui/app.slint`.

**Interfaces :**
- Consomme : `StoreState.updates` (Tâche 1).
- Produit : `fn start_download(ui: &AppWindow, app: &mut App, profile: ModProfile, files: Vec<GbFile>)` (le corps actuel de `install` après les vérifications ; `install` l'appelle) ; `pub fn update_one(ui, app, mod_id: u64)` ; `pub fn update_all(ui, app)` ; `StoreState.queue: VecDeque<(ModProfile, Vec<GbFile>)>` : à la fin d'un téléchargement (succès, échec ou annulation), le suivant de la file démarre. Propriétés Slint `updates-auto: int`, `updates-choose: int` ; callback `update-all()`.

- [ ] `update_all` : met en file tous les `Auto`, démarre le premier ; les `Choose` ne sont pas pris. Pendant ce temps, les lignes de téléchargement de la boutique montrent chaque mod (mêmes × d'annulation).
- [ ] Accueil et Mes mods : ligne « {n} mod(s) ont une mise à jour · Tout mettre à jour » si `updates-auto > 0` ; « {n} mod(s) demandent de choisir une nouvelle version » si `updates-choose > 0`.
- [ ] Vérifier avec le test réseau existant `store::tests::installs_a_real_mod` + essai réel : faux `library.json` dont `file_ids` contient un id disparu d'un mod à un seul fichier → « Tout mettre à jour » le remplace (journal : `notice: Updated …`).
- [ ] Commit `feat: update one or all mods in a click`.

### Tâche 5 : barre latérale (Jouer, sans mods, profils, logo) et accueil allégé

**Fichiers :** modifier `ui/app.slint`, `ui/home.slint`, `src/main.rs`, `.po`.

**Interfaces :**
- Consomme : Tâche 2 (méthodes de profils).
- Produit : propriétés `profile-names: [string]`, `profile: int` ; callbacks `switch-profile(int)`, `new-profile(string)`, `rename-profile(string)`, `delete-profile()` ; `fn refresh_profiles(ui, app)` appelé par `refresh_library`.

- [ ] Bas de la barre latérale, dans cet ordre : sélecteur de profil, bouton « ▶ Jouer », lien « jouer sans mods », lien de nouvelle version (existant).
- [ ] Libellé et action de Jouer : `game-running` → « En jeu » inactif ; `home-state == 0` → « Vérification… » inactif ; `home-state == 2` → clic = `page = 0` (l'accueil explique) ; `home-state == 3` → clic = `page = 5` ; sinon `play(false)`.
- [ ] Sélecteur : menu déroulant (liste + « Nouveau profil… » + « Renommer » + « Supprimer » pour le courant), saisie du nom dans un `TextField` du menu, Entrée valide, Échap ferme. Changement réussi → message « Profil « {} » activé ». Supprimer demande confirmation dans le menu.
- [ ] Logo : le mot « Cursed Apple » tient dans 200 px (aujourd'hui coupé) : `draw_brand` dessine le wordmark à la largeur disponible.
- [ ] Accueil : retirer « Jouer avec mes mods », « Jouer sans mods », « Plus de FPS » de la carte ; garder « Réparer » et « Jouer quand même » quand c'est bloqué.
- [ ] Captures `CURSED_PAGE=0..5` : bouton visible partout, logo entier.
- [ ] Commit `feat: Play and profiles in the sidebar`.

### Tâche 6 : Mes mods (recherche, ajouter, corbeille, Annuler) et messages traduits

**Fichiers :** modifier `ui/library.slint`, `ui/widgets.slint` (`NoticeBar`), `ui/app.slint`, `src/main.rs`, `.po`.

**Interfaces :**
- Consomme : Tâche 3 (`trash`, `restore`).
- Produit : `pub fn matches(m: &InstalledMod, query: &str) -> bool` dans `main.rs` (nom, héros, type ; insensible à la casse et aux accents simples) ; propriété `library-query` + callback `library-search(string)` ; `NoticeBar` gagne `action: string` + `callback act()` ; `App.notice_action: Option<NoticeAction>` avec `enum NoticeAction { Restore(String) }` ; propriétés `trash: [TrashRow]`, callbacks `restore(string)`, `open-trash()`.
- Messages codés : propriété `notice-code: string` + `notice-arg: string` ; Slint choisit la phrase `@tr` (`profile-on`, `removed`, `restored`, `updated`, `shared`, `imported`) ; les autres messages Rust restent tels quels dans `notice`.

- [ ] **Test `search_matches`** : « yam » trouve « Yamato remodel » ; « haze » trouve un skin dont `hero == "haze"` ; « skin » trouve par type ; « » trouve tout.
- [ ] En haut : champ de recherche (filtre en direct) + bouton « Ajouter depuis mon PC » (ouvre `local::pick_file`, puis le chemin d'import existant). Le champ de chemin + « add » disparaissent.
- [ ] Désinstaller → message « « {} » supprimé » + action « Annuler » (→ `restore`). Lien « Corbeille ({n}) » → panneau avec « Restaurer » par mod.
- [ ] Commit `feat: search, trash and undo in My mods`.

### Tâche 7 : partage en deux boutons, import vers un nouveau profil

**Fichiers :** modifier `src/local.rs`, `src/main.rs` (`export_share`, `import_share`, `finish_import`), `ui/share.slint`, `.po`.

**Interfaces :**
- Consomme : `Library::create_profile_with`, `unique_name` (Tâche 2).
- Produit : `local::save_file(default_name: &str) -> Option<String>` (kdialog `--getsavefilename`, zenity `--file-selection --save --confirm-overwrite`, PowerShell `SaveFileDialog`) ; `local::pick_file_with(filter: &[&str]) -> Option<String>` (le `pick_file` actuel devient `pick_file_with(&["vpk","zip","7z","rar"])`) ; `fn import_profile_name(path: &Path) -> String` = « Config de {stem} ».
- [ ] **Test `import_profile_name`** : `/x/max.cursed` → « Config de max ». **Test** que `unique_name` donne « Config de max (2) » si le nom existe (déjà couvert Tâche 2, l'appeler ici).
- [ ] « Envoyer ma config » : `save_file("cursed-apple-mods.cursed")` ; annulé → rien ; ajoute `.cursed` si absent ; message « {n} mod(s) partagés » + « {k} mod(s) de ton PC ne sont pas inclus » si k > 0.
- [ ] « Charger la config d'un pote » : `pick_file_with(&["cursed"])` ; annulé → rien ; crée le profil `unique_name(import_profile_name(..))` via `create_profile_with` avec les ids activés de l'import, applique, bascule dessus ; barre « mod {i} sur {n} » + « annuler » (flag `AtomicBool` vérifié entre deux mods ; mods déjà téléchargés gardés).
- [ ] Champs de chemin, « write file », phrase « plain JSON » supprimés.
- [ ] Commit `feat: share and load a config in two clicks`.

### Tâche 8 : boutique (noms lisibles), FPS et Réglages sans jargon

**Fichiers :** modifier `src/store.rs` (`show_files`), `ui/cfg.slint`, `ui/settings.slint`, `.po`.

**Interfaces :** produit `pub fn readable_name(file: &str) -> String`.
- [ ] **Test `readable_names`** : `yamato_red_d0d08.rar` → `yamato red` ; `yamato_remodel_base_corlor.zip` → `yamato remodel base corlor` ; `Haze-Skin_v2.7z` → `Haze Skin v2` ; `mod.vpk` → `mod`. Règle : enlever l'extension, enlever un dernier segment `_` de 5 à 8 caractères hexadécimaux, `_`/`-` → espace.
- [ ] Fiche boutique : `readable_name` + taille.
- [ ] FPS : remplacer `gameinfo.gi`, « convar », « tier » dans les textes ; le bouton « Appliquer » reste visible (dans une barre fixe en bas de la page ou en haut, hors de la zone qui défile).
- [ ] Réglages : bloc « Avancé » replié (données, cache).
- [ ] Commit `feat: plain words in Store, FPS and Settings`.

### Tâche 9 : raccourcis clavier

**Fichiers :** modifier `ui/app.slint`, `ui/store.slint`, `ui/library.slint`.
- [ ] `FocusScope` racine : Ctrl+F → focus du champ de recherche de la page (boutique ou Mes mods ; ailleurs rien) ; Échap → ferme dans l'ordre : menu des profils, confirmation, panneau corbeille, fiche boutique ; Ctrl+1…6 → page 0…5. Aucun raccourci pour Jouer.
- [ ] Vérifier avec `CURSED_INPUT` (frappes `t:`) et une capture : Ctrl+2 ouvre Mes mods. Si le simulateur ne sait pas envoyer Ctrl, vérifier à la main et le dire.
- [ ] Commit `feat: keyboard shortcuts`.

### Tâche 10 : « Quoi de neuf »

**Fichiers :** modifier `src/update.rs`, `src/config.rs`, `src/main.rs`, `ui/app.slint`, `.po`.

**Interfaces :** `Settings.last_seen: Option<String>` (`#[serde(default)]`) ; `pub fn should_show(last_seen: Option<&str>, current: &str, first_run: bool) -> bool` ; `pub fn notes(version: &str) -> Option<String>` (GET `…/releases/tags/v{version}`, champ `body`, Markdown simplifié : titres `#` enlevés, `*`/`-` → `•`) ; propriété `whats-new: string`, callback `whats-new-done()`.
- [ ] **Tests** `should_show` : `(None, "0.2.0", false)` → false ; `(Some("0.1.5"), "0.2.0", false)` → true ; `(Some("0.2.0"), "0.2.0", false)` → false ; `(Some("0.1.5"), "0.2.0", true)` → false. **Test** `plain_notes` sur un corps Markdown d'exemple.
- [ ] Au lancement : toujours enregistrer `last_seen = version courante` ; si `should_show`, chercher `notes` dans un thread et afficher la fenêtre « Quoi de neuf » avec « Compris ». Sans réseau : rien.
- [ ] Commit `feat: what's new after an app update`.

### Tâche 11 : animations, mesure RAM, docs

**Fichiers :** `ui/*.slint`, `README.md`, `docs/STATUS.md`.
- [ ] Animations : `Reveal` sur chaque changement de page (déjà en place pour la plupart) ; survol des cartes : léger décalage vertical + bord ; interrupteurs : `animate` sur la position ; barres de progression : `animate width` ; `NoticeBar` : apparition en hauteur. 120–360 ms, rien en boucle.
- [ ] Mesure : binaire release, `smaps_rollup` à 5 s sur Accueil, Boutique (5 min) et après un profil changé ; noter avant/après dans `STATUS.md` ; au-dessus de 50 Mo RSS → retirer ce qui coûte.
- [ ] `STATUS.md` remis à jour (état réel du projet, décisions de cette refonte) ; README : profils, corbeille, partage, raccourcis.
- [ ] Commit `docs: status and README after the UI revamp`.
