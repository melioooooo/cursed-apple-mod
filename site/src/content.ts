import type { Lang } from "./shots";

export const REPO = "https://github.com/melioooooo/cursed-apple-mod";
export const RELEASES = `${REPO}/releases/latest`;
export const FILES = {
  windows: { installer: "cursed-apple-mod-setup-windows-x86_64.exe", raw: "cursed-apple-mod-windows-x86_64.exe" },
  linux: { installer: "cursed-apple-mod-installer-linux-x86_64.run", raw: "cursed-apple-mod-linux-x86_64" },
} as const;
export const dl = (file: string) => `${RELEASES}/download/${file}`;

/** The six portraits of the top floor, in the order of public/decor/hero-*.webp; kind colours from Kinds in ui/theme.slint. */
export const ROOMS = [
  { on: true, color: "#f29a2e", kind: { en: "Skin", fr: "Skin" }, name: { en: "Rainy Night Coat", fr: "Manteau de pluie" } },
  { on: true, color: "#7bd84a", kind: { en: "Audio", fr: "Audio" }, name: { en: "Old Radio Voices", fr: "Voix de radio" } },
  { on: false, color: "#d565e6", kind: { en: "UI", fr: "Interface" }, name: { en: "Thin Crosshair", fr: "Viseur fin" } },
  { on: true, color: "#60cde3", kind: { en: "QoL", fr: "Confort" }, name: { en: "Clear Timers", fr: "Minuteurs lisibles" } },
  { on: false, color: "#ff6f91", kind: { en: "Model", fr: "Modèle" }, name: { en: "Round Hat", fr: "Chapeau melon" } },
  { on: false, color: "#8f9bff", kind: { en: "Map", fr: "Carte" }, name: { en: "Foggy Streets", fr: "Rues dans le brouillard" } },
] as const;

interface Item { name: string; text: string }

export interface Copy {
  lang: Lang;
  meta: { title: string; description: string };
  skip: string;
  nav: { download: string; features: string; install: string; faq: string; label: string; langLabel: string; motionOff: string };
  lift: { label: string; cage: string; stops: [city: string, roofs: string, topFloor: string, street: string, station: string, machines: string, door: string] };
  dlWindows: string; dlLinux: string;
  hero: { title: string; lede: string; phone: string; noMac: string; releases: string; early: string };
  mods: { title: string; text: string };
  flip: { title: string; text: string; legend: string; count: string };
  store: { title: string; text: string; sensitive: string };
  home: { title: string; text: string };
  fps: { title: string; text: string };
  notes: Item[];
  captures: string;
  install: {
    title: string; early: string;
    win: { lines: string[]; get: string; raw: string };
    linux: { lines: string[]; code: string; get: string; raw: string; copy: string; copied: string };
    factsTitle: string;
    facts: Item[];
  };
  faq: { title: string; items: { q: string; a: string }[] };
  door: { title: string; text: string; phone: string };
  share: { send: string; copied: string };
  footer: { github: string; releases: string; license: string; issues: string; fonts: string; unofficial: string; images: string; steam: string; made: string };
}

const linuxCode = `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`;

