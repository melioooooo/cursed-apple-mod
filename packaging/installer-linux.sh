#!/bin/sh
# Cursed Apple's Mods @VERSION@ - Linux installer (per user, no root needed).
# Built by packaging/make-linux-installer.sh: this header is followed by
# __CURSED_PAYLOAD__ and a tar.gz holding the app and its files.
set -eu

VERSION="@VERSION@"
BIN_DIR="${CURSED_BIN_DIR:-$HOME/.local/bin}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
APPS="$DATA_HOME/applications"
ICONS="$DATA_HOME/icons/hicolor/scalable/apps"
LAUNCH=1

case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
  fr|fr_*|fr.*) FR=1 ;;
  *) FR=0 ;;
esac
say() {
  if [ "$FR" = 1 ]; then printf '%s\n' "$2"; else printf '%s\n' "$1"; fi
}

usage() {
  if [ "$FR" = 1 ]; then
    cat <<EOF
Cursed Apple's Mods $VERSION - installeur Linux

Usage : sh $0 [--no-launch] [--launch] [--help]

Installe pour l'utilisateur courant uniquement (pas besoin de root) :
  $BIN_DIR/cursed-apple-mod                l'appli
  $APPS/cursed-apple-mod.desktop   entrée du menu et liens cursed-apple-mod:
  $ICONS/cursed-apple-mod.svg      icône
  $BIN_DIR/cursed-apple-mod-uninstall      désinstalleur
Tes mods, profils et réglages sont conservés si tu réinstalles ou mets à jour.

  --launch      lance l'appli après l'installation (par défaut)
  --no-launch   ne lance pas l'appli
  -h, --help    affiche cette aide

Variables : CURSED_BIN_DIR et XDG_DATA_HOME changent les dossiers d'installation.
EOF
  else
    cat <<EOF
Cursed Apple's Mods $VERSION - Linux installer

Usage: sh $0 [--no-launch] [--launch] [--help]

Installs for the current user only (no root needed):
  $BIN_DIR/cursed-apple-mod                the app
  $APPS/cursed-apple-mod.desktop   menu entry and cursed-apple-mod: links
  $ICONS/cursed-apple-mod.svg      icon
  $BIN_DIR/cursed-apple-mod-uninstall      uninstaller
Your mods, profiles and settings are kept when you reinstall or update.

  --launch      start the app after installing (default)
  --no-launch   do not start the app
  -h, --help    show this help

Variables: CURSED_BIN_DIR and XDG_DATA_HOME change where files go.
EOF
  fi
}

for arg in "$@"; do
  case "$arg" in
    --help|-h) usage; exit 0 ;;
    --launch) LAUNCH=1 ;;
    --no-launch) LAUNCH=0 ;;
    *) say "installer: unknown option: $arg (try --help)" "installeur : option inconnue : $arg (essaie --help)" >&2; exit 2 ;;
  esac
done

self=$0
case "$self" in
  */*) ;;
  *) self=$(command -v -- "$self" 2>/dev/null || true) ;;
esac
if [ -z "$self" ] || [ ! -f "$self" ]; then
  say "installer: cannot find itself ($0)" "installeur : impossible de se trouver ($0)" >&2
  exit 1
fi
line=$(awk '/^__CURSED_PAYLOAD__$/{print NR + 1; exit}' "$self")
if [ -z "$line" ]; then
  say "installer: damaged file (no payload). Download it again." "installeur : fichier abîmé (charge utile absente). Télécharge-le à nouveau." >&2
  exit 1
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/cursed-apple-mod.XXXXXX")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
tail -n +"$line" "$self" | tar -xzf - -C "$tmp"
for file in cursed-apple-mod cursed-apple-mod.desktop cursed-apple-mod.svg cursed-apple-mod-uninstall; do
  if [ ! -f "$tmp/$file" ]; then
    say "installer: damaged payload ($file missing). Download it again." "installeur : charge utile abîmée ($file manquant). Télécharge-le à nouveau." >&2
    exit 1
  fi
done

copy_atomic() { # <source> <destination> <mode>
  dir=$(dirname -- "$2")
  mkdir -p "$dir"
  cp "$1" "$2.tmp.$$"
  chmod "$3" "$2.tmp.$$"
  mv -f "$2.tmp.$$" "$2"
}

# One Exec argument per the Desktop Entry spec: quoted, then \ " ` $ and %.
quote_desktop() {
  esc=$(printf '%s' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/%/%%/g')
  printf '"%s"' "$esc"
}

exe="$BIN_DIR/cursed-apple-mod"
mkdir -p "$BIN_DIR" "$APPS" "$ICONS"
copy_atomic "$tmp/cursed-apple-mod" "$exe" 755
copy_atomic "$tmp/cursed-apple-mod-uninstall" "$BIN_DIR/cursed-apple-mod-uninstall" 755
copy_atomic "$tmp/cursed-apple-mod.svg" "$ICONS/cursed-apple-mod.svg" 644

exec_line=$(quote_desktop "$exe")
EXEC_LINE="Exec=$exec_line %u" awk '
  BEGIN { exec = ENVIRON["EXEC_LINE"] }
  /^Exec=/ { print exec; next }
  { print }
' "$tmp/cursed-apple-mod.desktop" > "$tmp/cursed-apple-mod.desktop.new"
copy_atomic "$tmp/cursed-apple-mod.desktop.new" "$APPS/cursed-apple-mod.desktop" 644

if command -v xdg-mime >/dev/null 2>&1; then
  xdg-mime default cursed-apple-mod.desktop x-scheme-handler/cursed-apple-mod >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPS" >/dev/null 2>&1 || true
fi

if [ "$FR" = 1 ]; then
  printf "Cursed Apple's Mods %s installé.\n" "$VERSION"
  printf '  Appli :       %s\n' "$exe"
  printf '  Menu :        Cursed Apple\x27s Mods\n'
  printf '  Désinstaller : %s\n' "$BIN_DIR/cursed-apple-mod-uninstall"
else
  printf "Cursed Apple's Mods %s installed.\n" "$VERSION"
  printf '  App:         %s\n' "$exe"
  printf '  Menu entry:  Cursed Apple\x27s Mods\n'
  printf '  Uninstall:   %s\n' "$BIN_DIR/cursed-apple-mod-uninstall"
fi
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    say "Note: $BIN_DIR is not in your PATH: use the applications menu or the full path." \
        "Note : $BIN_DIR n'est pas dans ton PATH : passe par le menu d'applications ou le chemin complet."
    ;;
esac

if [ "$LAUNCH" = 1 ]; then
  if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    say "Starting Cursed Apple's Mods..." "Lancement de Cursed Apple's Mods..."
    if command -v setsid >/dev/null 2>&1; then
      setsid "$exe" >/dev/null 2>&1 &
    else
      "$exe" >/dev/null 2>&1 &
    fi
  else
    say "No graphical session detected: start Cursed Apple's Mods from your applications menu." \
        "Aucune session graphique détectée : lance Cursed Apple's Mods depuis ton menu d'applications."
  fi
fi
exit 0
__CURSED_PAYLOAD__
