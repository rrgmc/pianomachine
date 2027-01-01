#!/usr/bin/env bash
#
# Draws the README's eleven pictures in docs/images, on any machine with the toolchain (`task screenshots`):
#
#   song.png             a song in two lanes, with the Parts panel
#   practice.png         practicing at 75% with a loop, the metronome and the drum pads
#   all-parts-grid.png   every part in its own box
#   chords.png           the tune on one lane, its chords falling as keyboard diagrams on another
#   guitar.png           the same chords as frets on a guitar's strings, onto a chord box
#   staff.png            the tune and strings on a grand staff, over the bass on falling keys
#   lanes.png            three lanes arranged in boxes (melody, strings and drums), with the Lanes panel
#   band.png             a band's rehearsal: a lane each for the singer, the keys, the guitar and the
#                        bass, and the drums played by the app
#   sheet.png            the lyrics as a chord sheet: the words with the chords over them
#   song-list.png        the song list
#   pocket.png           the compact layout's two lanes, the tune and the bass, on an iPhone in portrait
#
# The songs are tools/dev/screenshots/: public-domain tunes written for these pictures as small
# MIDI files, and the pm-pack spec that makes them the "Sample songs" package, which the iOS and
# Android apps carry too (tools/dist/samples.sh); sheet.json packs the chord sheet's song alone, as
# a package opens at its first. Nothing of anyone's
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

# No window, so a screen of double density (a Mac's) draws them at the same size as any other.
export SDL_VIDEO_DRIVER=dummy
export PM_DATA="$work/data" PM_PACKAGES= PM_SETTINGS= PM_VIEWS= PM_PACKAGE_BUILDER_RECENT=
# The bundled bank, named: with none chosen, the song list would say so over the songs.
bank=crates/playback/pm-bank/assets/GeneralUser-GS.sf2
app="$target/release/pianomachine"
pkg="$work/pkgs/demo.pmpkg"
shot() { "$app" --screenshot "$out/$1" --locale en --soundfont "$bank" "${@:2}"; }

shot song.png --at 15 --every off --lane A:1 --lane B:3 \
    --lane-name "A:Right hand" --lane-name "B:Left hand" --panel parts "$pkg"
shot practice.png --at 9 --every off --part 1 --speed 75 --loop 5,15 --metronome --drums \
    --panel practice "$pkg"
shot all-parts-grid.png --at 22 --every on --panel none "$pkg"
# Lane B finds the chords in the song's parts together: the strings and the bass, heard under it.
shot chords.png --at 15 --every off --lane A:1 --lane-type B:detected \
    --lane-name "A:Melody" --lane-name "B:Chords" --panel none "$pkg"
shot guitar.png --at 5 --every off --lane A:1 --lane-type B:detected --lane-instrument B:guitar \
    --lane-name "A:Melody" --lane-name "B:Guitar" --panel none "$pkg"
shot staff.png --at 15 --every off --lane A:1,3 --lane-instrument A:staff --lane-clef A:grand \
    --lane-name "A:Grand staff" --lane B:2 --lane-name "B:Bass" --layout "A/B" --panel none "$pkg"
shot lanes.png --at 15 --every off --lane A:1 --lane B:3 --lane C:5 \
    --lane-name "A:Melody" --lane-name "B:Strings" --lane-name "C:Drums" \
    --layout "A|(B/C)" --panel lanes "$pkg"
# The keys and the bass are played (I play), so they are silent; nobody plays the drums, so the app
# does, and they light their pads. At 17.53 s a hit lands and the guitar's chord changes.
shot band.png --at 17.53 --every off --parts-band off --lane-type A:lyrics \
    --lane-type B:detected --lane-instrument B:guitar \
    --lane C:1 --lane-instrument C:staff --lane-clef C:treble --lane D:2 --lane E:5 --i-play C,D \
    --lane-name "A:Singer" --lane-name "B:Guitar" --lane-name "C:Keys" --lane-name "D:Bass" \
    --lane-name "E:Drums" --layout "A:24/(C:36/(B:30|(D:43|E)))" --panel none "$pkg"
"$target/release/pm-pack" build tools/dev/screenshots/sheet.json "$work/sheet.pmpkg" >/dev/null
shot sheet.png --at 9.9 --every off --parts-band off --lane-type A:lyrics --lane-instrument A:sheet \
    --lane-name "A:Chord sheet" --panel none "$work/sheet.pmpkg"
shot song-list.png --packages "$work/pkgs"
# The app at an iPhone's size, in the compact layout: lane A has 1, the
# tune, and lane B 2, the bass.
shot pocket.png --phone portrait --at 15 --every off --lane A:1 --lane B:2 --panel none "$pkg"

echo "drew song.png, practice.png, all-parts-grid.png, chords.png, guitar.png, staff.png, lanes.png, band.png, sheet.png, song-list.png and pocket.png in $out"
