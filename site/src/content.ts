import type { Lang, ShotId } from "./shots";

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

export interface Note { label: string; value: string; sub: string }
export interface Step { id: string; name: string; title: string; text: string; shot?: ShotId; notes?: Note[] }
export interface Feature { name: string; text: string; extra?: string }

export interface Copy {
  lang: Lang;
  meta: { title: string; description: string };
  skip: string;
  nav: { download: string; features: string; how: string; install: string; faq: string; label: string; langLabel: string };
  dlWindows: string; dlLinux: string;
  hero: { title: string; lede: string; suggested: string; phone: string; noMac: string; releases: string; early: string; caption: string };
  sample: string;
  features: {
    title: string;
    home: Feature; mods: Feature & { kinds: string }; store: Feature & { kindsNote: string; oneClick: string };
    fps: Feature & { levels: string[] }; share: Feature; profiles: Feature; trash: Feature;
    captions: { loadout: string; list: string; fps: string; share: string };
  };
  how: { title: string; lede: string; label: string; prev: string; next: string; stepOf: (n: number, t: number) => string; steps: Step[] };
  install: {
    title: string; early: string;
    win: { name: string; lines: string[]; get: string; raw: string };
    linux: { name: string; lines: string[]; code: string; get: string; raw: string; copy: string; copied: string; codeLabel: string };
    link: string;
  };
  touches: { title: string; lede: string; items: { name: string; text: string }[]; undoName: string; undo: string };
  faq: { title: string; items: { q: string; a: string }[] };
  footer: { github: string; releases: string; license: string; issues: string; fonts: string; unofficial: string; made: string };
}

const linuxCode = `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`;

