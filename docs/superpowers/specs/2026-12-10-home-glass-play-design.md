# Accueil, verre, Jouer et contrôles — design

Validé par l'utilisateur le 2026-12-10 (maquettes et essai jetable).

## Intention
L'interface actuelle n'est pas intuitive et un mod a échoué en silence. L'appli doit parler à l'utilisateur, être agréable (verre dépoli, petites animations) et vérifier les mods avant de lancer le jeu.

## Décisions
- **Verre simulé** (fond du jeu flouté une fois + panneaux translucides), rendu logiciel. Skia écarté : 189 Mo contre 34 à l'essai. Remplace l'ancienne règle « aucun coin arrondi ».
- Style Deadlock conservé : polices Reaver et VALVE Pulp du jeu, laiton ; fond lu dans les fichiers du jeu, jamais versionné.
- Animations sobres (apparition de page, survols). Pas de halos ni de clignotements.
- Fenêtre redimensionnable, minimum 860 × 560.
- **Accueil** : état en une phrase, bouton Jouer, problèmes avec bouton Réparer, trois raccourcis, héros habillés.
- **Jouer** : contrôle, puis `steam://rungameid/1422450`. Avec un problème bloquant : montrer, proposer Réparer ou « Jouer quand même ».
- Contrôles : VPK manquant ou abîmé, dossier addons désynchronisé, montage absent ou pack DMM actif, réglages FPS effacés ; avertissements : conflits, mod plus vieux que la dernière mise à jour du jeu.

## Non-objectifs (plus tard)
Configs FPS communautaires (Sqooky…) téléchargées depuis GameBanana avec le détail de chaque cran ; détection des plantages en jeu.

## Anti-objectifs
Dépasser 50 Mo au repos ; livrer des images de Valve ; réparer en supprimant un fichier de l'utilisateur.
