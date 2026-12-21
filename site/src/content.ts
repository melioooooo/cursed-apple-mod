import type { Lang } from "./shots";

export const REPO = "https://github.com/melioooooo/cursed-apple-mod";
export const RELEASES = `${REPO}/releases/latest`;
const DL = `${REPO}/releases/latest/download`;
export const FILES = {
  windows: { installer: "cursed-apple-mod-setup-windows-x86_64.exe", raw: "cursed-apple-mod-windows-x86_64.exe" },
  linux: { installer: "cursed-apple-mod-installer-linux-x86_64.run", raw: "cursed-apple-mod-linux-x86_64" },
} as const;
export const dl = (file: string) => `${DL}/${file}`;

export interface Step { id: string; name: string; title: string; text: string; shot?: "mymods" | "hero"; focus?: { x: number; y: number; w: number; h: number }; note?: { label?: string; value: string }[] }

export interface Copy {
  lang: Lang;
  htmlLang: string;
  meta: { title: string; description: string };
  skip: string;
  nav: { download: string; features: string; how: string; install: string; faq: string; label: string; langLabel: string };
  dlWindows: string; dlLinux: string; dlOther: string;
  hero: { title: string; lede: string; suggested: string; others: string; phone: string; noMac: string; releases: string; early: string; caption: string };
  sample: string;
  features: { title: string; caption: string; items: { name: string; text: string }[] };
  how: { title: string; lede: string; label: string; prev: string; next: string; stepOf: (n: number, t: number) => string; steps: Step[]; recordingSlot: string };
  twin: { title: string; fps: { name: string; text: string }; share: { name: string; text: string } };
  install: { title: string; early: string; win: { name: string; lines: string[]; get: string; raw: string }; linux: { name: string; lines: string[]; code: string; get: string; raw: string }; mdm: string };
  touches: { title: string; lede: string; items: { name: string; text: string }[]; undoName: string; undo: string };
  faq: { title: string; items: { q: string; a: string }[] };
  footer: { github: string; releases: string; license: string; issues: string; fonts: string; unofficial: string; made: string };
}

