# Refonte UI/UX : clarté, Jouer partout, profils — design

Date : 2026-12-15. Branche : `feat/ui-revamp` (partie de `feat/one-click`).

## Intention

L'appli marche, mais elle parle comme un développeur : chemins de fichiers à
taper, `gameinfo.gi`, « convar », « write file », « plain JSON ». Les amis de
l'utilisateur doivent pouvoir s'en servir seuls, sans qu'on leur explique, et
l'appli doit inspirer la même confiance qu'un lanceur de jeu sérieux. La refonte porte sur la clarté, les parcours et la finition, et passe à
une nouvelle direction artistique, « La planque », validée le 2026-12-15 sur
la maquette interactive (voir « Direction artistique » plus bas).

## Objectifs

1. **Jouer toujours visible** : un gros bouton « Jouer » et un lien « sans
   mods » en bas de la barre latérale, sur toutes les pages (choix A validé).
2. **Zéro jargon dans l'interface** : aucun nom de fichier du jeu, aucun
   chemin à taper, aucun terme technique hors d'un bloc « Avancé » replié.
3. **Partage en deux gestes** : « Envoyer ma config » et « Charger la config
   d'un pote », avec les fenêtres de fichier du système et une progression.
4. **Profils de mods** (idée 1).
5. **Tout mettre à jour** (idée 2).
6. **Corbeille avec Annuler** (idée 3).
7. **Recherche dans Mes mods** (idée 4).
8. **Raccourcis clavier** (idée 6).
9. **« Quoi de neuf » après une mise à jour de l'appli** (idée 7).
10. **Bug du badge « update »** (bug 9).
11. **Petites animations** sur les transitions, survols, interrupteurs et
    progressions.

## Non-objectifs

- **Les crans FPS ne changent pas** : la ligne à 6 crans, les configs de la
  communauté et les lignes perso restent comme aujourd'hui (décision de
  l'utilisateur). Seuls le jargon des textes et le bouton « Appliquer » coupé
  en bas de page sont corrigés.
- Pas de police embarquée (on garde les polices lues dans le jeu), pas de
  thème clair.
- Pas de glisser-déposer, ni de navigation manette / Steam Deck (plus tard).
- Pas de mise à jour automatique de l'appli elle-même (on garde le lien).

## Anti-objectifs (échec même si « ça marche »)

- La RAM au repos dépasse ~50 Mo RSS (rendu logiciel, Linux), ou une
  animation fait des pics de plus de ~10 Mo.
- Une action qui modifie le jeu ou supprime quelque chose sans que l'écran le
  dise clairement, ou sans moyen de revenir en arrière quand c'est possible.
- Un utilisateur doit taper un chemin de fichier pour une action courante.
- Un garde-fou existant saute : jeu lancé (`game::ensure_closed`), slots
  étrangers jamais touchés, `gameinfo.gi` sauvegardé, un skin actif par héros.

## Contraintes

- Rust + Slint 1.19, rendu logiciel par défaut, ~50 Mo RSS au repos.
- Windows et Linux ; textes en anglais et en français (`i18n/fr/.../*.po`).
- Les fenêtres de fichier passent par des programmes du système
  (`local::pick_file` : kdialog/zenity, PowerShell sous Windows) : pas de
  nouvelle dépendance pour ça. Il faudra une variante « enregistrer sous ».
- Les messages écrits en Rust sont aujourd'hui en anglais seulement ; ceux qui
  sont touchés par la refonte passent par une traduction (voir plus bas).
- Méthode du projet : une branche, tests unitaires pour la logique (profils,
  corbeille, comparaison de versions, mises à jour), captures `CURSED_SNAPSHOT`
  pour vérifier les écrans, mesure RAM via `/proc/<pid>/smaps_rollup`.

## Approches envisagées

### Placement de « Jouer »
- **A. Bas de la barre latérale** — retenue par l'utilisateur. Place des
  lanceurs (Battle.net, Epic), visible partout, ne prend rien aux pages.
- B. Bandeau en haut de chaque page : mange de la hauteur, concurrence la
  recherche de la boutique.
- C. Bouton flottant : couvre les cartes, fait « appli mobile ».

### Profils
- **Retenue : un profil = la liste des mods activés et leur ordre**, stockée
  dans `library.json` ; changer de profil applique ces états puis resynchronise
  `addons`. Les fichiers des mods ne sont jamais dupliqués.
