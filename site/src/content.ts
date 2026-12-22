import type { Lang } from "./shots";

export const REPO = "https://github.com/melioooooo/cursed-apple-mod";
export const RELEASES = `${REPO}/releases/latest`;
export const FILES = {
  windows: { installer: "cursed-apple-mod-setup-windows-x86_64.exe", raw: "cursed-apple-mod-windows-x86_64.exe" },
  linux: { installer: "cursed-apple-mod-installer-linux-x86_64.run", raw: "cursed-apple-mod-linux-x86_64" },
} as const;
export const dl = (file: string) => `${RELEASES}/download/${file}`;

/** Mod kinds and their colours, from Kinds in ui/theme.slint. */
export const KINDS = [
  { id: "skin", color: "#f29a2e", name: { en: "Skins", fr: "Skins" } },
  { id: "audio", color: "#7bd84a", name: { en: "Audio", fr: "Audio" } },
  { id: "ui", color: "#c43ad8", name: { en: "Interface", fr: "Interface" } },
  { id: "qol", color: "#60cde3", name: { en: "Comfort", fr: "Confort" } },
  { id: "model", color: "#ff6f91", name: { en: "Models", fr: "Modèles" } },
  { id: "map", color: "#8f9bff", name: { en: "Maps", fr: "Cartes" } },
  { id: "other", color: "#cdbb98", name: { en: "Others", fr: "Autres" } },
] as const;

interface Item { name: string; text: string }

export interface Copy {
  lang: Lang;
  meta: { title: string; description: string };
  skip: string;
  nav: { download: string; features: string; install: string; faq: string; label: string; langLabel: string };
  dlWindows: string; dlLinux: string;
  hero: { title: string; lede: string; phone: string; noMac: string; releases: string; early: string; issues: string; fan: string };
  mods: { title: string; text: string; update: string };
  home: { title: string; text: string; list: string[] };
  store: { title: string; text: string; sensitive: string; drawing: string; show: string; sample: string[] };
  fps: { title: string; text: string; when: string };
  more: Item[];
  captures: string;
  install: {
    title: string; early: string;
    win: { lines: string[]; get: string; raw: string };
    linux: { lines: string[]; code: string; get: string; raw: string; copy: string; copied: string };
    link: string;
  };
  touches: { title: string; lede: string; items: Item[]; undoName: string; undo: string };
  faq: { title: string; items: { q: string; a: string }[] };
  footer: { github: string; releases: string; license: string; issues: string; fonts: string; unofficial: string; made: string };
}

const linuxCode = `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`;

