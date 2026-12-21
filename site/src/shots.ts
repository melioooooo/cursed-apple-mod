// The one place that knows about the app captures and recordings.
// Every picture is a real capture or a 1:1 crop of one (see scripts/make-crops.py).
// To replace one: overwrite public/shots/<file>.webp, fix width/height here, and
// move the `focus` boxes (pixels of that file) if a control moved. `sample: true`
// shows the "sample data" note; set it to false once a capture shows real data.
// `mobile` is an optional tighter crop shown under 640 px so text stays readable.
export type Lang = "en" | "fr";
type Text = Record<Lang, string>;

export interface Pic { file: string; width: number; height: number }
export interface Shot { desktop: Pic; mobile?: Pic; sample: boolean; alt: Text }
export interface Box { x: number; y: number; w: number; h: number }

const p = (file: string, width: number, height: number): Pic => ({ file, width, height });

export const shots = {
  app: {
    desktop: p("hero-app", 1600, 900), mobile: p("hero-app-m", 480, 400), sample: true,
    alt: {
      en: "The My mods page of Cursed Apple's Mods: a grid of heroes on the left, and on the right the list of mods with a switch on each row.",
      fr: "La page Mes mods de Cursed Apple's Mods : une grille de héros à gauche, et à droite la liste des mods avec un interrupteur sur chaque ligne.",
    },
  },
  loadout: {
    desktop: p("home-loadout", 1010, 200), mobile: p("home-loadout-m", 400, 200), sample: true,
    alt: {
      en: "Your loadout on the Home page: one taped card per active mod, each with its kind in colour.",
      fr: "Ton loadout sur l'accueil : une carte scotchée par mod activé, chacune avec son type en couleur.",
    },
  },
  list: {
    desktop: p("mods-list", 480, 420), sample: true,
    alt: {
      en: "The mods list: counts per kind, filters, and one row per mod with its switch.",
      fr: "La liste des mods : le compte par type, les filtres, et une ligne par mod avec son interrupteur.",
    },
  },
  heroes: {
    desktop: p("heroes", 250, 420), sample: true,
    alt: {
      en: "The hero picker, with one hero selected and a coloured mark for each kind of mod it has.",
      fr: "Le choix du héros, avec un héros sélectionné et une marque de couleur pour chaque type de mod qu'il a.",
    },
  },
  fpsSlider: {
    desktop: p("fps-slider", 750, 255), mobile: p("fps-slider-m", 335, 255), sample: true,
    alt: {
      en: "The FPS slider from Off to Potato, with the description of the selected level underneath.",
      fr: "La règle FPS de Désactivé à Patate, avec la description du niveau choisi dessous.",
    },
  },
  fpsModal: {
    desktop: p("fps-modal", 620, 305), mobile: p("fps-modal-m", 420, 160), sample: false,
    alt: {
      en: "The welcome question: prettier or smoother, with six levels from Off to Potato.",
      fr: "La question de bienvenue : plus beau ou plus fluide, avec six niveaux de Désactivé à Patate.",
    },
  },
  share: {
    desktop: p("share-panels", 725, 235), mobile: p("share-panel-m", 350, 222), sample: false,
    alt: {
      en: "The Share page: one panel to send your setup, one to load a friend's setup.",
      fr: "La page Partage : un panneau pour envoyer ta config, un pour charger celle d'un pote.",
    },
  },
  pick: {
    desktop: p("step-pick", 860, 480), mobile: p("step-pick-m", 350, 250), sample: true,
    alt: {
      en: "My mods with a hero selected: the hero grid on the left, that hero's mods on the right.",
      fr: "Mes mods avec un héros choisi : la grille de héros à gauche, les mods de ce héros à droite.",
    },
  },
  switch: {
    desktop: p("step-switch", 860, 480), mobile: p("step-switch-m", 420, 300), sample: true,
    alt: {
      en: "The mods list with a blue switch on the first row: that mod is on.",
      fr: "La liste des mods avec un interrupteur bleu sur la première ligne : ce mod est activé.",
    },
  },
  play: {
    desktop: p("step-play", 1200, 680), mobile: p("step-play-m", 350, 250), sample: true,
    alt: {
      en: "The sidebar with the big blue Play button and the smaller Without mods button under it.",
      fr: "La barre latérale avec le gros bouton bleu Jouer et le petit bouton Sans mods dessous.",
    },
  },
  first: {
    desktop: p("step-first", 740, 416), mobile: p("step-first-m", 420, 300), sample: false,
    alt: {
      en: "The welcome window asking whether you want the game prettier or smoother.",
      fr: "La fenêtre de bienvenue qui demande si tu veux le jeu plus beau ou plus fluide.",
    },
  },
} satisfies Record<string, Shot>;

export type ShotId = keyof typeof shots;

/** Boxes that point at a control, in pixels of the file shown (desktop, mobile). */
export const focus: Partial<Record<ShotId, { desktop?: Box; mobile?: Box }>> = {
  pick: { desktop: { x: 119, y: 82, w: 70, h: 50 }, mobile: { x: 34, y: 57, w: 70, h: 50 } },
  switch: { desktop: { x: 736, y: 240, w: 60, h: 32 }, mobile: { x: 366, y: 180, w: 60, h: 32 } },
  play: { desktop: { x: 14, y: 544, w: 208, h: 64 }, mobile: { x: 14, y: 104, w: 208, h: 64 } },
};

export interface Recording { src: string; poster: string; width: number; height: number; label: Text }

/** A real screen recording of the walkthrough. Leave null until one exists:
 *  nothing is shown for an empty slot. Put the files in public/shots/. */
export const walkthroughRecording: Recording | null = null;