- Écartée : un dossier `addons` par profil (copies de VPK, des centaines de Mo).
- Écartée : des profils qui embarquent aussi le cran FPS. Le cran reste
  global ; on pourra l'ajouter plus tard si on le demande.

### Corbeille
- **Retenue : déplacer le dossier du mod dans `data/trash/`** avec son entrée
  de bibliothèque, purge après 7 jours au lancement, « Annuler » dans la barre
  de message juste après.
- Écartée : la corbeille du système (dépendance, comportement différent selon
  les OS, et l'utilisateur ne retrouve pas le mod depuis l'appli).

### Bug du badge « update » et définition d'une mise à jour
Sur GameBanana un fichier n'est jamais remplacé : l'auteur en publie un
nouveau (nouvel id) et supprime parfois l'ancien.
- **Retenue (validée par l'utilisateur) : on compare les ids des fichiers
  installés à ceux de la page du mod.**
  - Tous les fichiers installés sont encore sur la page → **pas de mise à
    jour**, même si d'autres variantes ont été publiées depuis.
  - Un fichier installé a disparu et il ne reste **qu'un** fichier sur la
    page → **mise à jour automatique** vers ce fichier, incluse dans « Tout
    mettre à jour ».
  - Un fichier installé a disparu et il en reste **plusieurs** → badge
    « Choisir la nouvelle version » ; le clic ouvre la fiche du mod pour
    choisir ; ce mod est sauté par « Tout mettre à jour ».
  - Mods sans ids de fichiers connus (repris de DMM) : jamais signalés.
- Conséquence : aucune migration de `library.json` ; le champ `version`
  n'est plus utilisé pour décider (gardé pour ne rien casser).
- Écartées : comparer des dates (fausses alertes dès qu'une variante sort) et
  comparer par nom de fichier (les auteurs renomment).

## Ce qui est décidé, écran par écran

### Barre latérale (toutes les pages)
```
 🍎 Cursed Apple          ← logo + nom, sans être coupé
 mods pour deadlock
 ◆ accueil
   mes mods
   boutique
   fps
   partage
   réglages
   [ Profil : Fun ▾ ]     ← sélecteur de profil
 ┌─────────────┐
 │  ▶  JOUER   │          ← bouton doré, toujours là
 └─────────────┘
   jouer sans mods
   v0.1.6 disponible ↗    ← existe déjà
```
- États du bouton : « Jouer » ; « Vérification… » pendant `run_check` ;
  « En jeu » grisé quand Deadlock tourne ; s'il y a un problème bloquant, le
  clic ouvre l'Accueil qui l'explique (« Réparer »). Même logique que
  l'actuel `play(false)` de l'accueil.
- « jouer sans mods » = l'actuel `play-vanilla`.
- Le logo « Cursed Apple » est aujourd'hui coupé à droite : il doit tenir
  dans la largeur de la barre (mise à l'échelle ou taille fixe).

### Accueil
- Le gros titre d'état reste (« Ton Deadlock est prêt », « Deadlock est
  lancé », etc.) avec ses problèmes et « Réparer ».
- Les boutons Jouer / Jouer sans mods de la carte d'accueil disparaissent
  (doublon avec la barre latérale) ; « Réparer » et « Jouer quand même »
  restent quand quelque chose bloque.
- Nouvelle ligne quand des mises à jour existent : « 3 mods ont une mise à
  jour » + « Tout mettre à jour ».

### Mes mods
- En haut : une recherche (filtre par nom, héros, type, en direct) et un
  bouton « Ajouter depuis mon PC » (sélecteur de fichier), à la place du
  champ de chemin + browse + add.
- « Tout mettre à jour » aussi ici quand il y en a.
- Désinstaller → le mod part à la corbeille, la barre de message dit
  « « Yamato » supprimé · Annuler ». Un lien discret « Corbeille (2) » ouvre
  la liste des mods supprimés depuis moins de 7 jours, avec « Restaurer ».
- Les conflits et mods cassés s'expliquent en une phrase avec l'action qui
  règle le problème (déjà en partie fait par `health`, à reprendre dans les
  mêmes mots).

### Boutique
- Fiche d'un mod : quand il y a plusieurs fichiers, on montre un nom lisible
  (nom de fichier sans extension ni suffixe de hachage, ex. « yamato red »)
  avec la taille, au lieu du nom brut.
- Le reste ne change pas (déjà revu le 2026-12-10).

### FPS
- Inchangé dans le fond. Textes sans jargon (« écrit dans les fichiers du
  jeu » au lieu de `gameinfo.gi`, « réglage » au lieu de « convar »), et le
  bouton « Appliquer » toujours visible (pas coupé en bas).

### Partage
```
  Partager ma config
  Tes mods GameBanana et ton réglage FPS dans un petit fichier.

  [ Envoyer ma config ]        → fenêtre « Enregistrer sous » du système
  [ Charger la config d'un pote ] → fenêtre « Ouvrir » du système
       ▓▓▓▓▓▓░░░  2 mods sur 5…  [annuler]
```
- Plus de champs de chemin, plus de « plain JSON ». Les mods locaux non
  inclus sont signalés en une phrase après l'envoi.
- L'import montre sa progression (mod n sur N) et peut être annulé entre
  deux mods ; les mods déjà téléchargés sont gardés (*choix du
  constructeur*).

### Réglages
- Dossier du jeu, langue, version, « Ouvrir le journal » restent.
- Un bloc « Avancé » replié contient les chemins des données et du cache.

### Profils
- Sélecteur dans la barre latérale : liste des profils + « Nouveau profil… »
  + « Renommer » / « Supprimer » pour le profil courant.
- Il existe toujours au moins un profil (« Principal », créé depuis l'état
  actuel à la première ouverture).
- Changer de profil : applique les états activé/désactivé et l'ordre du
  profil, resynchronise, et affiche « Profil « Fun » activé ». Refusé
  pendant que Deadlock tourne (comme toute modification).
- Activer/désactiver un mod ou changer l'ordre modifie le profil courant.
- Un mod installé après la création d'un profil est désactivé dans les
  autres profils. Un mod supprimé disparaît de tous les profils.
- Le partage `.cursed` exporte l'état du profil courant (inchangé côté
  format).
- **Charger la config d'un pote (validé par l'utilisateur)** : crée un
  nouveau profil « Config de <nom du fichier> », y applique l'import et
  bascule dessus. Le profil d'avant reste intact : on y revient en le
  re-sélectionnant. Si le nom existe déjà, on ajoute « (2) », « (3) »…