const en: Copy = {
  lang: "en",
  meta: {
    title: "Cursed Apple's Mods: a light mod manager for Deadlock",
    description: "A native mod manager for Deadlock on Windows and Linux. About 39 MB of RAM, one-click installs from GameBanana, FPS levels, setups you can send to a friend. Free, MIT, no account. Early version.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "Features", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language" },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  hero: {
    title: "A light mod manager for Deadlock",
    lede: "A native app for Windows and Linux. With its window open it takes about 39 MB of RAM, measured on Linux. Free, open source, no account.",
    phone: "This is a PC app. Open this page on your Windows or Linux computer to download it.",
    noMac: "There is no macOS version.",
    releases: "All files on GitHub",
    early: "Early version. Something breaks?",
    issues: "Open an issue",
    fan: "Fan project, not affiliated with Valve.",
  },
  mods: {
    title: "Pick a hero, flip a switch",
    text: "My mods shows what each hero is wearing. One switch per mod, one skin per hero, and a search field when the list gets long. You can also add a .vpk or an archive from your disk.",
    update: "Updates install with one button. You can check all your mods, or only the one you have open.",
  },
  home: {
    title: "It checks before you play",
    text: "Home sorts what it finds by urgency, so you know whether to fix it now or play first. When nothing is wrong, you get one line.",
    list: ["To fix before playing", "Worth a look", "Good to know"],
  },
  store: {
    title: "GameBanana mods, inside the app",
    text: "Browse skins, interfaces and sounds, listen to a sound mod before you take it, and install in one click.",
    sensitive: "Sensitive mods are blurred until you choose to see them. You can turn that off in Settings.",
    drawing: "A drawing of the Store with made-up mods: seven coloured tabs, one per kind of mod, and four cards. The last one is blurred, with a Show anyway button.",
    show: "Show anyway",
    sample: ["Rainy Night Coat", "Old Radio Voices", "Compact Shop"],
  },
  fps: {
    title: "Prettier or smoother, you choose",
    text: "Five levels of ours, plus community configs from OptimizationLock. Each one lists what it changes before you apply it.",
    when: "They go into the game's own config file, and the app keeps a copy of it.",
  },
  more: [
    { name: "Share", text: "Your setup fits in a small .cursed file. A friend loads it, their app downloads the mods, and it lands as a new profile next to theirs. Mods from your own disk are not included." },
    { name: "Profiles", text: "Keep several setups, each with its own mods and order, and switch from the sidebar when Deadlock is closed." },
    { name: "Trash", text: "A mod you remove stays 7 days. Undo right away, or restore it later from My mods." },
    { name: "App updates", text: "One click downloads the new version, checks its SHA-256 and restarts. If anything fails, the old version stays." },
  ],
  captures: "The pictures are real captures of the app on a test game. The mods in them are made up.",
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
    link: "Both installers register cursed-apple-mod: links, so a 1-click link from GameBanana opens the mod in the app and installs it.",
  },
  touches: {
    title: "What it touches",
    lede: "No account, no telemetry. The app only talks to GameBanana and GitHub: for mods, for its own updates, and to know which Deadlock build was last checked.",
    items: [
      { name: "Your mods", text: "game/citadel/addons/pakNN_dir.vpk. Files the app did not place there are left alone." },
      { name: "The game's config", text: "game/citadel/gameinfo.gi, for mod loading and your FPS settings. A copy is kept as gameinfo.gi.cursed-backup." },
      { name: "Its own folders", text: "One for data and one for cache, in your user account." },
    ],
    undoName: "To undo everything",
    undo: "Turn your mods off in the app, run Verify integrity of game files in Steam, then uninstall. Your mods and settings are kept: delete the app's two folders if you want them gone too.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Is it official?", a: "No. It is a fan project, not affiliated with Valve or GameBanana." },
      { q: "Deadlock just got an update. Will my mods still work?", a: "The app warns you when your game is newer than the last build someone checked. Try a launch with your mods anyway. If it works, play on. If it doesn't, start the game with No mods and wait for the next version of the app." },
      { q: "Can it break my game?", a: "It only writes the files listed above and keeps a copy of gameinfo.gi. If you want a clean game, Verify integrity of game files in Steam restores it." },
      { q: "I use Deadlock Mod Manager. Can I switch?", a: "Yes. Quit it before the first launch and Cursed Apple can take over its mods. After that, don't use both on the same game." },
      { q: "Is there a Mac version?", a: "No, Windows and Linux only." },
      { q: "Which languages does it speak?", a: "English and French." },
    ],
  },
  footer: {
    github: "Source on GitHub", releases: "Releases", license: "MIT licence", issues: "Report a problem", fonts: "Font licence",
    unofficial: "Cursed Apple's Mods is an unofficial fan project. It is not affiliated with or endorsed by Valve or GameBanana. Deadlock is a trademark of Valve Corporation.",
    made: "This site loads no trackers.",
  },
};

