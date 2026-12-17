#!/bin/sh
# Rebuild packaging/cursed-apple-mod-icon.obj from packaging/cursed-apple-mod.ico.
# It is linked into the Windows binary (see build.rs) so Explorer, shortcuts
# and the taskbar show the app icon. Needs llvm-rc and llvm-cvtres.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/cursed-icon.XXXXXX")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

cp "$here/cursed-apple-mod.ico" "$tmp/app.ico"
printf '1 ICON "app.ico"\n' > "$tmp/app.rc"
(cd "$tmp" && llvm-rc /fo app.res app.rc && llvm-cvtres /machine:x64 /out:app.obj app.res)
mv -f "$tmp/app.obj" "$here/cursed-apple-mod-icon.obj"
bytes=$(wc -c < "$here/cursed-apple-mod-icon.obj" | tr -d ' ')
echo "built packaging/cursed-apple-mod-icon.obj ($bytes bytes)"