export const en: Copy = {
  lang: "en",
  htmlLang: "en",
  meta: {
    title: "Cursed Apple's Mods: a light mod manager for Deadlock",
    description: "A native mod manager for Deadlock on Windows and Linux. One-click installs from GameBanana, FPS levels, shareable setups. Free, MIT, no account. Early version.",
  },
  skip: "Skip to the content",
  nav: { download: "Download", features: "What it does", how: "How it works", install: "Install", faq: "FAQ", label: "Main", langLabel: "Language" },
  dlWindows: "Download for Windows",
  dlLinux: "Download for Linux",
  dlOther: "Other downloads",
  hero: {
    title: "A light mod manager for Deadlock",
    lede: "A native app for Windows and Linux: no embedded browser, no account, no telemetry. Free, MIT licence. Early version.",
    suggested: "Suggested for your system",
    others: "Both installers are on the release page.",
    phone: "This is a PC app. Open this page on your Windows or Linux computer to download it.",
    noMac: "There is no macOS version.",
    releases: "All files on GitHub",
    early: "Early version: expect rough edges and tell us what you find.",
    caption: "My mods: pick a hero, switch each mod on or off.",
  },
  sample: "Sample data: a test game and made-up mods.",
  features: {
    title: "What it does",
    caption: "One hero, three mods, one switch each.",
    items: [
      { name: "Home", text: "Tells you whether you are ready to play, checks your mods, repairs what broke and starts the game." },
      { name: "My mods", text: "Large cards, search, one switch per mod, one skin per hero. Update a mod with one button, or add a .vpk or an archive from your disk." },
      { name: "Store", text: "Browse GameBanana skins, interfaces and sounds, preview them, and install in one click." },
      { name: "FPS", text: "Five levels of our own plus community configs, each explained before you apply it." },
      { name: "Share", text: "Save your setup to a small .cursed file, or load a friend's: it arrives as a new profile." },
      { name: "Profiles", text: "Keep several setups, with their enabled mods and order, and switch from the sidebar." },
      { name: "Trash", text: "A removed mod stays 7 days. Restore it any time before that." },
    ],
  },
  how: {
    title: "How it works",
    lede: "From the installer to the game, in five steps.",
    label: "Steps",
    prev: "Previous step",
    next: "Next step",
    stepOf: (n, t) => `Step ${n} of ${t}`,
    recordingSlot: "Screen recording of the five steps",
    steps: [
      { id: "install", name: "Install", title: "Install the app", text: "Run the installer for your system. It installs for your user only, with no admin rights. Quit Deadlock Mod Manager first.", note: [{ label: "Windows", value: FILES.windows.installer }, { label: "Linux", value: FILES.linux.installer }] },
      { id: "folder", name: "Find the game", title: "Let it find Deadlock", text: "The app asks Steam where Deadlock is. If Steam does not say, pick the Deadlock folder, the one that has the game folder inside.", note: [{ value: "steamapps/common/Deadlock" }] },
      { id: "pick", name: "Pick a mod", title: "Pick a hero, then a mod", text: "Open My mods and choose a hero. Its mods are listed on the right. Add more from the Store or from your PC.", shot: "hero", focus: { x: 22.6, y: 12.2, w: 5.8, h: 7 } },
      { id: "switch", name: "Switch it on", title: "Switch it on", text: "Each mod has its own switch. Blue is on.", shot: "mymods", focus: { x: 92.4, y: 33.6, w: 3.8, h: 3.9 } },
      { id: "play", name: "Play", title: "Play", text: "Press Play in the sidebar to start Deadlock with your mods. The button under it starts the game without them.", shot: "mymods", focus: { x: 1, y: 84.8, w: 13, h: 7.6 } },
    ],
  },
  twin: {
    title: "Tune it, pass it on",
    fps: { name: "FPS levels", text: "Choose between prettier and faster. Five levels of our own, from Pretty to Potato, plus community configs from OptimizationLock on GameBanana. Each is explained before you apply it, and active from the next launch." },
    share: { name: "Share a setup", text: "Send my setup saves your current profile and FPS setting to a small .cursed file. Your friend loads it: the missing mods are downloaded from GameBanana and the setup is added as a new profile. Mods from your own PC are not included." },
  },
  install: {
    title: "Install",
    early: "Early version. Quit Deadlock Mod Manager before the first launch. This app can take over its mods; after that, do not use both on the same game.",
    win: {
      name: "Windows",
      lines: [
        "Installs for your user only, no admin rights. Adds Start Menu and optional desktop shortcuts, and appears in Settings, Apps for uninstalling. Your mods and settings are kept if you uninstall or update.",
        "The app is not signed, so SmartScreen warns you. Click More info, then Run anyway.",
        "This version has been built and tested automatically on Windows but not yet used there by a person. Report what looks wrong.",
      ],
      get: "Download the installer", raw: "Raw binary",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installs for your user only, no root: the app, a menu entry, the icon and an uninstaller, cursed-apple-mod-uninstall. Runs on any x86_64 distribution with glibc 2.35 or newer, on X11 or Wayland. Steam can be native, Flatpak or Snap.",
        "Sound previews need ffplay, mpv or pw-play. The file picker uses kdialog or zenity.",
      ],
      code: `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`,
      get: "Download the installer", raw: "Raw binary",
    },
    mdm: "Both also register the cursed-apple-mod: link, so GameBanana's 1-click button can open the app.",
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
      { q: "Can it break my game?", a: "It only writes the files listed above and keeps a backup of gameinfo.gi. Repair never deletes your files. If you want a clean slate, Steam's Verify integrity of game files restores gameinfo.gi." },
      { q: "What happens after a Deadlock update?", a: "The app checks the game build you have against the last build someone verified, and warns you if yours is newer." },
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

export const fr: Copy = {
  lang: "fr",
  htmlLang: "fr",
  meta: {
    title: "Cursed Apple's Mods : un gestionnaire de mods léger pour Deadlock",
    description: "Un gestionnaire de mods natif pour Deadlock, sur Windows et Linux. Installation en un clic depuis GameBanana, niveaux de FPS, configs à partager. Gratuit, MIT, sans compte. Version précoce.",
  },
  skip: "Aller au contenu",
  nav: { download: "Télécharger", features: "Ce qu'il fait", how: "Comment ça marche", install: "Installer", faq: "FAQ", label: "Principal", langLabel: "Langue" },
  dlWindows: "Télécharger pour Windows",
  dlLinux: "Télécharger pour Linux",
  dlOther: "Autres téléchargements",
  hero: {
    title: "Un gestionnaire de mods léger pour Deadlock",
    lede: "Une appli native pour Windows et Linux : pas de navigateur embarqué, pas de compte, pas de télémétrie. Gratuite, licence MIT. Version précoce.",
    suggested: "Conseillé pour ton système",
    others: "Les deux installeurs sont sur la page des versions.",
    phone: "C'est une appli de PC. Ouvre cette page sur ton ordinateur Windows ou Linux pour la télécharger.",
    noMac: "Il n'y a pas de version macOS.",
    releases: "Tous les fichiers sur GitHub",
    early: "Version précoce : il reste des aspérités, dis-nous ce que tu trouves.",
    caption: "Mes mods : choisis un héros, active ou coupe chaque mod.",
  },
  sample: "Données d'exemple : un jeu de test et des mods inventés.",
  features: {
    title: "Ce qu'il fait",
    caption: "Un héros, trois mods, un interrupteur chacun.",
    items: [
      { name: "Accueil", text: "Te dit si tu es prêt à jouer, vérifie tes mods, répare ce qui a cassé et lance le jeu." },
      { name: "Mes mods", text: "De grandes cartes, une recherche, un interrupteur par mod, un skin par héros. Mets un mod à jour d'un bouton, ou ajoute un .vpk ou une archive depuis ton disque." },
      { name: "Boutique", text: "Parcours les skins, interfaces et sons de GameBanana, écoute-les, et installe en un clic." },
      { name: "FPS", text: "Cinq niveaux à nous et des configs de la communauté, chacun expliqué avant de l'appliquer." },
      { name: "Partage", text: "Enregistre ta config dans un petit fichier .cursed, ou charge celle d'un pote : elle arrive comme un nouveau profil." },
      { name: "Profils", text: "Garde plusieurs configs, avec leurs mods actifs et leur ordre, et change depuis la barre latérale." },
      { name: "Corbeille", text: "Un mod retiré reste 7 jours. Remets-le quand tu veux avant ça." },
    ],
  },
  how: {
    title: "Comment ça marche",
    lede: "De l'installeur au jeu, en cinq étapes.",
    label: "Étapes",
    prev: "Étape précédente",
    next: "Étape suivante",
    stepOf: (n, t) => `Étape ${n} sur ${t}`,
    recordingSlot: "Enregistrement d'écran des cinq étapes",
    steps: [
      { id: "install", name: "Installer", title: "Installe l'appli", text: "Lance l'installeur de ton système. Il installe pour ton utilisateur seulement, sans droits d'administrateur. Ferme d'abord Deadlock Mod Manager.", note: [{ label: "Windows", value: FILES.windows.installer }, { label: "Linux", value: FILES.linux.installer }] },
      { id: "folder", name: "Trouver le jeu", title: "Laisse-la trouver Deadlock", text: "L'appli demande à Steam où est Deadlock. Si Steam ne le dit pas, choisis le dossier Deadlock, celui qui contient le dossier game.", note: [{ value: "steamapps/common/Deadlock" }] },
      { id: "pick", name: "Choisir un mod", title: "Choisis un héros, puis un mod", text: "Ouvre Mes mods et choisis un héros. Ses mods sont listés à droite. Ajoute-en depuis la Boutique ou depuis ton PC.", shot: "hero", focus: { x: 22.6, y: 12.2, w: 5.8, h: 7 } },
      { id: "switch", name: "L'activer", title: "Active-le", text: "Chaque mod a son interrupteur. Bleu, c'est activé.", shot: "mymods", focus: { x: 92.4, y: 33.6, w: 3.8, h: 3.9 } },
      { id: "play", name: "Jouer", title: "Joue", text: "Appuie sur Jouer dans la barre latérale pour lancer Deadlock avec tes mods. Le bouton dessous le lance sans eux.", shot: "mymods", focus: { x: 1, y: 84.8, w: 13, h: 7.6 } },
    ],
  },
  twin: {
    title: "Règle-le, passe-le",
    fps: { name: "Niveaux de FPS", text: "Choisis entre plus beau et plus fluide. Cinq niveaux à nous, de Joli à Patate, et des configs de la communauté (OptimizationLock sur GameBanana). Chacun est expliqué avant de l'appliquer, et actif au prochain lancement." },
    share: { name: "Partager une config", text: "Envoyer ma config enregistre ton profil actuel et ton réglage FPS dans un petit fichier .cursed. Ton pote le charge : les mods manquants sont téléchargés depuis GameBanana et la config est ajoutée comme nouveau profil. Les mods de ton PC ne sont pas inclus." },
  },
  install: {
    title: "Installer",
    early: "Version précoce. Ferme Deadlock Mod Manager avant le premier lancement. Cette appli peut reprendre ses mods ; ensuite, n'utilise pas les deux sur le même jeu.",
    win: {
      name: "Windows",
      lines: [
        "Installe pour ton utilisateur seulement, sans droits d'administrateur. Ajoute le menu Démarrer et des raccourcis bureau en option, et apparaît dans Paramètres, Applications pour la désinstaller. Tes mods et réglages sont gardés si tu désinstalles ou mets à jour.",
        "L'appli n'est pas signée, donc SmartScreen te prévient. Clique sur Informations complémentaires, puis Exécuter quand même.",
        "Cette version a été construite et testée automatiquement sur Windows, mais pas encore utilisée par une personne. Signale ce qui cloche.",
      ],
      get: "Télécharger l'installeur", raw: "Binaire seul",
    },
    linux: {
      name: "Linux",
      lines: [
        "Installe pour ton utilisateur seulement, sans root : l'appli, une entrée de menu, l'icône et un désinstalleur, cursed-apple-mod-uninstall. Fonctionne sur toute distribution x86_64 avec glibc 2.35 ou plus récente, en X11 ou Wayland. Steam peut être natif, Flatpak ou Snap.",
        "L'écoute des sons demande ffplay, mpv ou pw-play. Le sélecteur de fichiers utilise kdialog ou zenity.",
      ],
      code: `chmod +x ${FILES.linux.installer}\n./${FILES.linux.installer}`,
      get: "Télécharger l'installeur", raw: "Binaire seul",
    },
    mdm: "Les deux enregistrent aussi le lien cursed-apple-mod:, pour que le bouton 1-clic de GameBanana ouvre l'appli.",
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
      { q: "J'utilise Deadlock Mod Manager. Je peux changer ?", a: "Oui. Ferme Deadlock Mod Manager avant le premier lancement : l'appli peut reprendre ses mods. Ensuite, n'utilise pas les deux sur le même jeu." },
      { q: "Ça peut casser mon jeu ?", a: "Elle n'écrit que les fichiers listés plus haut et garde une copie de gameinfo.gi. Réparer ne supprime jamais tes fichiers. Pour repartir de zéro, Vérifier l'intégrité des fichiers du jeu dans Steam remet gameinfo.gi." },
      { q: "Et après une mise à jour de Deadlock ?", a: "L'appli compare la version du jeu que tu as à la dernière version vérifiée, et te prévient si la tienne est plus récente." },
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

export const copy: Record<Lang, Copy> = { en, fr };
