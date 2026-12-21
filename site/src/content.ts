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
  hero: { title: string[]; lede: string; suggested: string; phone: string; noMac: string; releases: string; early: string; issues: string; caption: string };
  sample: string;
  features: {
    title: string; intro: string;
    home: Feature; mods: Feature & { kinds: string }; store: Feature & { kindsNote: string; oneClick: string };
    fps: Feature & { levels: string[]; ends: [string, string] }; share: Feature; profiles: Feature; trash: Feature;
    captions: { loadout: string; list: string; fps: string; share: string };
  };
  how: { title: string; lede: string; label: string; prev: string; next: string; stepOf: (n: number, t: number) => string; steps: Step[] };
  install: {
    title: string; lede: string; early: string;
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
    description: "A native mod manager for Deadlock on Windows and Linux. About 39 MB of RAM, 1-click installs from GameBanana, FPS presets, setups you can send to a friend. Free, MIT, no account. Early version.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "Features", how: "How it works", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language" },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  hero: {
    title: ["Deadlock", "mod manager,", "under 40 MB"],
    lede: "A native app for Windows and Linux, written in Rust. No embedded browser, so with its window open it sits at about 39 MB of RAM. Free, MIT licence, no account.",
    suggested: "Picked for your system.",
    phone: "This is a PC app. Open this page on your Windows or Linux computer to download it.",
    noMac: "No macOS version.",
    releases: "Every file on GitHub",
    early: "Early version. Something breaks?",
    issues: "Open an issue",
    caption: "My mods: pick a hero, flip its mods on or off.",
  },
  sample: "Sample data: a test game and made-up mods.",
  features: {
    title: "What's in the window",
    intro: "Every picture on this page is a real capture of the app, running on a test game with made-up mods.",
    home: {
      name: "Home",
      text: "It opens on one question: ready to play? The app checks your mods, repairs what broke and starts the game. Your loadout sits underneath, one card per mod that's on.",
      extra: "Repair never deletes your files.",
    },
    mods: {
      name: "My mods",
      text: "Pick a hero, see their mods. One switch per mod, one skin per hero, a search field, and an update button when a new version is out. Got a .vpk or an archive on your disk? Add it from there.",
      kinds: "Seven kinds of mod, one colour each, the same everywhere in the app.",
    },
    store: {
      name: "Store",
      text: "Browse GameBanana's skins, interfaces and sounds without leaving the app. Listen to a sound mod before you install it.",
      kindsNote: "Filter the Store by kind",
      oneClick: "GameBanana's 1-click button works too: it opens the mod in the window you already have and installs that file.",
    },
    fps: {
      name: "FPS",
      text: "Six steps from Off to Potato: five presets of ours, plus the community configs from OptimizationLock. Each one tells you what it changes before you apply it, and kicks in on the next launch.",
      levels: ["Off", "Pretty", "Balanced", "Light", "Competitive", "Potato"],
      ends: ["Prettier", "Smoother"],
    },
    share: {
      name: "Share",
      text: "Your setup and FPS level fit in a small .cursed file. Send it to a friend: their app downloads the mods and adds your setup as a new profile, without touching theirs. Mods you added from your own disk stay with you.",
    },
    profiles: { name: "Profiles", text: "Keep several setups, each with its own mods and order, and switch from the sidebar. Not while Deadlock is running, though." },
    trash: { name: "Trash", text: "Removing a mod sends it to the trash for 7 days. Undo straight away, or bring it back later from My mods." },
    captions: {
      loadout: "Home: your loadout, one card per mod that's on.",
      list: "Counts per kind, filters, one switch per mod.",
      fps: "The FPS page, and the same question on first launch.",
      share: "Send your setup, or load a friend's.",
    },
  },
  how: {
    title: "From download to match",
    lede: "Five steps. The first two happen once.",
    label: "Steps",
    prev: "Previous step",
    next: "Next step",
    stepOf: (n, t) => `Step ${n} of ${t}`,
    steps: [
      {
        id: "install", name: "Install", title: "Run the installer",
        text: "It installs for your user only, no admin rights. Quit Deadlock Mod Manager first.",
        notes: [
          { label: "Windows", value: FILES.windows.installer, sub: "Double-click it. It adds a Start Menu entry." },
          { label: "Linux", value: linuxCode, sub: "Adds a menu entry and puts the app in ~/.local/bin." },
        ],
      },
      {
        id: "first", name: "First launch", title: "Open it once",
        text: "The app asks Steam where Deadlock is. If Steam doesn't know, you point it at the folder that holds the game folder. A short welcome follows, and its last question is the one that matters: prettier or smoother?",
        shot: "first",
      },
      { id: "pick", name: "Pick a hero", title: "Pick a hero", text: "Open My mods and click a hero. Coloured marks show which kinds of mod that hero has, and the list on the right fills with them.", shot: "pick" },
      { id: "switch", name: "Switch it on", title: "Switch it on", text: "Every mod has its own switch. Blue means on. Grab more from the Store or from your disk whenever you like.", shot: "switch" },
      { id: "play", name: "Play", title: "Press Play", text: "Play, in the sidebar, starts Deadlock with your mods. The button under it starts the game without them.", shot: "play" },
    ],
  },
  install: {
    title: "Install",
    lede: "One installer per system, no admin rights, nothing outside your user account.",
    early: "Early version. Quit Deadlock Mod Manager before the first launch: Cursed Apple can take over its mods, but don't run both on the same game after that.",
    win: {
      name: "Windows",
      lines: [
        "Installs for your user only. You get a Start Menu entry, an optional desktop shortcut, and an uninstaller in Settings, Apps. Updating or uninstalling keeps your mods and settings.",
        "The app isn't signed, so SmartScreen will warn you. Click More info, then Run anyway.",
        "It's built and tested automatically on Windows, but no person has used it there yet. If something looks off, tell us.",
      ],
      get: "Download the installer", raw: "Raw binary",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installs for your user only, no root: the app, a menu entry, the icon and an uninstaller, cursed-apple-mod-uninstall. Any x86_64 distribution with glibc 2.35 or newer, X11 or Wayland. Steam can be native, Flatpak or Snap.",
        "Sound previews need ffplay, mpv or pw-play. The file picker uses kdialog or zenity.",
      ],
      code: linuxCode,
      get: "Download the installer", raw: "Raw binary", copy: "Copy the commands", copied: "Commands copied", codeLabel: "Commands to run after downloading",
    },
    link: "Both installers also register the cursed-apple-mod: link, which is what GameBanana's 1-click button opens.",
  },
  touches: {
    title: "What it touches",
    lede: "No account, no telemetry. The app talks to GameBanana, and to GitHub: once per launch to see whether a new version is out, after an update to fetch its release notes, and when you ask it to download that update.",
    items: [
      { name: "Your mods", text: "game/citadel/addons/pakNN_dir.vpk. Files the app didn't put there are left alone." },
      { name: "The game's config", text: "game/citadel/gameinfo.gi, for mod loading and your FPS level. A copy is kept as gameinfo.gi.cursed-backup." },
      { name: "Its own folders", text: "One data folder and one cache folder for your user. The trash lives there for 7 days, and a log of what the app did stays under about 1 MB." },
    ],
    undoName: "Undo everything",
    undo: "Turn your mods off in the app. In Steam, run Verify integrity of game files to get a clean gameinfo.gi. Then uninstall the app. Uninstalling keeps your mods and settings: delete its two folders yourself if you want those gone too.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "Is it free?", a: "Yes. Free, MIT licence, and the source is on GitHub." },
      { q: "Is it official?", a: "No. It's an unofficial fan project, not affiliated with Valve or GameBanana." },
      { q: "I use Deadlock Mod Manager. Can I switch?", a: "Yes. Quit Deadlock Mod Manager before the first launch and Cursed Apple can take over its mods. After that, don't use both on the same game." },
      { q: "Can it break my game?", a: "It only writes the files listed under What it touches, and keeps a backup of gameinfo.gi. Repair never deletes your files. For a clean slate, Steam's Verify integrity of game files restores gameinfo.gi." },
      { q: "What happens after a Deadlock update?", a: "The app compares your game build with the last build someone checked, and warns you if yours is newer." },
      { q: "How does 1-click install work?", a: "On its first launch the app registers the cursed-apple-mod: link. GameBanana's 1-click link then opens the mod in the Store and installs that file." },
      { q: "Is there a Mac version?", a: "No. Windows and Linux only." },
      { q: "Which languages?", a: "English and French." },
    ],
  },
  footer: {
    github: "Source on GitHub", releases: "Releases", license: "MIT licence", issues: "Report a problem", fonts: "Font licence",
    unofficial: "Cursed Apple's Mods is an unofficial fan project. It is not affiliated with or endorsed by Valve or GameBanana. Deadlock is a trademark of Valve Corporation.",
    made: "Free and open source. This site loads no trackers.",
  },
};