const en: Copy = {
  lang: "en",
  meta: {
    title: "Cursed Apple's Mods: a light mod manager for Deadlock",
    description: "A native mod manager for Deadlock on Windows and Linux. About 40 MB of RAM, one-click installs from GameBanana, FPS levels, setups you can send to a friend. Free, MIT, no account. Early version.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "Features", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language", motionOff: "Your system turns them off." },
  lift: { label: "Storeys", cage: "Lift", stops: ["The city", "The roofs", "Top floor", "The street", "The station", "Machine room", "The door"] },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  hero: {
    title: "A light mod manager for Deadlock",
    lede: "A native app for Windows and Linux. With its window open it takes about 40 MB of RAM, measured on Linux. Free, open source, no account.",
    phone: "It runs on a PC, so keep the link for later.",
    noMac: "There is no macOS version.",
    releases: "All files on GitHub",
    early: "Early version of a fan project, not affiliated with Valve.",
  },
  mods: {
    title: "Pick a hero, see what they wear",
    text: "Everything you installed is on one page, hero by hero, with one skin each. Add a .vpk or an archive from your disk, and update all your mods with one button.",
  },
  flip: {
    title: "One mod, one switch",
    text: "Try them. The app works the same way: turn a mod off and it stays on your disk, ready for another night.",
    legend: "Six mods to switch on and off", count: "mods on",
  },
  store: {
    title: "GameBanana mods, inside the app",
    text: "Browse skins, interfaces and sounds, listen to a sound mod before you take it, and install in one click.",
    sensitive: "Sensitive mods stay hidden until you ask to see them.",
  },
  home: {
    title: "It checks before you play",
    text: "Home sorts what it finds by urgency: fix it now, have a look, or just good to know. When nothing is wrong, you get one line.",
  },
  fps: {
    title: "Prettier or smoother, you choose",
    text: "Five levels of ours, plus community configs from OptimizationLock. Each one lists what it changes before you apply it.",
  },
  notes: [
    { name: "Share", text: "Your setup fits in a small .cursed file. A friend loads it and their app downloads the mods." },
    { name: "Profiles", text: "Keep several setups, each with its own mods, and switch from the sidebar." },
    { name: "Trash", text: "Removed the wrong mod? It waits 7 days before it goes." },
  ],
  captures: "Real captures of the app on a test game. The mods in them are made up.",
  install: {
    title: "Install",
    early: "Quit Deadlock Mod Manager before the first launch. Cursed Apple can take over its mods. After that, don't use both on the same game.",
    win: {
      lines: [
        "It installs for your user only, without admin rights.",
        "The app isn't signed, so SmartScreen will warn you. Click More info, then Run anyway.",
        "This version is built and tested automatically on Windows, but nobody has used it there by hand yet. Tell us what looks wrong.",
      ],
      get: "Download for Windows", raw: "Without the installer",
    },
    linux: {
      lines: [
        "It installs for your user only, without root. Any x86_64 distribution with glibc 2.35 or newer, on X11 or Wayland. Steam can be native, Flatpak or Snap.",
        "Sound previews need ffplay, mpv or pw-play. The file picker uses kdialog or zenity.",
      ],
      code: linuxCode,
      get: "Download for Linux", raw: "Without the installer", copy: "Copy the commands", copied: "Copied",
    },
    factsTitle: "What it touches",
    facts: [
      { name: "What it writes", text: "Your mods in game/citadel/addons, and gameinfo.gi in game/citadel, with a copy kept. Files it did not put there are left alone." },
      { name: "Who it talks to", text: "GameBanana and GitHub, for mods and updates. No account, no telemetry." },
      { name: "Updating the app", text: "One click. The download is checked (SHA-256), and if anything fails the old version stays." },
      { name: "Undoing everything", text: "Turn your mods off, run Verify integrity of game files in Steam, uninstall. The app's two folders keep your mods until you delete them." },
    ],
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Deadlock just got an update. Will my mods still work?", a: "The app warns you when your game is newer than the last build someone checked. Try a launch with your mods anyway. If it works, play on. If it doesn't, start the game with No mods for now. The warning goes away on its own once someone has checked the new game build, no app update needed." },
      { q: "Can it break my game?", a: "It keeps a copy of gameinfo.gi before it changes it. If you want a clean game, Verify integrity of game files in Steam restores it." },
      { q: "Is it official?", a: "No. It is a fan project, not affiliated with Valve or GameBanana." },
      { q: "Mac? Other languages?", a: "Windows and Linux only, in English and French." },
    ],
  },
  door: { title: "Come in, it's open", text: "Free, open source, no account.", phone: "See you on your PC: Windows or Linux." },
  share: { send: "Send me the link", copied: "Link copied" },
  footer: {
    github: "Source on GitHub", releases: "Releases", license: "MIT licence", issues: "Report a problem", fonts: "Font licence",
    unofficial: "Cursed Apple's Mods is an unofficial fan project. It is not affiliated with or endorsed by Valve or GameBanana. Deadlock is a trademark of Valve Corporation.",
    images: "The scenes and heroes around the text are made from official Deadlock images, © Valve Corporation, taken from",
    steam: "the game's Steam page",
    made: "This site loads no trackers.",
  },
};

