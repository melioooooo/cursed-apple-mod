# Cursed Apple Mod — design

Date : 2026-12-08. Nom provisoire.

## Intention

Deadlock Mod Manager (DMM, Tauri + React, GPL-3.0) consomme trop de RAM chez
l'utilisateur et ses amis : son interface est une page web dans un WebView, et
sous Linux le WebKitWebProcess a atteint 7 à 20 Go sur certains onglets
(issues #791, #1402). Il fait aussi beaucoup plus que ce dont ils se servent.

Cursed Apple Mod refait la partie utile, en Rust natif, sans navigateur
embarqué, avec une RAM minimale et une direction artistique qui ressemble au
jeu Deadlock, pas à un outil générique.

Public : l'utilisateur et ses amis joueurs, sur Windows et Linux (CachyOS,
Fedora et autres).

## Objectifs (v1)

1. **Boutique GameBanana** : parcourir, chercher, filtrer (héros, catégorie),
   voir un mod (images, description, fichiers), installer en un clic, choisir
   le fichier ou la variante quand il y en a plusieurs.
2. **Bibliothèque** : liste des mods installés, activer / désactiver,
   désinstaller, un skin actif par héros, signaler une mise à jour disponible
   (vérification à la demande ou au lancement, pas en tâche de fond).
3. **Cfg d'optimisation FPS** : des préréglages fournis (ex. « perf max »,
   « équilibré ») plus un éditeur d'autoexec pour ses propres commandes,
   appliqués par l'appli dans les fichiers du jeu.
4. **Export portable** : un petit fichier texte (`*.cursed`, quelques Ko)
   contenant les mods GameBanana (id du mod, id du fichier choisi, version),
   leur état activé / désactivé, le skin choisi par héros, l'ordre, et les cfg.
   À l'import sur une autre machine : l'appli trouve le jeu, retélécharge les
   mods depuis GameBanana, remet le même état et réapplique les cfg.
   Les mods ajoutés à la main (hors GameBanana) ne suivent pas : l'export le
   dit clairement (« 2 mods locaux non inclus »). *(choix de Claude, à valider)*
5. **Import local** : glisser une archive ou un `.vpk` pour l'ajouter à la
   bibliothèque.
6. **Reprise de DMM** (décision utilisateur) : au premier lancement, l'appli
   lit l'état de Deadlock Mod Manager s'il est présent pour retrouver les ids
   GameBanana des mods déjà installés ; les mods reconnus deviennent des mods
   GameBanana (exportables), les autres des mods locaux. Avertir de fermer DMM :
   les deux applis ne doivent pas gérer le même dossier en même temps.
7. **Interface FR + EN** (décision utilisateur) : chaînes dans des fichiers de
   traduction dès le départ (système natif de Slint), langue du système par
   défaut, bascule dans les réglages.
8. **Détection du jeu** : trouver Deadlock via Steam (`libraryfolders.vdf`),
   sur Windows comme sur Linux (Steam natif, Flatpak `~/.var/app/com.valvesoftware.Steam`),
   avec un chemin manuel en secours.

## Non-objectifs

Profils multiples, éditeur de crosshair, Mod Foundry, navigateur de serveurs,
comptes en ligne, serveur backend propre, Sentry / télémétrie, Discord Rich
Presence, thèmes multiples, réordonnancement manuel des mods en v1 (l'ordre =
ordre d'installation, conservé dans l'export) *(choix de Claude)*.

Plus tard (v2) : **stats de matchs** avec données et analyse stockées en
local ; la récupération passe forcément par le réseau (Steam ou deadlock-api),
le jeu ne garde pas d'historique sur disque.

## Anti-objectifs (échec même si ça marche)

