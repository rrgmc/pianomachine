#!/usr/bin/env bash
#
# Stages the Android apps' assets into ports/machine/android/app/src/main/assets/, which Gradle
# packages into both APKs. Copied from KaraokeMachine's tools/port/machine/android/assets.sh, with
# the font in place of its asset tree, remote page and ffmpeg license.
#
#   tools/port/machine/android/assets.sh
#
# **Only a font**, DejaVu Sans, the one the iOS build stages: pinned and fetched by
# tools/port/font.sh, the same checksums and the same cache. The General MIDI bank is compiled in.
#
# What it writes, the contract with the app's `androidassets`:
#
#   fonts/DejaVuSans.ttf
#   fonts/DejaVuSans-LICENSE.txt
#   MANIFEST                       one `size<TAB>path` line per file above, sorted; written last
#
# Android assets are not files on the device: they are inside the APK. `androidassets` unpacks them
# into the app's own folder on the first start, reading them through SDL (`SDL_IOFromFile` falls
# back to the APK's assets for a relative path). SDL can open an asset but not list a folder, so
# the MANIFEST says what is there; the sizes make a changed file unpack again even when the set of
# names has not changed.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/font.sh
DIST_SCRIPT=assets

DEST=ports/machine/android/app/src/main/assets

font_fetch || exit 1

rm -rf "$DEST"
mkdir -p "$DEST/fonts"
cp "$FONT_FILE" "$DEST/fonts/DejaVuSans.ttf"
cp "$FONT_LICENSE_FILE" "$DEST/fonts/DejaVuSans-LICENSE.txt"
tools/dist/samples.sh "$DEST/samples/sample-songs.pmpkg"

# -- the manifest, last ---------------------------------------------------------------------------
#
# `size<TAB>path`, sorted, so the file is stable and a diff means something changed. `wc -c` rather
# than `stat`, whose size flag differs between GNU and BSD. `LC_ALL=C` so the order is bytes, the
# same on every machine. Written beside the folder and moved in, so a MANIFEST is never half there.
(
  cd "$DEST"
  find . -type f ! -name MANIFEST | sed 's|^\./||' | LC_ALL=C sort | while IFS= read -r p; do
    printf '%s\t%s\n' "$(wc -c <"$p" | tr -d ' ')" "$p"
  done
) >"$DEST.MANIFEST"
mv "$DEST.MANIFEST" "$DEST/MANIFEST"

dist_step "staged the assets into $DEST"
while IFS=$'\t' read -r size path; do
  dist_detail "$(printf '%10s  %s' "$size" "$path")"
done <"$DEST/MANIFEST"
