# Design system : « La planque »

Une seule source : `ui/theme.slint` (`Theme`) et `ui/widgets.slint`. Aucune valeur en dur dans une page : si un cran manque, on l'ajoute dans `Theme`, on ne le contourne pas.

## Règles qui ne bougent pas

Rien ne bouge au repos (seuls Jouer et l'onglet de la barre latérale survolés s'animent). Pas de coin arrondi, de halo, de flou, de pulsation, de rebond. Le fond de page ne change pas : le sceau à la craie (`ui/brand/oracle.png`, à nous : notre logo, les lunes, des cercles au trait déchiré ; dessiné par `tools/oracle.py`), fixe, calé en bas à droite, un pixel d'image par pixel d'écran, à peine plus clair que `coal`. Les formes sont des rectangles légèrement inclinés (`Tilt`), le texte reste droit.

## Chaque contrôle a son inclinaison (règle voulue)

Sur la première capture, UTILISER, PARCOURIR…, DÉTECTER, CONFIGURER PLUS TARD et SUIVANT penchaient chacun un peu différemment, et c'est ce qui fait « organique ». Pourquoi : tous avaient `-2°`, mais `Tilt` calcule la chute du bord haut en pixels (`largeur × tan(angle)`, plafonnée à `hauteur / 3`) : un bouton large penche donc visiblement plus qu'un bouton étroit. Ce hasard devient la règle :

