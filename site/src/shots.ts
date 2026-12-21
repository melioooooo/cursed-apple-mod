// The one place that knows about the app captures and recordings.
// To replace a capture: overwrite the files in public/shots/ (same names) and
// update width/height here if the size changed. `sample: true` shows the
// "sample data" note; set it to false once the capture is real.
// `focus` is a box in percent of the picture, used to point at a control.
export type Lang = "en" | "fr";
type Text = Record<Lang, string>;

export interface Shot {
  /** Files are public/shots/<name>-<w>.webp for each entry of `widths`. */
  name: string;
  widths: number[];
  width: number;
  height: number;
  sample: boolean;
  alt: Text;
}

export const shots = {
  mymods: {
    name: "mymods", widths: [800, 1600], width: 1600, height: 900, sample: true,
    alt: {
      en: "The My mods page of Cursed Apple's Mods: a grid of heroes on the left, and on the right the list of mods with a switch on each row.",
      fr: "La page Mes mods de Cursed Apple's Mods : une grille de héros à gauche, et à droite la liste des mods avec un interrupteur sur chaque ligne.",
    },
  },
  hero: {
    name: "hero", widths: [800, 1200], width: 1200, height: 680, sample: true,
    alt: {
      en: "My mods with one hero selected: the three mods of that hero, each with its type and a switch.",
      fr: "Mes mods avec un héros choisi : les trois mods de ce héros, chacun avec son type et un interrupteur.",
    },
  },
  share: {
    name: "share", widths: [800, 1200], width: 1200, height: 680, sample: true,
    alt: {
      en: "The Share page with two panels: send my setup, and load a friend's setup.",
      fr: "La page Partage avec deux panneaux : envoyer ma config, et charger la config d'un pote.",
    },
  },
  fps: {
    name: "fps", widths: [860], width: 860, height: 480, sample: true,
    alt: {
      en: "The FPS page: a slider from Off to Potato, with Off selected and its description below.",
      fr: "La page FPS : une règle de Désactivé à Patate, avec Désactivé choisi et sa description dessous.",
    },
  },
} satisfies Record<string, Shot>;

export interface Recording {
  src: string;
  poster: string;
  width: number;
  height: number;
  label: Text;
}

/** A real screen recording of the walkthrough. Leave null until one exists:
 *  nothing is shown for an empty slot. Put the file in public/shots/. */
export const walkthroughRecording: Recording | null = null;
