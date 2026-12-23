import type { Lang } from "./shots";

export const REPO = "https://github.com/melioooooo/cursed-apple-mod";
export const RELEASES = `${REPO}/releases/latest`;
export const FILES = {
  windows: { installer: "cursed-apple-mod-setup-windows-x86_64.exe", raw: "cursed-apple-mod-windows-x86_64.exe" },
  linux: { installer: "cursed-apple-mod-installer-linux-x86_64.run", raw: "cursed-apple-mod-linux-x86_64" },
} as const;
export const dl = (file: string) => `${RELEASES}/download/${file}`;

/** The six windows of the front, in the order of public/decor/hero-*; kind colours from Kinds in ui/theme.slint. */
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
  lift: { label: string; cage: string; stops: [top: string, mods: string, flip: string, store: string, station: string, install: string, download: string] };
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
  door: { title: string; phone: string };
  share: { send: string; copied: string };
  footer: { github: string; releases: string; license: string; issues: string; fonts: string; unofficial: string; images: string; steam: string; made: string };
}

const linuxCode = `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`;

const en: Copy = {
  lang: "en",
  meta: {
    title: "Cursed Apple's Mods, a mod manager for Deadlock",
    description: "Mod manager for Deadlock on Windows and Linux. Installs mods from GameBanana. If a game update switches them off, open the app and it puts them back. About 40 MB of RAM. Free and open source, in beta.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "Features", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language", motionOff: "Your system has them turned off." },
  lift: { label: "Parts of the page", cage: "Lift", stops: ["Top", "Your mods", "On and off", "Catalogue", "Updates, FPS", "Install", "Download"] },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  hero: {
    title: "A light mod manager for Deadlock",
    lede: "It installs mods from GameBanana. If a Deadlock update switches them off, open the app and it puts them back. Free, for Windows and Linux. It uses about 40 MB of RAM with the window open, measured on Linux.",
    phone: "The app is for PC only.",
    noMac: "There is no macOS version.",
    releases: "All files on GitHub",
    early: "Fan project in beta, not affiliated with Valve.",
  },
  mods: {
    title: "Your mods, sorted by hero",
    text: "Click a hero to see the mods you have for them. Two skins on the same hero would clash, so turning one on turns the other off. You can also add a mod you found elsewhere, as a .vpk or an archive. One button updates everything that came from GameBanana.",
  },
  flip: {
    title: "Turning a mod off doesn't delete it",
    text: "The app takes it out of the game folder and keeps the file. Below, each window is a mod: click to turn it off or back on.",
    legend: "Six mods to switch on and off", count: "mods on",
  },
  store: {
    title: "The GameBanana catalogue",
    text: "Skins, HUDs, sounds, maps: you search and install from the app, no zip to unpack. Sound mods have a play button, so you can hear them first.",
    sensitive: "Mods GameBanana marks as adult are blurred. You can change that in Settings.",
  },
  home: {
    title: "When Deadlock updates",
    text: "A game update rewrites gameinfo.gi, the file that tells Deadlock to load mods, and they all stop working. The app puts its lines back when you open it. Home also lists damaged mods and mods that overwrite each other, and Repair fixes what it can.",
  },
  fps: {
    title: "FPS settings",
    text: "Five levels. The first keeps the game's look and lowers input lag; the last one, Potato, turns off everything it can and it shows. The OptimizationLock configs by Sqooky, Eskay, Piggy and Kaizu are there too. You see the full list of changes before applying.",
  },
  notes: [
    { name: "Share", text: "Save your setup as a .cursed file and send it. When a friend loads it, their app downloads the same mods from GameBanana." },
    { name: "Profiles", text: "One list of mods for playing with friends, another for streaming, or whatever you need. You switch in the sidebar." },
    { name: "Trash", text: "Removed mods can be restored for 7 days." },
    { name: "My games", text: "Open a match's details in Deadlock and the app keeps your stats from it: score, souls over time, purchases. It reads Steam's cache, never the game's memory." },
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
    factsTitle: "Files and network",
    facts: [
      { name: "In the game folder", text: "Your mods in game/citadel/addons, and gameinfo.gi in game/citadel, with a copy kept. Files it did not put there are left alone." },
      { name: "Online", text: "GameBanana for mods, GitHub for updates, Steam for Deadlock news. If you turn it on, deadlock-api.com for your past games: the app sends it your Steam account number. Nothing to sign up for, no telemetry." },
      { name: "App updates", text: "One click. The download is checked (SHA-256), and if anything fails the old version stays." },
      { name: "Going back to the plain game", text: "Turn your mods off, run Verify integrity of game files in Steam, uninstall. The app's two folders keep your mods until you delete them." },
    ],
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Deadlock just got an update. Will my mods still work?", a: "The app warns you when your game is newer than the last build someone checked. Try your mods anyway. If the game crashes, use No mods until they are fixed. The warning goes away on its own once someone has checked the new game build, no app update needed." },
      { q: "Can it break my game?", a: "The only game file it edits is gameinfo.gi, and it keeps a copy. If something goes wrong, Verify integrity of game files in Steam puts the original back." },
      { q: "What languages is it in?", a: "English and French." },
    ],
  },
  door: { title: "Cursed Apple's Mods", phone: "Open this page on your PC to download the app." },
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
    title: "Cursed Apple's Mods, gestionnaire de mods pour Deadlock",
    description: "Gestionnaire de mods pour Deadlock, sous Windows et Linux. Il installe les mods depuis GameBanana. Si une mise à jour du jeu les coupe, ouvre l'appli et elle les remet. Environ 40 Mo de RAM. Gratuit et open source, en bêta.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Fonctions", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue", motionOff: "Ton système les a coupées." },
  lift: { label: "Parties de la page", cage: "Ascenseur", stops: ["En haut", "Tes mods", "Activer, couper", "Catalogue", "Mises à jour, FPS", "Installer", "Télécharger"] },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  hero: {
    title: "Un gestionnaire de mods léger pour Deadlock",
    lede: "Il installe les mods depuis GameBanana. Si une mise à jour de Deadlock les coupe, ouvre l'appli et elle les remet. Gratuit, sous Windows et Linux. Il prend environ 40 Mo de RAM fenêtre ouverte, mesurés sous Linux.",
    phone: "L'appli marche seulement sur PC.",
    noMac: "Il n'y a pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "Projet de fan en bêta, sans lien avec Valve.",
  },
  mods: {
    title: "Tes mods, rangés par héros",
    text: "Clique sur un héros pour voir les mods que tu as pour lui. Deux skins sur le même héros se marcheraient dessus : en activer un coupe l'autre. Tu peux aussi ajouter un mod trouvé ailleurs, en .vpk ou en archive. Un seul bouton met à jour tous ceux qui viennent de GameBanana.",
  },
  flip: {
    title: "Désactiver un mod ne l'efface pas",
    text: "L'appli le sort du dossier du jeu et garde le fichier. Ci-dessous, chaque fenêtre est un mod : clique pour l'éteindre ou la rallumer.",
    legend: "Six mods à activer ou désactiver", count: "mods activés",
  },
  store: {
    title: "Le catalogue GameBanana",
    text: "Skins, HUD, sons, cartes : tu cherches et tu installes depuis l'appli, sans zip à décompresser. Les mods audio ont un bouton d'écoute, pratique avant d'installer un pack de voix.",
    sensitive: "Les mods classés adultes sur GameBanana sont floutés. Ça se change dans les réglages.",
  },
  home: {
    title: "Quand Deadlock se met à jour",
    text: "Une mise à jour du jeu réécrit gameinfo.gi, le fichier qui dit à Deadlock de charger les mods. Du coup, plus aucun ne se charge. L'appli y remet ses lignes quand tu l'ouvres. L'accueil signale aussi les mods abîmés et ceux qui s'écrasent entre eux, et Réparer corrige ce qui peut l'être.",
  },
  fps: {
    title: "Les réglages FPS",
    text: "Cinq niveaux. Le premier garde l'image d'origine et réduit la latence ; le dernier, Patate, coupe tout ce qui peut l'être, et ça se voit. Il y a aussi les configs OptimizationLock de Sqooky, Eskay, Piggy et Kaizu. Tu vois la liste complète des changements avant de les appliquer.",
  },
  notes: [
    { name: "Partage", text: "Tu enregistres ta config dans un fichier .cursed et tu l'envoies. Quand un pote le charge, son appli télécharge les mêmes mods sur GameBanana." },
    { name: "Profils", text: "Une liste de mods pour jouer entre potes, une autre pour streamer, ou ce que tu veux. Tu changes de profil dans la barre latérale." },
    { name: "Corbeille", text: "Un mod supprimé peut être restauré pendant 7 jours." },
    { name: "Mes games", text: "Ouvre les détails d'un match dans Deadlock et l'appli garde tes stats : score, âmes au fil de la partie, achats. Elle lit le cache de Steam, jamais la mémoire du jeu." },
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
    factsTitle: "Fichiers et réseau",
    facts: [
      { name: "Dans le dossier du jeu", text: "Tes mods dans game/citadel/addons, et gameinfo.gi dans game/citadel, dont elle garde une copie. Elle ne touche pas aux fichiers qui ne viennent pas d'elle." },
      { name: "En ligne", text: "GameBanana pour les mods, GitHub pour les mises à jour, Steam pour les annonces de Deadlock. Si tu l'actives, deadlock-api.com pour tes games passées : l'appli lui envoie ton numéro de compte Steam. Pas d'inscription, pas de télémétrie." },
      { name: "Mises à jour de l'appli", text: "Un clic. Le téléchargement est vérifié (SHA-256), et en cas d'échec l'ancienne version reste." },
      { name: "Revenir au jeu d'origine", text: "Désactive tes mods, lance Vérifier l'intégrité des fichiers du jeu dans Steam, désinstalle. Les deux dossiers de l'appli gardent tes mods tant que tu ne les supprimes pas." },
    ],
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Deadlock vient d'être mis à jour. Mes mods marchent encore ?", a: "L'appli te prévient quand ton jeu est plus récent que la dernière version vérifiée. Essaie quand même avec tes mods. Si le jeu plante, lance-le avec Sans mods en attendant qu'ils soient corrigés. L'avertissement disparaît tout seul dès que quelqu'un a vérifié la nouvelle version du jeu, sans mettre l'appli à jour." },
      { q: "Ça peut casser mon jeu ?", a: "Le seul fichier du jeu qu'elle modifie, c'est gameinfo.gi, et elle en garde une copie. En cas de souci, Vérifier l'intégrité des fichiers du jeu dans Steam remet l'original." },
      { q: "Elle est en quelles langues ?", a: "En français et en anglais." },
    ],
  },
  door: { title: "Cursed Apple's Mods", phone: "Ouvre cette page sur ton PC pour télécharger l'appli." },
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
