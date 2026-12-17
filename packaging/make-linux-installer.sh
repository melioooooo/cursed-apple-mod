#!/bin/sh
# Build the single-file Linux installer:
#   packaging/make-linux-installer.sh <binary> <version> <output.run>
# The output is packaging/installer-linux.sh (@VERSION@ replaced) followed by
# __CURSED_PAYLOAD__ and a tar.gz with the app, desktop entry, icon and
# uninstaller.
set -eu

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <binary> <version> <output.run>" >&2
  exit 2
fi
binary=$1
version=$2
output=$3
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if [ ! -f "$binary" ]; then
  echo "missing binary: $binary" >&2
  exit 1
fi
case "$version" in
  ''|*[!0-9A-Za-z.+-]*)
    echo "bad version: $version" >&2
    exit 1
    ;;
esac

tmp=$(mktemp -d "${TMPDIR:-/tmp}/cursed-installer.XXXXXX")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

cp "$binary" "$tmp/cursed-apple-mod"
chmod 755 "$tmp/cursed-apple-mod"
cp "$here/cursed-apple-mod.desktop" "$tmp/cursed-apple-mod.desktop"
cp "$here/cursed-apple-mod.svg" "$tmp/cursed-apple-mod.svg"
cp "$here/cursed-apple-mod-uninstall.sh" "$tmp/cursed-apple-mod-uninstall"
chmod 755 "$tmp/cursed-apple-mod-uninstall"
tar -czf "$tmp/payload.tgz" -C "$tmp" \
  cursed-apple-mod cursed-apple-mod.desktop cursed-apple-mod.svg cursed-apple-mod-uninstall

sed "s/@VERSION@/$version/g" "$here/installer-linux.sh" > "$tmp/header"
last=$(tail -n 1 "$tmp/header")
if [ "$last" != "__CURSED_PAYLOAD__" ]; then
  echo "installer-linux.sh must end with the __CURSED_PAYLOAD__ line" >&2
  exit 1
fi

mkdir -p "$(dirname -- "$output")"
cat "$tmp/header" "$tmp/payload.tgz" > "$output.tmp.$$"
chmod 755 "$output.tmp.$$"
mv -f "$output.tmp.$$" "$output"
bytes=$(wc -c < "$output" | tr -d ' ')
echo "built $output ($bytes bytes)"