const fr: Copy = {
  lang: "fr",
  meta: {
    title: "Cursed Apple's Mods : un gestionnaire de mods léger pour Deadlock",
    description: "Un gestionnaire de mods natif pour Deadlock, sur Windows et Linux. Environ 39 Mo de RAM, installation en un clic depuis GameBanana, niveaux FPS, configs à envoyer à tes potes. Gratuit, MIT, sans compte. Encore jeune.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Fonctions", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue" },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  hero: {
    title: "Un gestionnaire de mods léger pour Deadlock",
    lede: "Une appli native pour Windows et Linux. Fenêtre ouverte, elle prend environ 39 Mo de RAM, mesurés sous Linux. Gratuite, open source, sans compte.",
    phone: "C'est une appli de PC. Ouvre cette page sur ton ordinateur Windows ou Linux pour la télécharger.",
    noMac: "Il n'y a pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "L'appli est encore jeune. Un truc casse ?",
    issues: "Ouvre une issue",
    fan: "Projet de fan, sans lien avec Valve.",
  },
  mods: {
    title: "Choisis un héros, active un mod",
    text: "Mes mods te montre ce que porte chaque héros. Un interrupteur par mod, un skin par héros, et une recherche quand la liste s'allonge. Tu peux aussi ajouter un .vpk ou une archive depuis ton disque.",
    update: "Les mises à jour s'installent avec un seul bouton. Tu peux vérifier tous tes mods, ou juste celui que tu regardes.",
  },
  home: {
    title: "Elle vérifie avant que tu joues",
    text: "L'accueil range ce qu'il trouve par urgence : tu sais s'il faut régler ça tout de suite ou si tu peux jouer d'abord. Quand tout va bien, tu n'as qu'une ligne.",
    list: ["À régler avant de jouer", "À vérifier", "Pour info"],
  },
  store: {
    title: "Les mods de GameBanana, dans l'appli",
    text: "Parcours les skins, les interfaces et les sons, écoute un mod audio avant de le prendre, et installe en un clic.",
    sensitive: "Les mods sensibles restent floutés tant que tu ne demandes pas à les voir. Ça se coupe dans les réglages.",
    drawing: "Un dessin de la Boutique avec des mods inventés : sept onglets de couleur, un par type de mod, et quatre cartes. La dernière est floutée, avec un bouton Afficher quand même.",
    show: "Afficher quand même",
    sample: ["Rainy Night Coat", "Old Radio Voices", "Compact Shop"],
  },
  fps: {
    title: "Plus beau ou plus fluide, tu choisis",
    text: "Cinq niveaux à nous, plus les configs de la communauté OptimizationLock. Chacun liste ce qu'il change avant que tu l'appliques.",
    when: "Tout s'écrit dans le fichier de config du jeu, et l'appli en garde une copie.",
  },
  more: [
    { name: "Partage", text: "Ta config tient dans un petit fichier .cursed. Un pote le charge, son appli télécharge les mods, et ça devient un nouveau profil à côté des siens. Les mods de ton disque n'y sont pas." },
    { name: "Profils", text: "Garde plusieurs configs, chacune avec ses mods et leur ordre, et change depuis la barre latérale quand Deadlock est fermé." },
    { name: "Corbeille", text: "Un mod retiré y reste 7 jours. Annule tout de suite, ou restaure-le plus tard depuis Mes mods." },
    { name: "Mises à jour de l'appli", text: "Un clic télécharge la nouvelle version, vérifie son empreinte SHA-256 et relance l'appli. En cas d'échec, l'ancienne reste." },
  ],
  captures: "Les images sont de vraies captures de l'appli, sur un jeu de test. Les mods qu'on y voit sont inventés.",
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
    link: "Les deux installeurs enregistrent les liens cursed-apple-mod: pour qu'un lien 1-clic de GameBanana ouvre le mod dans l'appli et l'installe.",
  },
  touches: {
    title: "Ce qu'elle touche",
    lede: "Pas de compte, pas de télémétrie. L'appli ne parle qu'à GameBanana et GitHub : pour les mods, pour ses propres mises à jour, et pour savoir quelle version de Deadlock a été vérifiée en dernier.",
    items: [
      { name: "Tes mods", text: "game/citadel/addons/pakNN_dir.vpk. Les fichiers que l'appli n'a pas mis là, elle n'y touche pas." },
      { name: "La config du jeu", text: "game/citadel/gameinfo.gi, pour charger les mods et appliquer tes réglages FPS. Une copie est gardée sous le nom gameinfo.gi.cursed-backup." },
      { name: "Ses propres dossiers", text: "Un pour les données et un pour le cache, dans ton compte utilisateur." },
    ],
    undoName: "Pour tout annuler",
    undo: "Désactive tes mods dans l'appli, lance Vérifier l'intégrité des fichiers du jeu dans Steam, puis désinstalle. Tes mods et tes réglages sont conservés : supprime les deux dossiers de l'appli si tu veux les effacer aussi.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "C'est officiel ?", a: "Non. C'est un projet de fan, sans lien avec Valve ni GameBanana." },
      { q: "Deadlock vient d'être mis à jour. Mes mods marchent encore ?", a: "L'appli te prévient quand ton jeu est plus récent que la dernière version vérifiée. Essaie quand même de lancer avec tes mods. Si ça marche, tant mieux. Sinon, lance le jeu avec Sans mods et attends la prochaine version de l'appli." },
      { q: "Ça peut casser mon jeu ?", a: "Elle n'écrit que les fichiers listés plus haut et garde une copie de gameinfo.gi. Pour retrouver un jeu propre, lance Vérifier l'intégrité des fichiers du jeu dans Steam." },
      { q: "J'utilise Deadlock Mod Manager. Je peux changer ?", a: "Oui. Quitte-le avant le premier lancement et Cursed Apple peut reprendre ses mods. Ensuite, n'utilise pas les deux sur le même jeu." },
      { q: "Il y a une version Mac ?", a: "Non, Windows et Linux seulement." },
      { q: "Elle parle quelles langues ?", a: "Anglais et français." },
    ],
  },
  footer: {
    github: "Code sur GitHub", releases: "Versions", license: "Licence MIT", issues: "Signaler un problème", fonts: "Licence des polices",
    unofficial: "Cursed Apple's Mods est un projet de fan non officiel. Il n'est ni affilié à Valve ou GameBanana, ni approuvé par eux. Deadlock est une marque de Valve Corporation.",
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
