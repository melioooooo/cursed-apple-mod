#!/bin/sh
# Remove Cursed Apple's Mods from this user's account.
# Mods, profiles and settings are kept unless --purge is passed.
set -eu

BIN_DIR="${CURSED_BIN_DIR:-$HOME/.local/bin}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CACHE_HOME="${XDG_CACHE_HOME:-$HOME/.cache}"
APPS="$DATA_HOME/applications"
ICONS="$DATA_HOME/icons/hicolor/scalable/apps"
PURGE=0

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
Usage : cursed-apple-mod-uninstall [--purge]

Retire Cursed Apple's Mods (appli, entrée du menu, icône, gestionnaire de liens).
Tes mods, profils, réglages et les mods installés dans Deadlock sont conservés.
  --purge   supprime aussi les dossiers de données et de cache de l'appli
EOF
  else
    cat <<EOF
Usage: cursed-apple-mod-uninstall [--purge]

Removes Cursed Apple's Mods (app, menu entry, icon, 1-click link handler).
Your mods, profiles, settings and the mods installed in Deadlock are kept.
  --purge   also delete the app's data and cache folders
EOF
  fi
}

for arg in "$@"; do
  case "$arg" in
    --help|-h) usage; exit 0 ;;
    --purge) PURGE=1 ;;
    *) say "cursed-apple-mod-uninstall: unknown option: $arg" "cursed-apple-mod-uninstall : option inconnue : $arg" >&2; exit 2 ;;
  esac
done

if [ "$PURGE" = 1 ]; then
  say "Warning: --purge also deletes your mod files stored by the app, profiles and settings." \
      "Attention : --purge supprime aussi les fichiers des mods stockés par l'appli, les profils et les réglages."
  say "The mods still active in Deadlock stay in the game folder: remove them in the app first," \
      "Les mods encore actifs dans Deadlock restent dans le dossier du jeu : retire-les d'abord dans l'appli,"
  say "or use \"Verify integrity of game files\" in Steam afterwards." \
      "ou fais ensuite « Vérifier l'intégrité des fichiers du jeu » dans Steam."
fi

rm -f "$BIN_DIR/cursed-apple-mod"
rm -f "$APPS/cursed-apple-mod.desktop"
rm -f "$ICONS/cursed-apple-mod.svg"
if [ "$PURGE" = 1 ]; then
  rm -rf "$DATA_HOME/cursed-apple-mod" "$CACHE_HOME/cursed-apple-mod"
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPS" >/dev/null 2>&1 || true
fi
rm -f "$BIN_DIR/cursed-apple-mod-uninstall"

say "Cursed Apple's Mods was removed." "Cursed Apple's Mods a été retiré."
if [ "$PURGE" = 0 ]; then
  say "Kept: your mods and settings in $DATA_HOME/cursed-apple-mod (--purge deletes them)." \
      "Conservés : tes mods et réglages dans $DATA_HOME/cursed-apple-mod (--purge les supprime)."
fi
say "Deadlock: active mods and FPS lines stay in the game folder; disable them in the app before uninstalling." \
    "Deadlock : les mods actifs et les lignes FPS restent dans le dossier du jeu ; désactive-les dans l'appli avant de désinstaller."