### Tout mettre à jour
- Utilise la vérification (`store::check_updates`, avec la nouvelle règle
  ci-dessus) et le chemin de mise à jour existant (`Library::update`), un mod
  après l'autre, avec une ligne de progression par mod (comme la boutique)
  et l'annulation. Seuls les mods « mise à jour automatique » sont pris ;
  ceux qui demandent un choix sont listés à part.

### Corbeille
- `data/trash/<id>/` contient le dossier du mod et son entrée de
  bibliothèque. Purge des entrées de plus de 7 jours au lancement.
- « Annuler » / « Restaurer » remet le mod avec son état (activé ou non) et
  son ordre **dans chaque profil où il était** (*choix du constructeur*) : la
  corbeille garde ces appartenances.

### Raccourcis clavier
- Ctrl+F : focus sur la recherche de la page (boutique, Mes mods).
- Échap : ferme la fiche ouverte, une fenêtre de confirmation, ou le menu des
  profils.
- Ctrl+1…6 : change d'onglet.
- Pas de raccourci pour Jouer (risque de lancer le jeu en tapant ailleurs).

### Quoi de neuf
- `settings.json` retient la dernière version vue. Au premier lancement
  d'une version plus récente, une petite fenêtre montre les notes de la
  release GitHub correspondante (corps du texte, Markdown simplifié en texte),
  avec « Compris ». Pas de fenêtre au tout premier lancement (onboarding).
  Sans réseau : rien. Si `settings.json` ne contient pas encore de dernière
  version vue (mise à jour depuis une version qui ne la retenait pas), on
  l'enregistre sans afficher de fenêtre (*choix du constructeur*).

### Animations
- Fondu court entre les pages (on réutilise `Reveal`), carte qui se soulève
  légèrement au survol, interrupteurs animés, barres de progression lissées,
  apparition/disparition de la barre de message.
- Durées 120–360 ms, aucune animation en boucle au repos.
- Toujours fluides : courbe d'accélération douce (ease-out, jamais linéaire
  sauf pour une barre de progression), pas de saut de mise en page, 60 i/s
  visés. Une animation qui saccade est retirée plutôt que livrée.

### Espacement des boutons
- Chaque bouton garde un vrai rembourrage intérieur (au moins 10 px en haut
  et en bas, 18 px sur les côtés pour un bouton texte) et au moins 8 px
  entre deux boutons voisins. L'inclinaison légère ne doit jamais faire
  toucher ni rogner le texte.