const en: Copy = {
  lang: "en",
  meta: {
    title: "Cursed Apple's Mods: a light mod manager for Deadlock",
    description: "A native mod manager for Deadlock on Windows and Linux. One-click installs from GameBanana, FPS levels, shareable setups. Free, MIT, no account. Early version.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "What it does", how: "How it works", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language" },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  hero: {
    title: "Deadlock mods, without the weight",
    lede: "A native mod manager for Windows and Linux, with no embedded browser. Free, MIT licence, no account.",
    suggested: "Suggested for your system.",
    phone: "This is a PC app. Open this page on your Windows or Linux computer to download it.",
    noMac: "There is no macOS version.",
    releases: "All files on GitHub",
    early: "Early version. If something snags, tell us.",
    caption: "My mods: pick a hero, switch each mod on or off.",
  },
  sample: "Sample data: a test game and made-up mods.",
  features: {
    title: "What it does",
    home: {
      name: "Home",
      text: "Are you ready to play? Home answers first. It checks your mods, repairs what broke and starts the game. Your loadout sits right under it, one card for each mod that is on.",
      extra: "Repair never deletes your files.",
    },
    mods: {
      name: "My mods",
      text: "Pick a hero, see that hero's mods. Large cards, a search field, one switch per mod and one skin per hero. Update a mod with one button, or add a .vpk or an archive from your disk.",
      kinds: "Seven kinds of mod, each with its own colour.",
    },
    store: {
      name: "Store",
      text: "Browse GameBanana skins, interfaces and sounds, listen to a preview, install in one click.",
      kindsNote: "Filter by kind, with the same colours everywhere.",
      oneClick: "Press 1-click on a GameBanana page: the app opens the mod and installs that file, in the window you already have open.",
    },
    fps: {
      name: "FPS",
      text: "Prettier or smoother? Six steps from Off to Potato: five levels of our own, plus community configs from OptimizationLock on GameBanana. Each one is explained before you apply it, and active from the next launch.",
      levels: ["Off", "Pretty", "Balanced", "Light", "Competitive", "Potato"],
    },
    share: {
      name: "Share",
      text: "Save your setup and FPS setting to a small .cursed file. Send it to a friend: their app downloads the mods and adds your setup as a new profile. Mods from your own PC stay on your disk and are not included.",
    },
    profiles: { name: "Profiles", text: "Keep several setups: the mods that are on, and their order. Switch from the sidebar; it is refused while Deadlock is running." },
    trash: { name: "Trash", text: "A removed mod waits 7 days in the trash. Undo right after, or restore it from My mods." },
    captions: {
      loadout: "Your loadout: the mods that are on.",
      list: "Counts per kind, filters, one switch per mod.",
      fps: "The FPS page, and the question asked on first launch.",
      share: "Send your setup, or load a friend's.",
    },
  },
  how: {
    title: "How it works",
    lede: "From the installer to the game, in five steps.",
    label: "Steps",
    prev: "Previous step",
    next: "Next step",
    stepOf: (n, t) => `Step ${n} of ${t}`,
    steps: [
      {
        id: "install", name: "Install", title: "Run the installer",
        text: "It installs for your user only, with no admin rights. Quit Deadlock Mod Manager first.",
        notes: [
          { label: "Windows", value: FILES.windows.installer, sub: "Double-click it. Adds a Start Menu entry." },
          { label: "Linux", value: `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`, sub: "Adds a menu entry and the app in ~/.local/bin." },
        ],
      },
      {
        id: "first", name: "Open it once", title: "Open it once",
        text: "The app asks Steam where Deadlock is. If Steam does not say, you pick the folder that has the game folder inside. A short welcome follows; its last question is whether you want the game prettier or smoother.",
        shot: "first",
      },
      { id: "pick", name: "Pick a hero", title: "Pick a hero", text: "Open My mods and click a hero. A coloured mark shows each kind of mod a hero has, and its mods are listed on the right.", shot: "pick" },
      { id: "switch", name: "Switch it on", title: "Switch it on", text: "Each mod has its own switch. Blue is on. Add more from the Store or from your PC whenever you like.", shot: "switch" },
      { id: "play", name: "Play", title: "Play", text: "Press Play in the sidebar to start Deadlock with your mods. The button under it starts the game without them.", shot: "play" },
    ],
  },
  install: {
    title: "Install",
    early: "Early version. Quit Deadlock Mod Manager before the first launch. This app can take over its mods; after that, do not use both on the same game.",
    win: {
      name: "Windows",
      lines: [
        "Installs for your user only, no admin rights. Adds Start Menu and optional desktop shortcuts, and appears in Settings, Apps for uninstalling. Your mods and settings are kept if you uninstall or update.",
        "The app is not signed, so SmartScreen warns you. Click More info, then Run anyway.",
        "This version has been built and tested automatically on Windows, but nobody has used it there yet. Tell us what looks wrong.",
      ],
      get: "Download the installer", raw: "Raw binary",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installs for your user only, no root: the app, a menu entry, the icon and an uninstaller, cursed-apple-mod-uninstall. Runs on any x86_64 distribution with glibc 2.35 or newer, on X11 or Wayland. Steam can be native, Flatpak or Snap.",
        "Sound previews need ffplay, mpv or pw-play. The file picker uses kdialog or zenity.",
      ],
      code: linuxCode,
      get: "Download the installer", raw: "Raw binary", copy: "Copy the commands", copied: "Commands copied", codeLabel: "Commands to run after downloading",
    },
    link: "Both also register the cursed-apple-mod: link, so GameBanana's 1-click button can open the app.",
  },
  touches: {
    title: "What it touches",
    lede: "No account, no telemetry. It only talks to GameBanana, and to GitHub: once per launch to see whether a newer version is out, to read release notes after an update, and to download an update when you ask.",
    items: [
      { name: "Your mods", text: "game/citadel/addons/pakNN_dir.vpk. Files the app did not place are left alone." },
      { name: "Game configuration", text: "game/citadel/gameinfo.gi, for mod loading and your FPS settings. A copy is kept as gameinfo.gi.cursed-backup." },
      { name: "Its own data", text: "A data folder and a cache folder for your user. Removed mods wait in a trash folder there for 7 days. A log of what it did stays under about 1 MB." },
    ],
    undoName: "Undo everything",
    undo: "Disable your mods in the app. In Steam, use Verify integrity of game files to get a clean gameinfo.gi. Then uninstall the app. Uninstalling keeps your mods and settings: delete its two folders yourself to remove them too.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Is it free?", a: "Yes. It is free and MIT licensed. The source is on GitHub." },
      { q: "Is it official?", a: "No. It is an unofficial fan project, not affiliated with Valve or GameBanana." },
      { q: "I use Deadlock Mod Manager. Can I switch?", a: "Yes. Quit Deadlock Mod Manager before the first launch: the app can take over its mods. After that, do not use both on the same game." },
      { q: "Can it break my game?", a: "It only writes the files listed under What it touches, and keeps a backup of gameinfo.gi. Repair never deletes your files. For a clean slate, Steam's Verify integrity of game files restores gameinfo.gi." },
      { q: "What happens after a Deadlock update?", a: "The app compares your game build with the last build someone checked, and warns you if yours is newer." },
      { q: "How does 1-click install work?", a: "The app registers the cursed-apple-mod: link on its first launch. A GameBanana 1-click link opens the mod in the Store and installs that file." },
      { q: "Is there a Mac version?", a: "No. Windows and Linux only." },
      { q: "Which languages?", a: "English and French." },
    ],
  },
  footer: {
    github: "Source on GitHub", releases: "Releases", license: "MIT licence", issues: "Report a problem", fonts: "Font licences",
    unofficial: "Cursed Apple's Mods is an unofficial fan project. It is not affiliated with or endorsed by Valve or GameBanana. Deadlock is a trademark of Valve Corporation.",
    made: "Free, no ads, no tracking.",
  },
};