- RAM au repos qui dépasse ~50 Mo, ou qui grossit en naviguant longtemps dans
  la boutique (cache d'images non borné).
- Look « IA / vibecodé » : puces qui pulsent, halos, néons, scanlines,
  crochets HUD, dégradés violets, cartes arrondies génériques.
- Appel réseau vers autre chose que GameBanana (et Steam en v2).
- Casser une installation du jeu : toute modification de fichier du jeu est
  réversible (sauvegarde de `gameinfo.gi` avant écriture).
- Embarquer des fichiers de Valve dans le dépôt GitHub.

## Contraintes

- 100 % Rust. Interface en **Slint** (choisi par l'utilisateur sur
  recommandation) ; pas de WebView, pas d'Electron, pas de Tauri.
- Un seul binaire par plateforme, sans runtime à installer.
- Code écrit de zéro : on ne copie pas le code GPL de DMM. Licence **MIT**
  (décision utilisateur). Dépôt GitHub **privé** sur le compte `melioooooo`
  pour l'instant (décision utilisateur).
- RAR via la crate `unrar` (code C++ embarqué, licence unRAR compatible MIT) :
  seule exception au « 100 % Rust », acceptée pour garder un binaire unique. On peut lire DMM pour comprendre le
  comportement attendu.
- DA Deadlock : la police et les visuels (portraits de héros, icônes) sont lus
  **au lancement depuis l'installation du jeu de l'utilisateur**, jamais
  redistribués. Si l'extraction échoue, police libre de repli proche.
  À vérifier par le builder : les polices Source 2 peuvent être stockées dans
  les VPK sous un format compilé (`.vfont_c`) qu'il faut décoder.

## Approches considérées (interface)

| Option | RAM estimée | Pour | Contre |
|---|---|---|---|
| **Slint** (retenu) | 15–30 Mo, rendu logiciel possible | le plus léger, langage déclaratif proche du CSS, idéal pour une DA précise | écosystème plus petit, certains composants à écrire |
| egui | 40–70 Mo | très rapide à coder, populaire | look générique, DA à redessiner à la main |
| iced | 60–120 Mo (GPU) | moderne, architecture Elm | plus de friction pour le style, plus lourd |

L'utilisateur a choisi Slint : « go slint, je te fais confiance ».

## Tous les types de mods (demande utilisateur à la validation)

L'appli gère tous les mods, pas seulement les skins : **skins / modèles**,
**audio** (voix, sons d'armes, musique), **UI / HUD** (minimap, barres de vie,
menus), **QoL**, **cartes**, **autres**.

- Type déduit de la catégorie GameBanana, sinon des chemins dans le VPK
  (`models/` → skin, `sounds/` ou `soundevents/` → audio, `panorama/` → UI…).
  L'utilisateur peut corriger le type à la main.
- Boutique et bibliothèque filtrables par type ; la bibliothèque est groupée
  par type (skins par héros, puis audio, UI, QoL, cartes, autres).
- **Conflits** : deux mods actifs qui remplacent le même fichier interne sont
  signalés (comparaison des listes de fichiers des VPK, calculées une fois à
  l'installation). Celui qui gagne est indiqué. Utile surtout pour l'UI et
  l'audio, où plusieurs mods touchent les mêmes fichiers.
- Le type et l'état de chaque mod partent dans l'export `.cursed`.

## Choix de Claude (à relire)

- **Héros d'un mod** : catégorie GameBanana d'abord, sinon lecture des chemins
  dans le VPK (`models/heroes/<héros>/`). La règle « un skin actif par héros »
  ne s'applique qu'aux skins ; sons, HUD et cartes en sont exemptés.
- **Archive à plusieurs VPK** : cases à cocher (choix d'un ou plusieurs
  fichiers), rien de précoché s'il y en a plus d'un ; un mod = un ou plusieurs
  VPK dans le modèle et dans l'export.
- **DA Deadlock en v1** : obligatoire (c'est la priorité de l'utilisateur),
  mais l'interface est construite d'abord avec la police de repli pour ne pas
  bloquer ; l'extraction police + portraits depuis le jeu arrive juste après,
  dans la v1.

## Fonctionnement attendu côté jeu (à confirmer par le builder)

- Les mods sont des fichiers `pakNN_dir.vpk` dans `game/citadel/addons/`.
  L'ordre de priorité découle du numéro.
- `game/citadel/gameinfo.gi` doit contenir les SearchPaths qui chargent
  `citadel/addons` ; l'appli l'ajoute si absent, après sauvegarde.
- Désactiver = sortir le fichier du dossier `addons` vers un dossier géré par
  l'appli (pas de suppression).
- Les téléchargements GameBanana sont des archives zip, 7z ou rar contenant un
  ou plusieurs `.vpk` (variantes) : il faut les trois formats.
- Les cfg vont dans `game/citadel/cfg/autoexec.cfg` (bloc délimité géré par
  l'appli, sans écraser les lignes de l'utilisateur). Vérifier si une option de
  lancement est nécessaire pour qu'il soit exécuté.
- API GameBanana publique (apiv11), sans clé ; l'id de jeu Deadlock est à
  confirmer.

## Laissé au builder

Structure des crates, choix des bibliothèques HTTP / archives / async (au plus
léger), format interne de stockage de la bibliothèque, contenu exact des
préréglages FPS (à sourcer et documenter, rien qui ressemble à de la triche),
cache d'images (borné, sur disque), packaging (AppImage / Flatpak / .exe),
CI GitHub Actions pour les builds Windows et Linux.

## Mesure du succès

- RAM mesurée (RSS) au repos et après 5 minutes de boutique, sur Linux et
  Windows, publiée dans le README à côté de DMM.
- Un ami importe un `.cursed` sur un PC vierge et retrouve ses skins sans
  autre manipulation.
