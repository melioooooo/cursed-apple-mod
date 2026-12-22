// The app captures: real ones, on a test game with made-up mods, one file per language.
// To replace them, see scripts/crops.py. `phone` is a tighter crop shown under 640 px.
export type Lang = "en" | "fr";

export interface Shot { size: [number, number]; phone: [number, number]; alt: Record<Lang, string> }

export const shots = {
  mods: {
    size: [1600, 880], phone: [920, 760],
    alt: {
      en: "The My mods page: a grid of heroes on the left, and on the right the installed mods, each with a picture, its kind in colour and an on/off switch.",
      fr: "La page Mes mods : la grille des héros à gauche et les mods installés à droite, chacun avec une image, son type en couleur et son interrupteur.",
    },
  },
  store: {
    size: [1320, 684], phone: [906, 780],
    alt: {
      en: "The Store, called The Counter: seven coloured tabs, one per kind of mod, and a parchment panel with rows of mods sorted by downloads. One of them is hidden behind the word Sensitive.",
      fr: "La Boutique, appelée Le Comptoir : sept onglets de couleur, un par type de mod, et un panneau parchemin avec les mods rangés par téléchargements. L'un d'eux est caché derrière le mot Sensible.",
    },
  },
  home: {
    size: [1080, 750], phone: [1040, 780],
    alt: {
      en: "The Home page. It says Almost ready, with buttons Repair and Play anyway, then three things to fix before playing and one thing worth a look.",
      fr: "L'accueil. Il affiche Presque prêt, avec les boutons Réparer et Jouer quand même, puis trois choses à régler avant de jouer et un point à vérifier.",
    },
  },
  fps: {
    size: [1260, 873], phone: [940, 486],
    alt: {
      en: "The FPS page: a line from off to potato with the lean level picked, and the list of the 13 settings it changes.",
      fr: "La page FPS : une ligne de désactivé à patate, le niveau léger choisi, et la liste des 13 réglages qu'il change.",
    },
  },
} satisfies Record<string, Shot>;

export type ShotId = keyof typeof shots;