const fr: Copy = {
  lang: "fr",
  meta: {
    title: "Cursed Apple's Mods : un gestionnaire de mods léger pour Deadlock",
    description: "Un gestionnaire de mods natif pour Deadlock, sur Windows et Linux. Environ 39 Mo de RAM, installation en un clic depuis GameBanana, réglages FPS, configs à envoyer à tes potes. Gratuit, MIT, sans compte. Version jeune.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Fonctions", how: "Comment ça marche", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue" },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  hero: {
    title: ["Tes mods", "Deadlock, en", "moins de 40 Mo"],
    lede: "Une appli native pour Windows et Linux, écrite en Rust. Pas de navigateur embarqué : fenêtre ouverte, elle tient dans 39 Mo de RAM environ. Gratuite, licence MIT, sans compte.",
    suggested: "Choisi pour ton système.",
    phone: "C'est une appli de PC. Ouvre cette page sur ton ordinateur Windows ou Linux pour la télécharger.",
    noMac: "Pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "Version jeune. Un truc casse ?",
    issues: "Ouvre une issue",
    caption: "Mes mods : choisis un héros, active ou coupe ses mods.",
  },
  sample: "Données d'exemple : un jeu de test et des mods inventés.",
  features: {
    title: "Ce qu'il y a dans la fenêtre",
    intro: "Toutes les images de cette page sont de vraies captures de l'appli, sur un jeu de test avec des mods inventés.",
    home: {
      name: "Accueil",
      text: "Elle s'ouvre sur une question : prêt à jouer ? L'appli vérifie tes mods, répare ce qui a cassé et lance le jeu. Ton loadout est juste en dessous, une carte par mod activé.",
      extra: "Réparer ne supprime jamais tes fichiers.",
    },
    mods: {
      name: "Mes mods",
      text: "Choisis un héros, tu vois ses mods. Un interrupteur par mod, un skin par héros, une recherche, et un bouton quand une mise à jour sort. Un .vpk ou une archive sur ton disque ? Ajoute-le depuis là.",
      kinds: "Sept types de mods, une couleur chacun, la même partout dans l'appli.",
    },
    store: {
      name: "Boutique",
      text: "Parcours les skins, interfaces et sons de GameBanana sans quitter l'appli. Écoute un mod audio avant de l'installer.",
      kindsNote: "Filtrer la Boutique par type",
      oneClick: "Le bouton 1-clic de GameBanana marche aussi : il ouvre le mod dans ta fenêtre déjà ouverte et installe ce fichier.",
    },
    fps: {
      name: "FPS",
      text: "Six crans, de Désactivé à Patate : cinq réglages à nous, plus les configs de la communauté OptimizationLock. Chacun te dit ce qu'il change avant que tu l'appliques, et s'active au prochain lancement.",
      levels: ["Désactivé", "Joli", "Équilibré", "Léger", "Compétitif", "Patate"],
      ends: ["Plus beau", "Plus fluide"],
    },
    share: {
      name: "Partage",
      text: "Ta config et ton réglage FPS tiennent dans un petit fichier .cursed. Envoie-le à un pote : son appli télécharge les mods et ajoute ta config comme nouveau profil, sans toucher aux siens. Les mods ajoutés depuis ton disque restent chez toi.",
    },
    profiles: { name: "Profils", text: "Garde plusieurs configs, chacune avec ses mods et leur ordre, et passe de l'une à l'autre depuis la barre latérale. Pas pendant que Deadlock tourne, par contre." },
    trash: { name: "Corbeille", text: "Retirer un mod l'envoie à la corbeille pour 7 jours. Annule tout de suite, ou récupère-le plus tard depuis Mes mods." },
    captions: {
      loadout: "Accueil : ton loadout, une carte par mod activé.",
      list: "Le compte par type, les filtres, un interrupteur par mod.",
      fps: "La page FPS, et la même question au premier lancement.",
      share: "Envoie ta config, ou charge celle d'un pote.",
    },
  },
  how: {
    title: "Du téléchargement à la partie",
    lede: "Cinq étapes. Les deux premières, une seule fois.",
    label: "Étapes",
    prev: "Étape précédente",
    next: "Étape suivante",
    stepOf: (n, t) => `Étape ${n} sur ${t}`,
    steps: [
      {
        id: "install", name: "Installer", title: "Lance l'installeur",
        text: "Il installe pour ton utilisateur seulement, sans droits d'administrateur. Ferme d'abord Deadlock Mod Manager.",
        notes: [
          { label: "Windows", value: FILES.windows.installer, sub: "Double-clique dessus. Il ajoute une entrée au menu Démarrer." },
          { label: "Linux", value: linuxCode, sub: "Ajoute une entrée de menu et met l'appli dans ~/.local/bin." },
        ],
      },
      {
        id: "first", name: "Premier lancement", title: "Ouvre-la une fois",
        text: "L'appli demande à Steam où est Deadlock. Si Steam ne sait pas, tu lui montres le dossier qui contient le dossier game. Un court accueil suit, et sa dernière question est celle qui compte : plus beau ou plus fluide ?",
        shot: "first",
      },
      { id: "pick", name: "Choisis un héros", title: "Choisis un héros", text: "Ouvre Mes mods et clique sur un héros. Des marques de couleur montrent les types de mods qu'il a, et la liste de droite se remplit.", shot: "pick" },
      { id: "switch", name: "Active-le", title: "Active-le", text: "Chaque mod a son interrupteur. Bleu, c'est activé. Prends-en d'autres dans la Boutique ou sur ton disque quand tu veux.", shot: "switch" },
      { id: "play", name: "Joue", title: "Appuie sur Jouer", text: "Jouer, dans la barre latérale, lance Deadlock avec tes mods. Le bouton juste dessous le lance sans eux.", shot: "play" },
    ],
  },
  install: {
    title: "Installer",
    lede: "Un installeur par système, sans droits d'administrateur, rien en dehors de ton compte.",
    early: "Version jeune. Ferme Deadlock Mod Manager avant le premier lancement : Cursed Apple peut reprendre ses mods, mais ne fais plus tourner les deux sur le même jeu ensuite.",
    win: {
      name: "Windows",
      lines: [
        "Installe pour ton utilisateur seulement. Tu as une entrée dans le menu Démarrer, un raccourci bureau si tu veux, et un désinstalleur dans Paramètres, Applications. Mettre à jour ou désinstaller garde tes mods et tes réglages.",
        "L'appli n'est pas signée, donc SmartScreen va râler. Clique sur Informations complémentaires, puis Exécuter quand même.",
        "Elle est compilée et testée automatiquement sur Windows, mais personne ne s'en est encore servi là-dessus. Si un truc cloche, dis-le-nous.",
      ],
      get: "Télécharger l'installeur", raw: "Binaire seul",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installe pour ton utilisateur seulement, sans root : l'appli, une entrée de menu, l'icône et un désinstalleur, cursed-apple-mod-uninstall. Toute distribution x86_64 avec glibc 2.35 ou plus récente, en X11 ou Wayland. Steam peut être natif, Flatpak ou Snap.",
        "Pour écouter les sons, il faut ffplay, mpv ou pw-play. Le sélecteur de fichiers passe par kdialog ou zenity.",
      ],
      code: linuxCode,
      get: "Télécharger l'installeur", raw: "Binaire seul", copy: "Copier les commandes", copied: "Commandes copiées", codeLabel: "Commandes à lancer après le téléchargement",
    },
    link: "Les deux installeurs enregistrent aussi le lien cursed-apple-mod:, celui qu'ouvre le bouton 1-clic de GameBanana.",
  },
  touches: {
    title: "Ce qu'elle touche",
    lede: "Pas de compte, pas de télémétrie. L'appli parle à GameBanana, et à GitHub : une fois par lancement pour voir si une nouvelle version est sortie, après une mise à jour pour en récupérer les notes, et quand tu lui demandes de la télécharger.",
    items: [
      { name: "Tes mods", text: "game/citadel/addons/pakNN_dir.vpk. Les fichiers que l'appli n'a pas posés là, elle n'y touche pas." },
      { name: "La config du jeu", text: "game/citadel/gameinfo.gi, pour charger les mods et appliquer ton réglage FPS. Une copie est gardée sous le nom gameinfo.gi.cursed-backup." },
      { name: "Ses propres dossiers", text: "Un dossier de données et un dossier de cache pour ton utilisateur. La corbeille y garde les mods 7 jours, et le journal de ce que fait l'appli reste sous 1 Mo environ." },
    ],
    undoName: "Tout défaire",
    undo: "Désactive tes mods dans l'appli. Dans Steam, lance Vérifier l'intégrité des fichiers du jeu pour retrouver un gameinfo.gi propre. Puis désinstalle l'appli. La désinstallation garde tes mods et tes réglages : supprime toi-même ses deux dossiers si tu veux aussi t'en débarrasser.",
  },
  faq: {
    title: "Questions",
    items: [
      { q: "C'est gratuit ?", a: "Oui. Gratuit, sous licence MIT, et le code est sur GitHub." },
      { q: "C'est officiel ?", a: "Non. C'est un projet de fan, sans lien avec Valve ni GameBanana." },
      { q: "J'utilise Deadlock Mod Manager. Je peux changer ?", a: "Oui. Ferme Deadlock Mod Manager avant le premier lancement et Cursed Apple peut reprendre ses mods. Ensuite, n'utilise plus les deux sur le même jeu." },
      { q: "Ça peut casser mon jeu ?", a: "Elle n'écrit que les fichiers listés dans « Ce qu'elle touche » et garde une copie de gameinfo.gi. Réparer ne supprime jamais tes fichiers. Pour repartir propre, « Vérifier l'intégrité des fichiers du jeu » dans Steam remet gameinfo.gi d'origine." },
      { q: "Et après une mise à jour de Deadlock ?", a: "L'appli compare la version de ton jeu à la dernière version que quelqu'un a vérifiée, et te prévient si la tienne est plus récente." },
      { q: "Comment marche l'installation en un clic ?", a: "Au premier lancement, l'appli enregistre le lien cursed-apple-mod:. Le lien 1-clic de GameBanana ouvre alors le mod dans la Boutique et installe ce fichier." },
      { q: "Il y a une version Mac ?", a: "Non. Windows et Linux seulement." },
      { q: "En quelles langues ?", a: "Anglais et français." },
    ],
  },
  footer: {
    github: "Code sur GitHub", releases: "Versions", license: "Licence MIT", issues: "Signaler un problème", fonts: "Licence de la police",
    unofficial: "Cursed Apple's Mods est un projet de fan non officiel. Il n'est ni affilié à Valve ou GameBanana, ni approuvé par eux. Deadlock est une marque de Valve Corporation.",
    made: "Gratuit et open source. Ce site ne charge aucun pisteur.",
  },
};

/** Typography: curly apostrophes everywhere; in French a no-break space before ? ! : ; and inside « ». */
function typo<T>(v: T, lang: Lang, key = ""): T {
  if (typeof v === "string") {
    if (key === "code" || key === "value" || key === "file") return v;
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
