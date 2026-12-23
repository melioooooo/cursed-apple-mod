// The app captures: real ones, on a test game with made-up mods, one file per language.
// To replace them, see scripts/crops.py. `phone` is a tighter crop shown under 640 px, `tablet` one under 1024 px.
export type Lang = "en" | "fr";

export interface Shot { size: [number, number]; phone: [number, number]; tablet?: [number, number]; alt: Record<Lang, string> }

export const shots = {
  mods: {
    size: [1600, 880], phone: [748, 798], tablet: [1240, 1021],
    alt: {
      en: "The My mods page: the installed mods, each with its picture, its hero and an on/off switch.",
      fr: "La page Mes mods : les mods installés, chacun avec son image, son héros et son interrupteur.",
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
    size: [1080, 750], phone: [726, 984],
    alt: {
      en: "The Home page when something is wrong: buttons Repair and Play anyway, then three things to fix before playing and one thing worth a look.",
      fr: "L'accueil quand quelque chose cloche : les boutons Réparer et Jouer quand même, puis trois choses à régler avant de jouer et un point à vérifier.",
    },
  },
  fps: {
    size: [1260, 873], phone: [453, 635],
    alt: {
      en: "The FPS page with the lean level picked: the 13 settings it changes, counted by group.",
      fr: "La page FPS, niveau léger choisi : les 13 réglages qu'il change, comptés par groupe.",
    },
  },
} satisfies Record<string, Shot>;

export type ShotId = keyof typeof shots;