- `Theme.poses` : 7 angles `-2, -1.4, -2.6, -1, -1.8, +1.2, -2.3` (le `+1.2` penche à l'inverse). L'angle 0 (`-2`) est celui d'avant.
- `Theme.pose(n)` donne l'angle d'un contrôle. Chaque `ActionButton`, `Chip` et `Switch` a un `pose:` explicite (0 par défaut, jamais déduit du libellé, qui peut changer ou se traduire). Dans une liste, on prend l'indice de la boucle (+ un décalage par rangée) ; dans une rangée, deux voisins n'ont jamais le même cran.
- Les barres (`Message`, `Panel`) penchent à peine : `Theme.tilt-bar` (`-0.7`). Deux panneaux côte à côte penchent en sens contraire (Partage).
- Sur un bouton ou une pastille, la chute du bord haut est plafonnée à 22 % de la hauteur (`Tilt.max-drop`) : un bouton très large garde son texte dans la forme. Les titres, panneaux, Jouer et onglets ne sont pas plafonnés.
- Au survol, tout contrôle (bouton, pastille, interrupteur) se met à plat (angle 0) : c'est un changement d'état, pas un mouvement au repos.

## Exception : le panneau de la Boutique

Le comptoir suit la structure d'un panneau de boutique de jeu (demande du joueur) : onglets de type collés au bord gauche, arrondis côté extérieur, l'onglet ouvert plus haut et sa couleur qui descend tout le bord du panneau ; papier hachuré dans un cadre sombre ; plaque à bouts entaillés ; une boîte par bande (téléchargements 1M+/100k+/10k+/1k+/moins, ou âge : semaine, mois, année, avant, selon le tri) avec son étiquette ; petites cartes crème à coins de 4 px. Ici seulement, coins arrondis permis et ni onglets ni cartes ne penchent. Survol d'une carte : elle grandit un peu (pas avec « Réduire les animations ») et les autres pâlissent. Textures faites par nous, aucune image du jeu.

## Jetons

| Groupe | Valeurs |
|---|---|
| Palette | `coal #070b0d` (fond, l’encre du site), `char` (panneaux), `ash`, `smoke`, `cream`, `mute` (texte discret), `black`, `lamp #eab258` (action, l’ambre du site ; son texte est toujours `black`), `link`, `yellow`, `ember`, `cyan`, `paper`, `paper-tile`, `paper-rule` (Boutique) |
| Ajouts | `ember-ink #ff9068` (texte danger sur `smoke`), `smoke-lit #2f4643` (survol d'un bouton secondaire), `scrim #070b0dfa` (un seul voile derrière toute fenêtre), `tape` |
| Espacement | `space-xs 4`, `s 8`, `m 12`, `l 16`, `xl 24`, `xxl 32`, `xxxl 48` (un littéral se range sur le cran le plus proche, le plus petit en cas d'égalité) |
| Texte | `text-label 11` (jamais moins), `text-body 13`, `text-lede 16`, `text-section 22`, `text-title 30` (titres de page, tâche 4), `text-hero 52` ; interlettrage `track-label 0.8`, `track-title 1` |
| Mouvement | `fast 140 ms`, `base 220 ms`, `slow 320 ms`, une seule courbe `ease` (ease-out). Les barres de progression restent `linear`. |
| Inclinaison | `tilt-bar -0.7`, `poses`, `pose(seed)` |
| Boutique | `paper-frame` (cadre, plaque, étiquettes), `paper-ink` (texte sur papier), `mint` (chiffre d'une bande) ; textures maison `icons/hatch.png` (hachures), `icons/mottle.png` (peinture des onglets) |

Écart assumé : l'audit proposait 26 px pour les titres de page ; la tâche 4 les a posés à 30, donc `text-title` vaut 30. Le texte courant de 12 px passe à 11 ou 13 selon le cran le plus proche (12 → 11).

## Composants (un seul de chaque)

`ActionButton` (boutons), `Chip` (filtres, tris, langues, groupes de héros ; `tint`, `on-paper`, `wide`), `Switch`, `Message` (toute ligne qui demande l'attention : bandeaux, alertes, erreur Boutique, « en partie masqué ») , `Panel` (tout bloc `char` à bord fin : menu profil, fiche, dock, FPS, Partage), `Modal` (voile `scrim`, panneau, Échap ; `veil-closes` pour fermer au clic) , `Hit` (états des contrôles). Supprimés : `Glass`, `TileCard`, `PaperChip`, `GroupButton`, `LanguageOption`, `Alert`, `NoticeBar`, les dix alias de `Theme`, `font-title`, `radius`.

## États, écrits une fois dans `Hit` et les trois contrôles

- Survol : on éclaircit (`lamp` +15 %, `smoke` → `smoke-lit`), le bouton se met à plat.
- Appuyé : on assombrit de 10 % et la forme descend de 1 px.
- Désactivé : fond `ash`, texte `mute`, pas de curseur main.
- Focus (clavier seulement) : contour `lamp` de 2 px à 4 px de la forme, doublé d’un trait `black` de 1 px : l’ambre seul ne se voit pas sur le papier de la Boutique (1,4:1). Espace et Entrée (pavé numérique compris) activent. Détails plus bas.

## Dessins pixel

Les mêmes que sur le site, à nous, dans `ui/pixel/` ; refaits par `tools/pixel-art.py`. `Drawing` : l’image d’un mod qui n’en a pas, une par type. `Rooms` : les six fenêtres de la ville, éteintes quand aucun mod n’est installé, allumées au premier lancement. Toujours un facteur entier de pixels écran, jamais animés.

## Contrastes (≥ 4,5:1)

Danger sur `smoke` : `ember-ink` 5,6 ; sur `smoke-lit` 4,5. `mute` sur `smoke` 5,7. `black` sur `lamp` 10,6. Texte des pastilles de type (`ui` violet) : 2,7 → ≥ 4,7 (`tint` mélangé de 45 % de `cream`). Survol secondaire : `smoke.brighter(0.2)` (mute 4,1) → `smoke-lit`. « Description d'origine » de la fiche : `smoke` sur `char` 1,5 → `mute` 7,5. Lien de la barre latérale sur survol : ≥ 4,5.

## Clavier et focus

Tout ce que la souris fait, le clavier le fait. Une seule règle d'écriture : un contrôle cliquable est un `Hit` (jamais un `TouchArea` nu), et son composant porte le rôle et le nom.

- **Tab / Maj+Tab** suivent l'ordre de lecture (l'ordre de l'arbre : barre latérale, puis la page). Un contrôle désactivé (`active: false`) n'est pas un arrêt. `keys` (le `FocusScope` de la fenêtre) n'est pas un arrêt non plus : il garde le focus quand rien d'autre ne l'a et porte les raccourcis.
- **Flèches** dans une liste ou une grille : les contrôles d'une même liste ont le même `group` (un numéro que personne d'autre n'utilise, voir les numéros déjà pris dans `ui/*.slint`), un `index`, un `count` et `cols` par rangée (une rangée de pastilles : `cols` = `count` ; une colonne : 1). Haut/Bas bougent d'une rangée, Gauche/Droite d'un cran, sans repli aux bords. Ajouter une liste, c'est donner ces quatre valeurs et un nouveau `group`.
- **Anneau de focus** : il se montre quand la dernière entrée vient du clavier (`Focus.by-key` : Tab, ou une touche sur un contrôle), jamais après un clic. Le `FocusScope` d'un `Hit` fait la taille de l'anneau : une liste qui défile jusqu'au contrôle montre donc aussi l'anneau. Un parent qui coupe (`clip: true`, `Flickable`) doit laisser 4 px autour de ce qu'il contient : `SmoothFlick.bleed`, les pastilles de filtre de Mes mods, les miniatures de la fiche. Un test (`no_focus_ring_is_cut_by_a_clipping_parent`) refait le tour de chaque page.
- **Panneaux** (`Modal`, fiche, menu profil, choix du héros de la Boutique) : le composant `Trap` garde Tab dedans (un marqueur désactivé au début, une sentinelle à la fin qui laisse passer les clics : `focus-on-click: false`, sinon elle avale la souris ; Maj+Tab sur le premier contrôle y reste) et sort sur Échap. Chaque panneau a un rang (`layer`, du plus bas au plus haut : menu ou choix du héros 1, corbeille 2, fiche 3, Nouveautés 4, mises à jour 5, build non testé 6, aperçu de partage 7, premier lancement 8, liste illisible 9) ; `AppWindow` calcule le plus haut ouvert (`Focus.layer`).
- **Entrée et retour, une seule règle** : `Focus.current` est le dernier contrôle qui a eu le focus (boutons, champs de texte, zone des lignes FPS), `Focus.base` ce qu'il était quand le premier panneau s'est ouvert. Quand le dernier panneau se ferme (un seul, ou deux ensemble, ou l'un à la place de l'autre), le focus retourne à `base` ; s'il n'existe plus, au premier contrôle du panneau resté ouvert, ou à `keys`. Pas de pile. Un panneau ouvert par un appui (`Focus.armed`, quelques dizaines de ms) met le focus sur son premier contrôle ; un panneau ouvert par l'appli (mises à jour, Nouveautés, build non testé) prend le focus lui-même sans en presser aucun : la frappe du joueur n'active rien, et le premier Tab atteint le premier contrôle. Un clic ne déplace jamais le focus (la liste ne défile pas, le champ de texte garde ses touches) ; si le clic ouvre un panneau, `Focus.pressed` dit quel contrôle c'est et `base` vaut celui-là. Au retour, Slint fait défiler la liste jusqu'au contrôle s'il est en partie caché : c'est le seul saut possible.
- **Jamais de focus sur rien** : Slint ne rend pas le focus quand le contrôle qui l'a disparaît (autre liste, autre page). Après un appui, un changement de page ou une fermeture, `Focus.settle()` demande aux contrôles qui l'a, puis rend le focus au panneau du dessus ou à `keys`. Un appui qui arrive pendant la vérification la recommence. Fenêtre inactive (le jeu a pris le premier plan), Slint met le contrôle « dehors » sans qu'il ait disparu : la vérification attend (`Focus.deferred`) et reprend au retour de la fenêtre (`Focus.active`, écrit par le crochet winit de `main.rs`). Les listes que le code Rust remplit sont modifiées en place (`fill`, jamais un nouveau modèle), pour que le focus reste sur la ligne.
- Les raccourcis (Ctrl+1 à 6, Ctrl+F, Échap) marchent où que soit le focus : un contrôle ne prend pas les touches qu'il n'utilise pas.

## Lecteur d'écran

Rôle, nom et état sont sur le composant, pas sur le `Hit` : `ActionButton` bouton, `Switch` interrupteur (coché), `Chip` bouton à bascule (coché = courant), onglets de la barre latérale `tab` dans une `tab-list` (sélectionné), lignes de mods `list-item` (« Nom, On » + la ligne d'état en description) dans une `list`, tuiles de la Boutique et portraits bouton (nom, installé), fichiers de la fiche case à cocher, champs `text-input` (le texte d'invite sert de nom). Un bouton qui n'est qu'une icône reçoit `spoken:` (traduit). Les textes qui répètent le nom d'un contrôle ou qui ne servent qu'à mesurer (`ghost`, `play-ghost`, `notes-ghost`) ont `accessible-role: none`. Les `Message` sont lus à leur apparition (`accessible-live-region`). Zones qui défilent : `Scroller` (flèches, Page, Début, Fin au clavier).

Limites de Slint 1.19 : pas de rôle « dialogue » ni de « modal » pour les lecteurs, donc la page derrière un panneau reste lisible en navigation virtuelle (seul le focus clavier est piégé) ; l'animation de défilement vers le contrôle focalisé suit la préférence du système, pas notre réglage. Une zone `Scroller` ne reçoit pas le focus par un clic ; son `TouchArea` d'effacement de l'anneau est sous la vue (au-dessus, il avalerait les clics et le survol de ce qu'elle contient : lignes de fichiers, pastilles).

## Réduire les animations

Réglages, « Réduire les animations » (`settings.json`, `reduce_motion`, faux par défaut ; un ancien fichier se charge). Pas de détection du système. `Motion.reduce` (Rust l'écrit au démarrage et au changement) met `Theme.fast/base/slow` à 0 : tous les fondus, glissements et la hauteur des messages deviennent instantanés ; `Theme.stagger(n)` (décalage des tuiles) vaut 0. Rien de plus à écrire pour une nouvelle animation si elle prend ses durées dans `Theme`. Le mouvement au survol (aplatir une inclinaison, soulever une carte, faire défiler les poses de Jouer et des onglets, agrandir une icône) s'écrit avec `hit.lifted` ou `!Theme.reduce-motion`, jamais avec `hit.hover` seul : l'inclinaison propre à chaque contrôle reste, immobile. La molette de `SmoothFlick` défile d'un coup, sans glissade, et les cartes fantômes de la Boutique ne pulsent plus.
