#!/usr/bin/env bash
#
# Draws the README's four pictures in docs/images, on any machine with the toolchain (`task screenshots`):
#
#   song.png             a song in two columns, with the Parts panel
#   practice.png         practicing at 75% with a loop, the metronome and the drum pads
#   all-parts-grid.png   every part in its own box
#   song-list.png        the song list
#
# The songs are tools/dev/screenshots/: public-domain tunes written for these pictures as small
# MIDI files, and the pm-pack spec that makes them the "Demo: Classics" package. Nothing of anyone's
# own shows: the app runs with a data folder of its own under the target folder, no package folders,
# settings or views, the repository's own bank and the English words.
#
# The PNGs come out the same bytes for the same screen, so a run that changes nothing leaves git
# clean, and one that changes something shows only the pictures that did.
#
#   tools/dev/screenshots.sh           build, then draw into docs/images
#   tools/dev/screenshots.sh OUT_DIR   draw somewhere else, to compare
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out=${1:-docs/images}
target=${CARGO_TARGET_DIR:-target}
work="$target/screenshots"

cargo build --release -q -p pianomachine -p pm-pack

rm -rf "$work"
mkdir -p "$work/pkgs" "$work/data" "$out"
"$target/release/pm-pack" build tools/dev/screenshots/demo.json "$work/pkgs/demo.pmpkg" >/dev/null

export PM_DATA="$work/data" PM_PACKAGES= PM_SETTINGS= PM_VIEWS= PM_PACKAGE_BUILDER_RECENT=
# The bundled bank, named: with none chosen, the song list would say so over the songs.
bank=crates/playback/pm-bank/assets/GeneralUser-GS.sf2
app="$target/release/pianomachine"
pkg="$work/pkgs/demo.pmpkg"
shot() { "$app" --screenshot "$out/$1" --locale en --soundfont "$bank" "${@:2}"; }

shot song.png --at 15 --every off --part 1,3 --columns 2 --column 1:1 --column 2:3 \
    --column-name "1:Right hand" --column-name "2:Left hand" --panel parts "$pkg"
shot practice.png --at 9 --every off --part 1 --speed 75 --loop 5,15 --metronome --drums \
    --panel practice "$pkg"
shot all-parts-grid.png --at 22 --every alone --panel none "$pkg"
shot song-list.png --packages "$work/pkgs"

echo "drew song.png, practice.png, all-parts-grid.png and song-list.png in $out"
