# Design system : « La planque »

Une seule source : `ui/theme.slint` (`Theme`) et `ui/widgets.slint`. Aucune valeur en dur dans une page : si un cran manque, on l'ajoute dans `Theme`, on ne le contourne pas.

## Règles qui ne bougent pas

Rien ne bouge au repos (seuls Jouer et l'onglet de la barre latérale survolés s'animent). Pas de coin arrondi, de halo, de flou, de pulsation, de rebond. Le fond de page ne change pas. Les formes sont des rectangles légèrement inclinés (`Tilt`), le texte reste droit.

## Chaque contrôle a son inclinaison (règle voulue)

Sur la première capture, UTILISER, PARCOURIR…, DÉTECTER, CONFIGURER PLUS TARD et SUIVANT penchaient chacun un peu différemment, et c'est ce qui fait « organique ». Pourquoi : tous avaient `-2°`, mais `Tilt` calcule la chute du bord haut en pixels (`largeur × tan(angle)`, plafonnée à `hauteur / 3`) : un bouton large penche donc visiblement plus qu'un bouton étroit. Ce hasard devient la règle :

- `Theme.poses` : 7 angles `-2, -1.4, -2.6, -1, -1.8, +1.2, -2.3` (le `+1.2` penche à l'inverse). L'angle 0 (`-2`) est celui d'avant.
- `Theme.pose(n)` donne l'angle d'un contrôle. Chaque `ActionButton`, `Chip` et `Switch` a un `pose:` explicite (0 par défaut, jamais déduit du libellé, qui peut changer ou se traduire). Dans une liste, on prend l'indice de la boucle (+ un décalage par rangée) ; dans une rangée, deux voisins n'ont jamais le même cran.
- Les barres (`Message`, `Panel`) penchent à peine : `Theme.tilt-bar` (`-0.7`). Deux panneaux côte à côte penchent en sens contraire (Partage).
- Sur un bouton ou une pastille, la chute du bord haut est plafonnée à 22 % de la hauteur (`Tilt.max-drop`) : un bouton très large garde son texte dans la forme. Les titres, panneaux, Jouer et onglets ne sont pas plafonnés.
- Au survol, tout contrôle (bouton, pastille, interrupteur) se met à plat (angle 0) : c'est un changement d'état, pas un mouvement au repos.

## Jetons

| Groupe | Valeurs |
|---|---|
| Palette | `coal #100e0e` (fond), `char` (panneaux), `ash`, `smoke`, `cream`, `mute` (texte discret), `black`, `blue` (action), `link`, `yellow`, `ember`, `cyan`, `paper`, `paper-tile`, `paper-rule` (Boutique) |
| Ajouts | `ember-ink #ff9068` (texte danger sur `smoke`), `smoke-lit #46403a` (survol d'un bouton secondaire), `scrim #100e0efa` (un seul voile derrière toute fenêtre), `paper-shadow/light/fold/fold-deep`, `tape` |
| Espacement | `space-xs 4`, `s 8`, `m 12`, `l 16`, `xl 24`, `xxl 32`, `xxxl 48` (un littéral se range sur le cran le plus proche, le plus petit en cas d'égalité) |
| Texte | `text-label 11` (jamais moins), `text-body 13`, `text-lede 16`, `text-section 22`, `text-title 30` (titres de page, tâche 4), `text-hero 52` ; interlettrage `track-label 0.8`, `track-title 1` |
| Mouvement | `fast 140 ms`, `base 220 ms`, `slow 320 ms`, une seule courbe `ease` (ease-out). Les barres de progression restent `linear`. |
| Inclinaison | `tilt-bar -0.7`, `poses`, `pose(seed)` |

Écart assumé : l'audit proposait 26 px pour les titres de page ; la tâche 4 les a posés à 30, donc `text-title` vaut 30. Le texte courant de 12 px passe à 11 ou 13 selon le cran le plus proche (12 → 11).

## Composants (un seul de chaque)

`ActionButton` (boutons), `Chip` (filtres, tris, langues, groupes de héros ; `tint`, `on-paper`, `wide`), `Switch`, `Message` (toute ligne qui demande l'attention : bandeaux, alertes, erreur Boutique, « en partie masqué ») , `Panel` (tout bloc `char` à bord fin : menu profil, fiche, dock, FPS, Partage), `Modal` (voile `scrim`, panneau, Échap ; `veil-closes` pour fermer au clic) , `Hit` (états des contrôles). Supprimés : `Glass`, `TileCard`, `PaperChip`, `GroupButton`, `LanguageOption`, `Alert`, `NoticeBar`, les dix alias de `Theme`, `font-title`, `radius`.

## États, écrits une fois dans `Hit` et les trois contrôles

- Survol : on éclaircit (`blue` +15 %, `smoke` → `smoke-lit`), le bouton se met à plat.
- Appuyé : on assombrit de 10 % et la forme descend de 1 px.
- Désactivé : fond `ash`, texte `mute`, pas de curseur main.
- Focus (clavier seulement, `FocusReason.tab-navigation`) : contour `blue` de 2 px à 4 px de la forme. Espace et Entrée activent.

## Contrastes (≥ 4,5:1)

Danger sur `smoke` : `ember` 4,0 → `ember-ink` 5,2 ; sur `smoke-lit` 4,6. Texte des pastilles de type (`ui` violet) : 2,7 → ≥ 4,7 (`tint` mélangé de 45 % de `cream`). Survol secondaire : `smoke.brighter(0.2)` (mute 4,1) → `smoke-lit`. « Description d'origine » de la fiche : `smoke` sur `char` 1,5 → `mute` 7,5. Lien de la barre latérale sur survol : ≥ 4,5.
