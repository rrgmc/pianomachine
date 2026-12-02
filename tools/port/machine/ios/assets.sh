#!/usr/bin/env bash
#
# Stages the iOS app's assets into ports/machine/ios/PianoMachine/assets/, which project.yml copies
# whole into the bundle, beside the executable. Copied from KaraokeMachine's
# tools/port/machine/ios/assets.sh, cut down to what PianoMachine needs.
#
#   tools/port/machine/ios/assets.sh
#
# **Only a font.** The General MIDI bank is compiled into the app (`pm-bank`), so the bundle needs
# no SoundFont. What it does need is a font: `pm-display` finds the desktop's by path, and iOS keeps
# its own at paths it does not document. So the bundle carries DejaVu Sans, the face KaraokeMachine's
# iOS app and Linux tarball carry, pinned and checked, with its license beside it.
#
# The download is cached in ${XDG_CACHE_HOME:-~/.cache}/pianomachine, so it happens once a machine.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=assets

DEST=ports/machine/ios/PianoMachine/assets
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/pianomachine/fonts"

# KaraokeMachine's pin (tools/setup/fetch-assets.sh): the archive and each member are checked apart,
# so the second check says `tar` took the file this pin means.
FONT_VER="2.37"
FONT_ARCHIVE="dejavu-fonts-ttf-$FONT_VER.tar.bz2"
FONT_URL="https://github.com/dejavu-fonts/dejavu-fonts/releases/download/version_2_37/$FONT_ARCHIVE"
FONT_ARCHIVE_DIGEST="fa9ca4d13871dd122f61258a80d01751d603b4d3ee14095d65453b4e846e17d7"
FONT_MEMBER="dejavu-fonts-ttf-$FONT_VER/ttf/DejaVuSans.ttf"
FONT_DIGEST="7da195a74c55bef988d0d48f9508bd5d849425c1770dba5d7bfc6ce9ed848954"
FONT_LIC_MEMBER="dejavu-fonts-ttf-$FONT_VER/LICENSE"
FONT_LIC_DIGEST="7a083b136e64d064794c3419751e5c7dd10d2f64c108fe5ba161eae5e5958a93"

digest() { shasum -a 256 "$1" | cut -d' ' -f1; }

# Fails unless `file` has `want` as its SHA-256.
check() {
  local file="$1" want="$2" got
  got="$(digest "$file")"
  if [ "$got" != "$want" ]; then
    echo "$DIST_SCRIPT: $file has SHA-256 $got, not $want" >&2
    exit 1
  fi
}

font="$CACHE/DejaVuSans-$FONT_VER.ttf"
license="$CACHE/DejaVuSans-$FONT_VER-LICENSE.txt"
if [ ! -f "$font" ] || [ "$(digest "$font")" != "$FONT_DIGEST" ] \
  || [ ! -f "$license" ] || [ "$(digest "$license")" != "$FONT_LIC_DIGEST" ]; then
  dist_step "fetching DejaVu Sans $FONT_VER"
  mkdir -p "$CACHE"
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  curl -fsSL -o "$work/$FONT_ARCHIVE" "$FONT_URL"
  check "$work/$FONT_ARCHIVE" "$FONT_ARCHIVE_DIGEST"
  tar -xjf "$work/$FONT_ARCHIVE" -C "$work" "$FONT_MEMBER" "$FONT_LIC_MEMBER"
  check "$work/$FONT_MEMBER" "$FONT_DIGEST"
  check "$work/$FONT_LIC_MEMBER" "$FONT_LIC_DIGEST"
  cp "$work/$FONT_MEMBER" "$font"
  cp "$work/$FONT_LIC_MEMBER" "$license"
fi

rm -rf "$DEST"
mkdir -p "$DEST/fonts"
# The name `pm-display`'s iOS candidate looks for (crates/playback/pm-display/src/text.rs).
cp "$font" "$DEST/fonts/DejaVuSans.ttf"
cp "$license" "$DEST/fonts/DejaVuSans-LICENSE.txt"
dist_step "staged the font into $DEST"
