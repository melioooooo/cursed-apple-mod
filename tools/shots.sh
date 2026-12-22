#!/usr/bin/env bash
# Captures every page, panel, sheet and onboarding step of a DEBUG build at the
# sizes of the responsive pass, in French and English, sidebar open and folded.
#
#   tools/shots.sh <empty-or-new-dir> [--size 910x512,1200x680] [--lang fr,en]
#                  [--side open,folded] [--mods 0,3,60] [--view mymods,store,...]
#                  [--no-build]
#
# Views: home mymods store fps share settings  sheet sheet-many sheet-pics viewer trash untested updates
#        whatsnew share-import  onboard0 onboard1 onboard2
#        resize-<page> (starts at 1920x1040, shrinks to the size asked)
#        hero (a hero tile clicked)  store-sheet-<GameBanana id>
# SHOTS_ASSETS=<app data>/assets copies the imported game fonts and portraits
# into the profiles: without it, captures use the fallback font.
# No visible window (KDE); a locked virtual screen would freeze the fades:
# dbus-run-session kwin_wayland --virtual --no-lockscreen \
#   --width 2560 --height 1440 --exit-with-session "tools/shots.sh ..."
# Everything lives under the given directory: fake game folder, HOME and XDG_*
# of every run. The real game and the real app data are never touched.
set -euo pipefail

usage() { sed -n '2,20p' "$0"; exit 2; }
[ $# -ge 1 ] || usage
OUT=$(realpath -m "$1"); shift

SIZES=860x480,910x512,1200x680,1366x768,1600x900,1920x1040,2560x1400
LANGS=fr,en
SIDES=open,folded
MODS=0,3,60
VIEWS=home,mymods,store,fps,share,settings,sheet,sheet-many,trash,untested,updates,whatsnew,share-import,onboard0,onboard1,onboard2
BUILD=1
while [ $# -gt 0 ]; do
  case $1 in
    --size) SIZES=$2; shift 2 ;;
    --lang) LANGS=$2; shift 2 ;;
    --side) SIDES=$2; shift 2 ;;
    --mods) MODS=$2; shift 2 ;;
    --view) VIEWS=$2; shift 2 ;;
    --no-build) BUILD=0; shift ;;
    *) usage ;;
  esac
done

for v in "$SIZES" "$LANGS" "$SIDES" "$MODS" "$VIEWS"; do
  case $v in *[!A-Za-z0-9_,x-]*) echo "refusing: bad value '$v'" >&2; exit 2 ;; esac
done

REAL_HOME=$(getent passwd "$(id -u)" | cut -d: -f6)
case $OUT in
  /|"$REAL_HOME"|"$REAL_HOME"/|"$HOME") echo "refusing: $OUT is not a scratch folder" >&2; exit 1 ;;
esac
if [ -e "$OUT" ] && [ -n "$(ls -A "$OUT" 2>/dev/null)" ] && [ ! -f "$OUT/.shots" ]; then
  echo "refusing: $OUT exists, is not empty and was not made by this tool" >&2; exit 1
fi
mkdir -p "$OUT" && touch "$OUT/.shots"

ROOT=$(cd "$(dirname "$0")/.." && pwd)
if [ "$BUILD" = 1 ]; then
  (cd "$ROOT" && nice -n 19 cargo build --locked -j 4)
fi
BIN=$ROOT/target/debug/cursed-apple-mod
[ -x "$BIN" ] || { echo "no debug binary at $BIN" >&2; exit 1; }
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)

