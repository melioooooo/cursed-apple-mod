# Trouver le mod fautif

État : validée par l’utilisateur le 23/12, codée le même jour (pas encore commitée, pas essayée avec le vrai Deadlock). Choisi par lui le 23/12 : l'idée (parmi huit) et la façon « guidée ». Tout ce qui est marqué *(proposé)* vient de Claude.

## Pourquoi
Quand Deadlock plante avec des mods, l'Accueil dit de les couper tous puis de les rallumer « quelques-uns à la fois ». C'est long, et c'est au joueur de s'y retrouver. Un ami de l'utilisateur a eu ce cas (`Unable to find child 'mod_christmas_broker'`). L'app doit mener la recherche, et le joueur seulement lancer et répondre.

## But
- Trouver un mod qui plante **ou** qui casse l'affichage, en peu de lancements : `⌈log2(mods actifs)⌉ + 1`. Pour 7 mods : 4 au plus.
- Ne jamais accuser un mod sans l'avoir vérifié.
- Ne jamais abîmer le profil : arrêter, fermer l'app ou couper le PC en route rend les mods comme avant.

## Hors du sujet
- Juger à la place du joueur : l'app ne voit que les fermetures en moins d'une minute.
- Reprendre une recherche après avoir fermé l'app. *(proposé)*
- Trouver plusieurs coupables d'un coup : on coupe le premier, puis on relance une recherche. *(proposé)*
- Envoyer un rapport où que ce soit.

## Façons de faire étudiées
- **A. Guidée** (choisie) : l'app coupe la moitié, lance, le joueur répond. Marche pour tous les problèmes, demande de revenir dans l'app.
- **B. Automatique** : aucun clic, mais ne voit que les plantages au démarrage et accuserait à tort pour les autres.
- **C. Liste de suspects sans lancer** : immédiat, mais une supposition. Gardée pour choisir quels mods tester d'abord.

## Où ça commence *(proposé)*
- **Accueil**, sur la ligne « Deadlock s'est fermé moins d'une minute après son lancement » : le bouton devient « Trouver le mod fautif » s'il y a au moins 2 mods actifs. Avec un seul mod, il reste « Jouer sans mods ». Le texte de la ligne ne demande plus de chercher à la main.
- **Mes mods**, à côté de la Corbeille : « Un mod pose problème ? », dès 2 mods actifs. Pour les plantages en pleine partie et l'affichage cassé, que l'app ne voit pas.
- Si l'Accueil signale un problème que Réparer corrige, il faut réparer d'abord.

## Ce que voit le joueur
Un panneau par-dessus l'app, comme la question « version de Deadlock pas encore essayée ». Échap ne le ferme pas : seul « Arrêter » met fin à la recherche.

1. **Départ** : « 7 mods à vérifier, 4 lancements au plus. À chaque essai, va jusqu'à l'endroit où le problème arrive, puis ferme Deadlock. » → `Commencer`, `Annuler`
2. **En jeu** : « Essai 2 sur 4. Deadlock est ouvert : ferme-le pour répondre. » → `Arrêter`
3. **Réponse** : « Le problème est revenu ? », les suspects restants, et « Deadlock s'est fermé au bout de 20 s » si c'était rapide → `Oui`, `Non, ça marche`, `Refaire l'essai`, `Arrêter`
4. **Vérification** : même écran, tous les mods sauf l'accusé.
5. **Résultat**
   - Vérifié : « C'est X. Sans lui, tout marche. » → `Le laisser coupé`, `Le garder quand même`
   - Pas vérifié : « Couper X ne suffit pas : il y a plusieurs mods fautifs, ou le problème vient du jeu. Essaie Sans mods pour le savoir. » → `Fermer`

Textes en français et en anglais, boutons légèrement inclinés, rien ne bouge au repos.

## Comment l'app cherche
- **Suspects** : tous les mods actifs. En premier ceux qui ont le plus de ces signes : plus vieux que la dernière mise à jour du jeu, interface, mêmes fichiers qu'un autre mod actif. À égalité, l'ordre de chargement.
- **Un essai** : les mods déjà innocentés, plus la première moitié des suspects.
  - Le problème revient → les suspects sont cette moitié.
  - Ça marche → cette moitié est innocentée et reste allumée ; les suspects sont l'autre moitié.
- Garder les innocentés allumés permet de tomber juste quand le problème vient de deux mods ensemble : on trouve celui dont l'arrivée le déclenche.
- **Un seul suspect restant** : la vérification, tous les mods sauf lui.

## Côté code
- `src/culprit.rs` (nouveau) : la recherche seule, sans fenêtre ni fichier (suspects, innocentés, réponse → essai suivant ou résultat). C'est là que sont les tests.
- `Library` : une liste facultative de mods à poser, gardée **en mémoire seulement**, lue par `wanted()` et `synced()`. Les `enabled` et les profils ne changent pas, donc un lancement normal de l'app remet tout.
- Lancement : même chemin que Jouer (remise en place, réglages FPS, attente de la copie vers un autre disque), sans la question « version pas encore essayée ».
- Fin de partie : `watch_game` fait passer le panneau à la réponse et donne la durée.
- Remise en place : à l'arrêt, au résultat et à la fermeture. Si Deadlock tourne encore, dès qu'il se ferme, comme après « Sans mods ».
- Si les mods actifs changent en route (téléchargement qui finit, lien 1-clic), la recherche s'arrête, remet tout et le dit. *(proposé)*
- `Le laisser coupé` : `set_enabled(false)`, donc dans le profil actif seulement.

## Tests
- Pour 2 à 20 mods et chaque coupable possible : le bon mod est trouvé, vérifié, en `⌈log2 n⌉ + 1` lancements au plus.
- Deux mods fautifs seulement ensemble : l'un des deux est accusé et la vérification passe.
- Jeu qui plante même sans mods, ou deux coupables indépendants : « pas vérifié », aucun mod accusé.
- Bibliothèque : pendant un essai, seuls les mods voulus sont dans le jeu, les mods allumés et les profils enregistrés ne changent pas, et un rechargement suivi d'un `sync` remet tout.
- Fenêtre (sans écran) : Échap ne ferme pas, clavier dans le panneau, bouton absent avec un seul mod.
- À la main, par l'utilisateur : une vraie recherche dans Deadlock.

## Limites connues
- Jeu sur un autre disque : les fichiers sont recopiés à chaque essai, donc c'est plus lent.
- Un problème qui n'arrive pas à chaque fois peut fausser une réponse. La vérification le montre souvent, pas toujours.