const fr: Copy = {
  lang: "fr",
  meta: {
    title: "Cursed Apple's Mods : un gestionnaire de mods léger pour Deadlock",
    description: "Un gestionnaire de mods natif pour Deadlock, sur Windows et Linux. Installation en un clic depuis GameBanana, niveaux de FPS, configs à partager. Gratuit, MIT, sans compte. Version précoce.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Ce qu'elle fait", how: "Comment ça marche", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue" },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  hero: {
    title: "Tes mods Deadlock, sans lourdeur",
    lede: "Un gestionnaire de mods natif pour Windows et Linux, sans navigateur embarqué. Gratuit, licence MIT, sans compte.",
    suggested: "Conseillé pour ton système.",
    phone: "C'est une appli de PC. Ouvre cette page sur ton ordinateur Windows ou Linux pour la télécharger.",
    noMac: "Il n'y a pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "Version précoce. Si ça coince, dis-le-nous.",
    caption: "Mes mods : choisis un héros, active ou coupe chaque mod.",
  },
  sample: "Données d'exemple : un jeu de test et des mods inventés.",
  features: {
    title: "Ce qu'elle fait",
    home: {
      name: "Accueil",
      text: "Prêt à jouer ? L'accueil répond en premier. Il vérifie tes mods, répare ce qui a cassé et lance le jeu. Ton loadout est juste dessous, une carte par mod activé.",
      extra: "Réparer ne supprime jamais tes fichiers.",
    },
    mods: {
      name: "Mes mods",
      text: "Choisis un héros, vois ses mods. De grandes cartes, une recherche, un interrupteur par mod et un skin par héros. Mets un mod à jour d'un bouton, ou ajoute un .vpk ou une archive depuis ton disque.",
      kinds: "Sept types de mods, chacun sa couleur.",
    },
    store: {
      name: "Boutique",
      text: "Parcours les skins, interfaces et sons de GameBanana, écoute un aperçu, installe en un clic.",
      kindsNote: "Filtre par type, avec les mêmes couleurs partout.",
      oneClick: "Appuie sur 1-clic sur une page GameBanana : l'appli ouvre le mod et installe ce fichier, dans la fenêtre déjà ouverte.",
    },
    fps: {
      name: "FPS",
      text: "Plus beau ou plus fluide ? Six crans, de Désactivé à Patate : cinq niveaux à nous, et des configs de la communauté (OptimizationLock, sur GameBanana). Chacun est expliqué avant de l'appliquer, et actif au prochain lancement.",
      levels: ["Désactivé", "Joli", "Équilibré", "Léger", "Compétitif", "Patate"],
    },
    share: {
      name: "Partage",
      text: "Enregistre ta config et ton réglage FPS dans un petit fichier .cursed. Envoie-le à un pote : son appli télécharge les mods et ajoute ta config comme nouveau profil. Les mods de ton PC restent sur ton disque et ne sont pas inclus.",
    },
    profiles: { name: "Profils", text: "Garde plusieurs configs : les mods activés et leur ordre. Change depuis la barre latérale ; c'est refusé tant que Deadlock tourne." },
    trash: { name: "Corbeille", text: "Un mod retiré attend 7 jours à la corbeille. Annule juste après, ou remets-le depuis Mes mods." },
    captions: {
      loadout: "Ton loadout : les mods activés.",
      list: "Le compte par type, les filtres, un interrupteur par mod.",
      fps: "La page FPS, et la question posée au premier lancement.",
      share: "Envoie ta config, ou charge celle d'un pote.",
    },
  },
  how: {
    title: "Comment ça marche",
    lede: "De l'installeur au jeu, en cinq étapes.",
    label: "Étapes",
    prev: "Étape précédente",
    next: "Étape suivante",
    stepOf: (n, t) => `Étape ${n} sur ${t}`,
    steps: [
      {
        id: "install", name: "Installer", title: "Lance l'installeur",
        text: "Il installe pour ton utilisateur seulement, sans droits d'administrateur. Ferme d'abord Deadlock Mod Manager.",
        notes: [
          { label: "Windows", value: FILES.windows.installer, sub: "Double-clique dessus. Ajoute une entrée au menu Démarrer." },
          { label: "Linux", value: `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`, sub: "Ajoute une entrée de menu et l'appli dans ~/.local/bin." },
        ],
      },
      {
        id: "first", name: "Ouvre-la une fois", title: "Ouvre-la une fois",
        text: "L'appli demande à Steam où est Deadlock. Si Steam ne le dit pas, tu choisis le dossier qui contient le dossier game. Une courte bienvenue suit ; sa dernière question : le jeu plus beau ou plus fluide ?",
        shot: "first",
      },
      { id: "pick", name: "Choisis un héros", title: "Choisis un héros", text: "Ouvre Mes mods et clique sur un héros. Une marque de couleur montre chaque type de mod qu'il a, et ses mods sont listés à droite.", shot: "pick" },
      { id: "switch", name: "Active-le", title: "Active-le", text: "Chaque mod a son interrupteur. Bleu, c'est activé. Ajoutes-en depuis la Boutique ou depuis ton PC quand tu veux.", shot: "switch" },
      { id: "play", name: "Joue", title: "Joue", text: "Appuie sur Jouer dans la barre latérale pour lancer Deadlock avec tes mods. Le bouton dessous le lance sans eux.", shot: "play" },
    ],
  },
  install: {
    title: "Installer",
    early: "Version précoce. Ferme Deadlock Mod Manager avant le premier lancement. Cette appli peut reprendre ses mods ; ensuite, ne les utilise pas tous les deux sur le même jeu.",
    win: {
      name: "Windows",
      lines: [
        "Installe pour ton utilisateur seulement, sans droits d'administrateur. Ajoute le menu Démarrer et des raccourcis bureau en option, et apparaît dans Paramètres, Applications pour la désinstaller. Tes mods et réglages sont gardés si tu désinstalles ou mets à jour.",
        "L'appli n'est pas signée, donc SmartScreen te prévient. Clique sur Informations complémentaires, puis Exécuter quand même.",
        "Cette version a été construite et testée automatiquement sur Windows, mais personne ne s'en est encore servi là-bas. Dis-nous ce qui cloche.",
      ],
      get: "Télécharger l'installeur", raw: "Binaire seul",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installe pour ton utilisateur seulement, sans root : l'appli, une entrée de menu, l'icône et un désinstalleur, cursed-apple-mod-uninstall. Fonctionne sur toute distribution x86_64 avec glibc 2.35 ou plus récente, en X11 ou Wayland. Steam peut être natif, Flatpak ou Snap.",
        "Écouter les sons demande ffplay, mpv ou pw-play. Le sélecteur de fichiers utilise kdialog ou zenity.",
      ],
      code: linuxCode,
      get: "Télécharger l'installeur", raw: "Binaire seul", copy: "Copier les commandes", copied: "Commandes copiées", codeLabel: "Commandes à lancer après le téléchargement",
    },
    link: "Les deux enregistrent aussi le lien cursed-apple-mod:, pour que le bouton 1-clic de GameBanana ouvre l'appli.",
  },
  touches: {
    title: "Ce qu'elle touche",
    lede: "Pas de compte, pas de télémétrie. Elle ne parle qu'à GameBanana, et à GitHub : une fois par lancement pour voir si une version plus récente existe, pour lire les notes après une mise à jour, et pour télécharger une mise à jour quand tu le demandes.",
    items: [
      { name: "Tes mods", text: "game/citadel/addons/pakNN_dir.vpk. Les fichiers que l'appli n'a pas posés sont laissés tranquilles." },
      { name: "La config du jeu", text: "game/citadel/gameinfo.gi, pour le chargement des mods et tes réglages FPS. Une copie est gardée sous le nom gameinfo.gi.cursed-backup." },
      { name: "Ses propres données", text: "Un dossier de données et un dossier de cache pour ton utilisateur. Les mods retirés y attendent 7 jours dans une corbeille. Un journal de ce qu'elle a fait reste sous 1 Mo environ." },
    ],
    undoName: "Tout défaire",
    undo: "Désactive tes mods dans l'appli. Dans Steam, utilise Vérifier l'intégrité des fichiers du jeu pour retrouver un gameinfo.gi propre. Puis désinstalle l'appli. Désinstaller garde tes mods et réglages : supprime toi-même ses deux dossiers pour les enlever aussi.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "C'est gratuit ?", a: "Oui. C'est gratuit et sous licence MIT. Le code est sur GitHub." },
      { q: "C'est officiel ?", a: "Non. C'est un projet de fan non officiel, sans lien avec Valve ni GameBanana." },
      { q: "J'utilise Deadlock Mod Manager. Je peux changer ?", a: "Oui. Ferme Deadlock Mod Manager avant le premier lancement : l'appli peut reprendre ses mods. Ensuite, ne les utilise pas tous les deux sur le même jeu." },
      { q: "Ça peut casser mon jeu ?", a: "Elle n'écrit que les fichiers listés dans « Ce qu'elle touche » et garde une copie de gameinfo.gi. Réparer ne supprime jamais tes fichiers. Pour repartir de zéro, « Vérifier l'intégrité des fichiers du jeu » dans Steam remet gameinfo.gi." },
      { q: "Et après une mise à jour de Deadlock ?", a: "L'appli compare la version de ton jeu à la dernière version vérifiée, et te prévient si la tienne est plus récente." },
      { q: "Comment marche l'installation en 1 clic ?", a: "L'appli enregistre le lien cursed-apple-mod: à son premier lancement. Un lien 1-clic de GameBanana ouvre le mod dans la Boutique et installe ce fichier." },
      { q: "Il y a une version Mac ?", a: "Non. Windows et Linux seulement." },
      { q: "Quelles langues ?", a: "Anglais et français." },
    ],
  },
  footer: {
    github: "Code sur GitHub", releases: "Versions", license: "Licence MIT", issues: "Signaler un problème", fonts: "Licences des polices",
    unofficial: "Cursed Apple's Mods est un projet de fan non officiel. Il n'est ni affilié à Valve ou GameBanana, ni approuvé par eux. Deadlock est une marque de Valve Corporation.",
    made: "Gratuit, sans pub, sans pistage.",
  },
};

/** Typography: curly apostrophes everywhere; in French a no-break space before ? ! : ; and inside « ». */
function typo<T>(v: T, lang: Lang, key = ""): T {
  if (typeof v === "string") {
    if (key === "code" || key === "value" || key === "file") return v;
    let s = v.replace(/'/g, "’");
    if (lang === "fr") s = s.replace(/ ([?!;])/g, " $1").replace(/ :/g, " :").replace(/« /g, "« ").replace(/ »/g, " »");
    return s as T;
  }
  if (Array.isArray(v)) return v.map((x) => typo(x, lang, key)) as T;
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, typo(x, lang, k)])) as T;
  return v;
}

export const copy: Record<Lang, Copy> = { en: typo(en, "en"), fr: typo(fr, "fr") };