# Profile template: <dir> <mod count> <lang> <folded 0|1> <with-settings 0|1>
make_profile() {
  python3 -I - "$@" <<'PY'
import json, os, struct, sys, zlib
base, count, lang, folded, with_settings, version = sys.argv[1:7]
count = int(count)
data = os.path.join(base, "data", "cursed-apple-mod")
os.makedirs(data, exist_ok=True)

def vpk(files):
    exts = {}
    for path in files:
        stem, ext = path.rsplit(".", 1)
        d, n = stem.rsplit("/", 1) if "/" in stem else (" ", stem)
        exts.setdefault(ext, {}).setdefault(d, []).append(n)
    tree = b""
    body = b""
    for ext, dirs in exts.items():
        tree += ext.encode() + b"\0"
        for d, names in dirs.items():
            tree += d.encode() + b"\0"
            for n in names:
                blob = b"x"
                tree += n.encode() + b"\0" + struct.pack("<IHHIIH", zlib.crc32(blob), 0, 0x7FFF, len(body), 1, 0xFFFF)
                body += blob
            tree += b"\0"
        tree += b"\0"
    tree += b"\0"
    return struct.pack("<IIIIIII", 0x55AA1234, 2, len(tree), len(body), 0, 0, 0) + tree + body

kinds = ["skin", "audio", "ui", "qol", "model", "map", "other"]
heroes = ["celeste", "deadman danny", "mo & krill", "nurse harrow", "grey talon", "lady geist", "haze", "abrams"]
names = [
    "Neon Samurai Yamato Full Retexture With Extra Long Title Nobody Reads",
    "Quiet footsteps", "HUD but readable even at the smallest sizes of the window",
    "Short", "Crimson Court Celeste Reskin (v2.3) [4K] by Somebody With A Long Name",
    "Minimap +", "Pocket", "The one with all the explosions replaced by confetti",
]
store = os.path.join(data, "store")
mods = []
for i in range(count):
    mid = "m%03d" % (i + 1)
    kind = kinds[i % 7]
    name = names[i % len(names)] + ("" if i < len(names) else " %d" % i)
    many = i == 1
    parts = 3 if many else 1
    vpks = []
    for p in range(parts):
        folder = os.path.join(store, mid)
        os.makedirs(folder, exist_ok=True)
        stored = os.path.join(folder, "pak%02d_dir.vpk" % (p + 1))
        files = ["models/heroes/h%d/part%d_%d.vmdl_c" % (i, p, k) for k in range(24 if many else 4)]
        open(stored, "wb").write(vpk(files))
        vpks.append({"stored": stored, "files": files})
    mods.append({
        "id": mid, "name": name, "kind": kind,
        "hero": heroes[i % len(heroes)] if kind in ("skin", "model", "audio") else None,
        "source": {"type": "local"}, "vpks": vpks,
        "enabled": i < (12 if count > 12 else count - 1), "order": i + 1, "image": None,
    })
index = {"mods": mods, "slots": {}, "profiles": [{"name": "Principal", "enabled": [m["id"] for m in mods if m["enabled"]]}], "active": 0}
json.dump(index, open(os.path.join(data, "library.json"), "w"))
if with_settings == "1":
    json.dump({"language": lang, "sidebar_folded": folded == "1", "last_seen": version,
               "last_build": "1", "tested_build": 0, "warned_build": "1"},
              open(os.path.join(data, "settings.json"), "w"))
share = {"format": "cursed-apple-mod", "version": 1,
         "mods": [{"gb_mod_id": 100 + i, "file_ids": [1], "name": names[i % len(names)], "kind": kinds[i % 7],
                   "hero": None, "enabled": True, "order": i + 1} for i in range(8)],
         "cfg": {"preset": "balanced", "custom": [], "community": None}}
json.dump(share, open(os.path.join(base, "share.cursed"), "w"))
PY
}

# One run: <template> <name> <size> <view> <png>
capture() {
  local tpl=$1 size=$3 view=$4 png=$5 run page=0 wait=3
  run=$(mktemp -d "$OUT/run.XXXXXX")
  cp -a "$tpl/." "$run/"
  mkdir -p "$run/home" "$run/cache" "$run/config" "$run/game/game/citadel/addons"
  : > "$run/game/game/citadel/gameinfo.gi"
  local -a extra=()
  case $view in
    home) page=0 ;; mymods) page=1 ;; store) page=2; wait=9 ;; fps) page=3 ;;
    share) page=4 ;; settings) page=5 ;;
    # Clicks the first hero tile (Abrams): its x depends on the sidebar.
    hero) page=1; extra=(CURSED_INPUT="2:c:$([ "$CUR_SIDE" = folded ] && echo 150 || echo 304),100") ;;
    sheet) page=1; extra=(CURSED_OPEN=mod:m001) ;;
    # A GameBanana mod's store sheet, by its id (network).
    store-sheet-*) page=2; wait=12; extra=(CURSED_OPEN=store:${view#store-sheet-}) ;;
    sheet-many) page=1; extra=(CURSED_OPEN=files:m002) ;;
    sheet-pics) page=1; extra=(CURSED_OPEN=pics:m001) ;;
    # The sheet's picture clicked: its centre, from the sheet's own layout.
    viewer) page=1; extra=(CURSED_OPEN=pics:m001 CURSED_INPUT="2:c:$(python3 -I -c 'import sys
w,h=map(int,sys.argv[1].split("x"));pw=min(w-64,980);ph=min(h-56,620);gw=min(pw*0.48,520)
print("%d,%d"%((w-pw)/2+24+gw/2,(h-ph)/2+24+gw*9/32))' "$size")") ;;
    trash) page=1; extra=(CURSED_OPEN=trash) ;;
    untested) extra=(CURSED_OPEN=untested) ;;
    updates) extra=(CURSED_OPEN=updates) ;;
    whatsnew) extra=(CURSED_OPEN=whatsnew) ;;
    share-import) page=4; extra=(CURSED_IMPORT="$run/share.cursed") ;;
    onboard*) extra=(CURSED_ONBOARD="${view#onboard}") ;;
    # Starts big, shrinks to the size asked: compare with a fresh start at that size.
    resize-*) page=${view#resize-}; case $page in home) page=0 ;; mymods) page=1 ;; store) page=2; wait=12 ;; fps) page=3 ;; share) page=4 ;; settings) page=5 ;; esac
              extra=(CURSED_INPUT="1:r:${size%x*},${size#*x}") ;;
  esac
  # Guard: nothing below may point outside this run folder.
  for v in "$run/home" "$run/data" "$run/cache" "$run/config" "$run/game"; do
    case $v in "$OUT"/run.*) ;; *) echo "unsafe path $v" >&2; exit 1 ;; esac
  done
  mkdir -p "$(dirname "$png")"
  # Bigger than the screen: render at 0.75 so the logical size is really reached.
  local scale=1 start=$size; [ "${size%x*}" -gt 1920 ] && scale=0.75
  case $view in resize-*) start=1920x1040 ;; esac
  env SLINT_SCALE_FACTOR=$scale HOME="$run/home" XDG_DATA_HOME="$run/data" XDG_CACHE_HOME="$run/cache" \
      XDG_CONFIG_HOME="$run/config" CURSED_GAME_DIR="$run/game" \
      CURSED_PAGE=$page CURSED_SIZE=${start:-$size} CURSED_WAIT=$wait CURSED_SNAPSHOT="$png" \
      "${extra[@]}" timeout 90 nice -n 19 "$BIN" >"$run/out.log" 2>&1 \
    || echo "  (exit $? : see $png.log)" >&2
  [ -f "$png" ] || cp "$run/out.log" "$png.log"
  if [ -f "$png" ]; then
    local got want
    got=$(python3 -I -c 'import struct,sys;d=open(sys.argv[1],"rb").read(24);print("%dx%d"%struct.unpack(">II",d[16:24]))' "$png")
    want=$(python3 -I -c 'import sys;w,h=sys.argv[1].split("x");k=float(sys.argv[2]);print("%dx%d"%(round(int(w)*k),round(int(h)*k)))' "$size" "$scale")
    if [ "$got" != "$want" ]; then echo "  SIZE MISMATCH $png: got $got, wanted $want" >&2; mv "$png" "$png.wrongsize"; MISMATCH=$((MISMATCH + 1)); fi
  fi
  rm -rf "$run"
}

