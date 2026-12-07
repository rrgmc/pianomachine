#!/usr/bin/env bash
#
# Stages the iOS app's assets into ports/machine/ios/PianoMachine/assets/, which project.yml copies
# whole into the bundle, beside the executable. Copied from KaraokeMachine's
# tools/port/machine/ios/assets.sh, cut down to what PianoMachine needs.
#
#   tools/port/machine/ios/assets.sh
#
# **Only a font**, DejaVu Sans, pinned and fetched by tools/port/font.sh, which says why; the
# Android build stages the same one.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/font.sh
DIST_SCRIPT=assets

DEST=ports/machine/ios/PianoMachine/assets

font_fetch || exit 1

rm -rf "$DEST"
mkdir -p "$DEST/fonts"
# The name `pm-display`'s iOS candidate looks for (crates/playback/pm-display/src/text.rs).
cp "$FONT_FILE" "$DEST/fonts/DejaVuSans.ttf"
cp "$FONT_LICENSE_FILE" "$DEST/fonts/DejaVuSans-LICENSE.txt"
dist_step "staged the font into $DEST"