const fr: Copy = {
  lang: "fr",
  meta: {
    title: "Cursed Apple's Mods : un gestionnaire de mods léger pour Deadlock",
    description: "Un gestionnaire de mods natif pour Deadlock, sur Windows et Linux. Environ 40 Mo de RAM, installation en un clic depuis GameBanana, niveaux FPS, configs à envoyer à tes potes. Gratuit, MIT, sans compte. Encore jeune.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Fonctions", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue", motionOff: "Ton système les a coupées." },
  lift: { label: "Étages", cage: "Ascenseur", stops: ["La ville", "Les toits", "Dernier étage", "La rue", "La station", "Salle des machines", "La porte"] },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  hero: {
    title: "Un gestionnaire de mods léger pour Deadlock",
    lede: "Une appli native pour Windows et Linux. Fenêtre ouverte, elle prend environ 40 Mo de RAM, mesurés sous Linux. Gratuite, open source, sans compte.",
    phone: "Elle s'installe sur un PC. Garde le lien pour plus tard.",
    noMac: "Il n'y a pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "Une appli encore jeune, faite par des fans, sans lien avec Valve.",
  },
  mods: {
    title: "Choisis un héros, vois ce qu'il porte",
    text: "Tout ce que tu as installé tient sur une page, héros par héros, avec un skin chacun. Ajoute un .vpk ou une archive depuis ton disque, et mets tous tes mods à jour avec un seul bouton.",
  },
  flip: {
    title: "Un mod, un interrupteur",
    text: "Essaie. Dans l'appli, c'est pareil : un mod éteint reste sur ton disque, prêt pour un autre soir.",
    legend: "Six mods à allumer ou éteindre", count: "mods allumés",
  },
  store: {
    title: "Les mods de GameBanana, dans l'appli",
    text: "Parcours les skins, les interfaces et les sons, écoute un mod audio avant de le prendre, et installe en un clic.",
    sensitive: "Les mods sensibles restent cachés tant que tu ne demandes pas à les voir.",
  },
  home: {
    title: "Elle vérifie avant que tu joues",
    text: "L'accueil range ce qu'il trouve par urgence : à régler tout de suite, à vérifier, ou juste pour info. Quand tout va bien, tu n'as qu'une ligne.",
  },
  fps: {
    title: "Plus beau ou plus fluide, tu choisis",
    text: "Cinq niveaux à nous, plus les configs de la communauté OptimizationLock. Chacun liste ce qu'il change avant que tu l'appliques.",
  },
  notes: [
    { name: "Partage", text: "Ta config tient dans un petit fichier .cursed. Un pote le charge et son appli télécharge les mods." },
    { name: "Profils", text: "Garde plusieurs configs, chacune avec ses mods, et change depuis la barre latérale." },
    { name: "Corbeille", text: "Tu as retiré le mauvais mod ? Il attend 7 jours avant de partir." },
  ],
  captures: "De vraies captures de l'appli, sur un jeu de test. Les mods qu'on y voit sont inventés.",
  install: {
    title: "Installer",
    early: "Quitte Deadlock Mod Manager avant le premier lancement. Cursed Apple peut reprendre ses mods. Ensuite, n'utilise pas les deux sur le même jeu.",
    win: {
      lines: [
        "L'installation se fait pour ton compte uniquement, sans droits d'administrateur.",
        "L'appli n'est pas signée, donc SmartScreen te prévient. Clique sur Informations complémentaires, puis Exécuter quand même.",
        "Cette version est compilée et testée automatiquement sous Windows, mais personne ne l'y a encore utilisée à la main. Signale ce qui cloche.",
      ],
      get: "Télécharger pour Windows", raw: "Sans l'installeur",
    },
    linux: {
      lines: [
        "L'installation se fait pour ton compte uniquement, sans root. Toute distribution x86_64 avec glibc 2.35 ou plus récente, sous X11 ou Wayland. Steam peut être natif, Flatpak ou Snap.",
        "Pour écouter les sons, il faut ffplay, mpv ou pw-play. Le sélecteur de fichiers utilise kdialog ou zenity.",
      ],
      code: linuxCode,
      get: "Télécharger pour Linux", raw: "Sans l'installeur", copy: "Copier les commandes", copied: "Copié",
    },
    factsTitle: "Ce qu'elle touche",
    facts: [
      { name: "Ce qu'elle écrit", text: "Tes mods dans game/citadel/addons, et gameinfo.gi dans game/citadel, avec une copie gardée. Les fichiers qu'elle n'a pas mis là, elle n'y touche pas." },
      { name: "À qui elle parle", text: "À GameBanana et GitHub, pour les mods et les mises à jour. Pas de compte, pas de télémétrie." },
      { name: "Mettre l'appli à jour", text: "Un clic. Le téléchargement est vérifié (SHA-256), et en cas d'échec l'ancienne version reste." },
      { name: "Tout annuler", text: "Désactive tes mods, lance Vérifier l'intégrité des fichiers du jeu dans Steam, désinstalle. Les deux dossiers de l'appli gardent tes mods tant que tu ne les supprimes pas." },
    ],
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Deadlock vient d'être mis à jour. Mes mods marchent encore ?", a: "L'appli te prévient quand ton jeu est plus récent que la dernière version vérifiée. Essaie quand même de lancer avec tes mods. Si ça marche, tant mieux. Sinon, lance le jeu avec Sans mods en attendant. L'avertissement disparaît tout seul dès que quelqu'un a vérifié la nouvelle version du jeu, sans mettre l'appli à jour." },
      { q: "Ça peut casser mon jeu ?", a: "Elle garde une copie de gameinfo.gi avant d'y toucher. Pour retrouver un jeu propre, lance Vérifier l'intégrité des fichiers du jeu dans Steam." },
      { q: "C'est officiel ?", a: "Non. C'est un projet de fan, sans lien avec Valve ni GameBanana." },
      { q: "Et sur Mac ? D'autres langues ?", a: "Windows et Linux seulement, en anglais et en français." },
    ],
  },
  door: { title: "Entre, c'est ouvert", text: "Gratuit, open source, sans compte.", phone: "On se retrouve sur ton PC, Windows ou Linux." },
  share: { send: "M'envoyer le lien", copied: "Lien copié" },
  footer: {
    github: "Code sur GitHub", releases: "Versions", license: "Licence MIT", issues: "Signaler un problème", fonts: "Licence des polices",
    unofficial: "Cursed Apple's Mods est un projet de fan non officiel. Il n'est ni affilié à Valve ou GameBanana, ni approuvé par eux. Deadlock est une marque de Valve Corporation.",
    images: "Les décors et les héros autour du texte sont faits à partir d'images officielles de Deadlock, © Valve Corporation, prises sur",
    steam: "la page Steam du jeu",
    made: "Ce site ne charge aucun pisteur.",
  },
};

/** Typography: curly apostrophes everywhere; in French a no-break space before ? ! : ; and inside « ». */
function typo<T>(v: T, lang: Lang, key = ""): T {
  if (typeof v === "string") {
    if (key === "code") return v;
    // No line break between a number and its unit ("39 MB", "7 jours").
    let s = v.replace(/'/g, "’").replace(/(\d) (?=[A-Za-zÀ-ÿ])/g, "$1\u00a0");
    if (lang === "fr") s = s.replace(/ ([?!;])/g, " $1").replace(/ :/g, " :").replace(/« /g, "« ").replace(/ »/g, " »");
    return s as T;
  }
  if (Array.isArray(v)) return v.map((x) => typo(x, lang, key)) as T;
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, typo(x, lang, k)])) as T;
  return v;
}

export const copy: Record<Lang, Copy> = { en: typo(en, "en"), fr: typo(fr, "fr") };