- Mesure RAM avant/après ; on retire ce qui dépasse le budget.

## Direction artistique : « La planque »

Validée sur la maquette https://claude.ai/artifact/14WCRt7zBdefQywjDP2jnu
(page « La planque (interactif) »). Mélange de l'interface du jeu, du site
dlck.gg et de nos éléments.

- **Couleurs** : charbon `#100e0e` (fond), `#1a1715` (panneaux), `#2c2926`
  (contrôles), `#3d3833` (filets, éteint), crème `#f7e9d5` (texte, papier),
  `#b3a692` (texte secondaire), encre `#070707`. Bleu `#4d9de0` = action,
  jaune `#ffe14d` = mise à jour, braise `#fb6c34` = conflit, cyan `#60cde3` =
  chiffres. Plus de verre dépoli ni de fond flouté : aplats sombres.
- **Polices** : celles du jeu (Reaver, VALVE Pulp, déjà chargées par
  `assets.rs`). Titres et libellés en capitales grasses ; corps en Reaver.
- **Formes** : plus de biseaux ni d'arrondis. Boutons, barres, étiquettes et
  panneaux sont des rectangles **légèrement inclinés** (−0,7° pour les
  barres, −2° pour les petits boutons), dessinés en `Path` (le rendu logiciel
  de Slint ne tourne pas les éléments ; le texte reste droit). Les titres de
  page sont une étiquette papier crème déchirée en bas (« Prêt à jouer »).
  Lignes de fuite en fond, statiques.
- **Types de mods** : une couleur et un picto chacun, partout (pastilles des
  portraits, filtres, lignes, tuiles, fiche) : Skins orange `#f29a2e`, Audio
  vert `#7bd84a`, Interface violet `#c43ad8`, Confort cyan `#60cde3`, Modèles
  rose `#ff6f91`, Carte lavande `#8f9bff`, Autres beige `#cdbb98`. Nouveau
  type « Modèles » = catégorie GameBanana « Model Replacement ». Pictos SVG
  embarqués dans `ui/icons/`.
- **Barre latérale** repliable (236 px ↔ pictos seuls, 84 px), animée.
- **Accueil** : étiquette « Prêt à jouer » (ou l'état), lignes d'alerte
  (jaune mise à jour, braise conflit) avec leur bouton, loadout en 3 photos
  scotchées montrant la capture entière en 16:9, plus une case « +N ».
- **Mes mods** = écran de choix du héros : grille de portraits (tirés des
  cartes du jeu), pastilles de type par portrait, nom du héros en grand en
  capitales avec ombre portée, carte du héros, puis ses mods (capture,
  pastille, nom, type, note, interrupteur). Boutons « Tous les héros » et
  « Hors héros ». Filtres : type (puces colorées) et état (Tous, Actifs,
  Éteints, À vérifier), cumulables, avec leurs nombres.
- **Boutique** = « Le comptoir » : rails de type à gauche (l'onglet ouvert est
  grand avec son nom, les autres sont des carrés picto), panneau papier, barre
  de filtres (héros via une grille de portraits avec nombre, masquer les
  installés, tri Téléchargés / Récents / Mieux notés), tuiles avec capture,
  pastille, taille, « Installé ». État vide avec « Retirer les filtres ».
- **Fiche d'un mod** (Accueil, Mes mods, Boutique) : panneau par-dessus,
  reste de la fenêtre flouté (capture de la fenêtre floutée une fois côté
  Rust) et assombri ; galerie avec flèches et vignettes, description, stats
  (téléchargements, j'aime, version, mise à jour), fichiers avec taille ;
  installé : interrupteur, mettre à jour, voir sur GameBanana, corbeille ;
  boutique : choisir la version, Installer avec progression.
- **Mouvement** : voir « Animations ».

## Textes traduits côté Rust

Les messages de la barre de message touchés par la refonte (profil activé,
supprimé/Annuler, mises à jour, partage) passent par `@tr` côté Slint : Rust
envoie un code + des valeurs, Slint choisit la phrase. Les autres messages
Rust existants restent en anglais pour l'instant.

## Laissé au constructeur

- Le découpage exact des composants Slint et des fichiers.
- Le détail visuel (tailles, espacements) dans la DA existante.
- La façon de mettre le logo à l'échelle.
- Le nettoyage du nom lisible des fichiers (règle simple, testée).
- Le format exact des profils et de la corbeille dans les fichiers, tant
  qu'un `library.json` existant se charge sans perte.
