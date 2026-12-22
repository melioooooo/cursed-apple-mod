// The app captures: real ones, on a test game with made-up mods, one file per language.
// To replace them, see scripts/crops.py. `phone` is a tighter crop shown under 640 px.
export type Lang = "en" | "fr";

export interface Shot { size: [number, number]; phone: [number, number]; alt: Record<Lang, string> }

export const shots = {
  mods: {
    size: [1600, 880], phone: [464, 430],
    alt: {
      en: "The My mods page: a grid of heroes on the left, and on the right twelve mods, each with its kind in colour and an on/off switch.",
      fr: "La page Mes mods : la grille des héros à gauche et douze mods à droite, chacun avec son type en couleur et son interrupteur.",
    },
  },
  home: {
    size: [806, 484], phone: [596, 420],
    alt: {
      en: "The Home page. It says Ready to play, everything checks out, and shows the loadout: one card per active mod.",
      fr: "L'accueil. Il affiche Prêt à jouer, tout est en ordre, et le loadout : une carte par mod activé.",
    },
  },
  fps: {
    size: [940, 590], phone: [540, 252],
    alt: {
      en: "The FPS page: a line from off to potato with the lean level picked, and the list of the 13 settings it changes.",
      fr: "La page FPS : une ligne de désactivé à patate, le niveau léger choisi, et la liste des 13 réglages qu'il change.",
    },
  },
} satisfies Record<string, Shot>;

export type ShotId = keyof typeof shots;
