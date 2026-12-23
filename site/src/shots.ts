// The app captures: real ones, on a test game with made-up mods, one set per language, cut by scripts/crops.py.
// `w`: the widths of the files, `ratio` of the picture; `m`: the same for the tighter crop a phone gets.
export type Lang = "en" | "fr";

interface Cut { w: number[]; size: [number, number] }
export interface Shot extends Cut { m: Cut; alt: Record<Lang, string> }

export const shots = {
  hero: {
    w: [1120, 2240], size: [2240, 1360], m: { w: [585, 1170], size: [1170, 734] },
    alt: {
      en: "The app on its My mods page: twelve mods in a list, each with its picture, its hero and an on/off switch. On the left, the menu and the Play button.",
      fr: "L'appli sur sa page Mes mods : douze mods en liste, chacun avec son image, son héros et son interrupteur. À gauche, le menu et le bouton Jouer.",
    },
  },
  mods: {
    w: [1090, 2180], size: [2180, 1296], m: { w: [460, 920], size: [920, 960] },
    alt: {
      en: "The hero Abrams is picked: three mods, two skins of which only one is on, and a voice mod.",
      fr: "Le héros Abrams est choisi : trois mods, deux skins dont un seul est activé, et un mod de voix.",
    },
  },
  store: {
    w: [1053, 2106], size: [2106, 1306], m: { w: [460, 920], size: [920, 812] },
    alt: {
      en: "The Store, called The Counter: seven coloured tabs, one per kind of mod, and rows of mods sorted by downloads. One of them is hidden behind the word Sensitive.",
      fr: "La Boutique, appelée Le Comptoir : sept onglets de couleur, un par type de mod, et les mods rangés par téléchargements. L'un d'eux est caché derrière le mot Sensible.",
    },
  },
  home: {
    w: [750, 1500], size: [1500, 1020], m: { w: [726], size: [726, 984] },
    alt: {
      en: "The Home page when something is wrong: buttons Repair and Play anyway, then three things to fix before playing and one thing worth a look.",
      fr: "L'accueil quand quelque chose cloche : les boutons Réparer et Jouer quand même, puis trois choses à régler avant de jouer et un point à vérifier.",
    },
  },
  fps: {
    w: [765, 1530], size: [1530, 1176], m: { w: [453], size: [453, 635] },
    alt: {
      en: "The FPS page with the lean level picked: the 13 settings it changes, counted by group, and the Apply button.",
      fr: "La page FPS, niveau léger choisi : les 13 réglages qu'il change, comptés par groupe, et le bouton Appliquer.",
    },
  },
} satisfies Record<string, Shot>;

export type ShotId = keyof typeof shots;