n=0; MISMATCH=0
IFS=, read -ra A_SIZES <<<"$SIZES"; IFS=, read -ra A_LANGS <<<"$LANGS"
IFS=, read -ra A_SIDES <<<"$SIDES"; IFS=, read -ra A_MODS <<<"$MODS"; IFS=, read -ra A_VIEWS <<<"$VIEWS"
for count in "${A_MODS[@]}"; do
 for lang in "${A_LANGS[@]}"; do
  for side in "${A_SIDES[@]}"; do
   tpl="$OUT/tpl-$count-$lang-$side"; fresh="$OUT/tpl-$count-$lang-$side-first"
   rm -rf "$tpl" "$fresh"
   make_profile "$tpl" "$count" "$lang" "$([ "$side" = folded ] && echo 1 || echo 0)" 1 "$VERSION"
   # The player sees the game's fonts, whose metrics differ from the fallback's.
   if [ -n "${SHOTS_ASSETS:-}" ]; then cp -r "$SHOTS_ASSETS" "$tpl/data/cursed-apple-mod/assets"; fi
   # First launch: no settings.json (onboarding); language through the system.
   make_profile "$fresh" "$count" "$lang" 0 0 "$VERSION"
   for size in "${A_SIZES[@]}"; do
    w=${size%x*}
    # Under 1000 px the sidebar folds itself: the open variant would be a duplicate.
    if [ "$side" = open ] && [ "$w" -lt 1000 ]; then continue; fi
    for view in "${A_VIEWS[@]}"; do
     # Pages without mods content are only useful once per profile size.
     case $view in onboard*) src=$fresh ;; *) src=$tpl ;; esac
     if [ "${view#onboard}" != "$view" ] && { [ "$count" != 0 ] || { [ "$side" = open ] && [ "$w" -lt 1000 ]; } || { [ "$side" = folded ] && [ "$w" -ge 1000 ]; }; }; then continue; fi
     if [ "$view" = sheet ] || [ "$view" = sheet-many ] || [ "$view" = sheet-pics ] || [ "$view" = viewer ]; then
       [ "$count" != 0 ] || continue
       [ "$view" = sheet ] || [ "$count" -ge 2 ] || continue
     fi
     png="$OUT/shots/$count-mods/$lang-$side/$size-$view.png"
     n=$((n + 1)); echo "[$n] $png"
     CUR_SIDE=$side LANGUAGE=$lang LC_ALL=$lang.UTF-8 capture "$src" x "$size" "$view" "$png"
    done
   done
  done
 done
done
echo "done: $n captures under $OUT/shots, $MISMATCH with a wrong size"
[ "$MISMATCH" = 0 ]
