#!/usr/bin/env bash
#
# Stages one folder holding every program this platform can build, as KaraokeMachine's
# `tools/dist/bin.sh` does.
#
#   tools/dist/bin.sh                  # build the release, then gather it into dist/bin{,-console}/
#   tools/dist/bin.sh --no-build       # gather what target/release already holds; build nothing
#   tools/dist/bin.sh --zip            # also produce a versioned archive of each folder
#   tools/dist/bin.sh --no-midi        # the app without MIDI out and in
#   tools/dist/bin.sh --no-desktop     # the Package Builder and the song library without their windows
#   tools/dist/bin.sh -v               # watch the build; quiet is the default
#
#   dist/bin/<platform>/           the windowed form of anything that has one, and pm-pack
#   dist/bin-console/<platform>/   the console form of anything that has one, and pm-pack
#
# **A program with a window has two forms on Windows and macOS**, as in KaraokeMachine. `bin/` holds
# the one you double-click and `bin-console/` the one you type, which prints `--help` and the log.
# Windows spells the pair as two executables: a GUI-subsystem one, which opens no console beside its
# window, and a `-console` twin. macOS spells it as an `.app`, made by
# tools/platform/macos/app-bundle.sh, and the bare executable it wraps. On Linux there is no pair,
# so both folders hold the same executables. `--no-desktop` gives the Package Builder and the song
# library no window, and so no `.app`.
#
# **Much smaller than KaraokeMachine's**, because PianoMachine's programs carry everything they need
# inside them: the General MIDI bank (`pm-bank`), the pages and SDL (linked
# statically). So there is nothing to gather but the executables and the licenses: no `assets/`, no
# libraries, and no per-product release folders to gather from; this builds once and copies.
#
# **The folders carry no version, and the archives do**: `dist/bin/windows` is where the current
# build is kept, and the number belongs on the thing handed over.
#
# Only `cargo`, `rustc`, `git` and what Git Bash brings are assumed, as KaraokeMachine's Taskfile
# rule says; run through `task dist:bin`, which finds Git Bash on Windows.

set -euo pipefail

cd "$(dirname "$0")/../.."

BUILD=1
ZIP=0
MIDI=1
DESKTOP=1
VERBOSE=0
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    --zip) ZIP=1 ;;
    --no-midi) MIDI=0 ;;
    --no-desktop) DESKTOP=0 ;;
    -v | --verbose) VERBOSE=1 ;;
    *)
      echo "usage: tools/dist/bin.sh [--no-build] [--no-midi] [--no-desktop] [--zip] [-v]" >&2
      exit 2
      ;;
  esac
done

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN* | Windows_NT) PLATFORM=windows EXT=.exe ;;
  Darwin) PLATFORM=macos EXT= ;;
  *) PLATFORM=linux EXT= ;;
esac

# The desktop window (tao + wry) exists on Windows and macOS only: on Linux `wry` would link
# libwebkit2gtk at load time, and the tools open the default browser instead.
if [ "$PLATFORM" = linux ]; then DESKTOP=0; fi

TARGET_DIR="${CARGO_TARGET_DIR:-target}/release"
VERSION="$(cargo pkgid -p pianomachine)"
VERSION="${VERSION##*#}"
VERSION="${VERSION##*@}"
TRIPLE="$(rustc -vV | while read -r k v; do if [ "$k" = "host:" ]; then echo "$v"; fi; done)"

# -- build ------------------------------------------------------------------------------------------

FEATURES=()
if [ "$MIDI" -eq 1 ]; then FEATURES+=(pianomachine/midi); fi
if [ "$DESKTOP" -eq 1 ]; then FEATURES+=(pm-package-builder/desktop); fi

if [ "$BUILD" -eq 1 ]; then
  args=(build --release --locked -p pianomachine -p pm-pack -p pm-package-builder)
  if [ "${#FEATURES[@]}" -gt 0 ]; then
    args+=(--features "$(IFS=,; echo "${FEATURES[*]}")")
  fi
  quiet=()
  if [ "$VERBOSE" -eq 0 ]; then quiet=(-q); fi
  echo "dist-bin: building $VERSION for $TRIPLE${FEATURES:+ (${FEATURES[*]})}"
  # SDL3's CMake build still declares an old minimum; newer CMake refuses it without this.
  CMAKE_POLICY_VERSION_MINIMUM="${CMAKE_POLICY_VERSION_MINIMUM:-3.5}" cargo "${args[@]}" "${quiet[@]+"${quiet[@]}"}"
  # **The song library on its own, with `--features desktop`**: it names itself as a dev-dependency
  # (for `testing`), so `pm-library/desktop` would name that dev-dependency's feature, which a build
  # without tests drops, and its console twin would not be built.
  library=(build --release --locked -p pm-library)
  if [ "$DESKTOP" -eq 1 ]; then library+=(--features desktop); fi
  echo "dist-bin: building pm-library$([ "$DESKTOP" -eq 1 ] && printf ' (desktop)')"
  CMAKE_POLICY_VERSION_MINIMUM="${CMAKE_POLICY_VERSION_MINIMUM:-3.5}" cargo "${library[@]}" "${quiet[@]+"${quiet[@]}"}"
fi

# -- gather -----------------------------------------------------------------------------------------

BIN="dist/bin/$PLATFORM"
CONSOLE="dist/bin-console/$PLATFORM"
rm -rf "$BIN" "$CONSOLE"
mkdir -p "$BIN" "$CONSOLE"

# Copies the built executable <name> into <folder> as <as>, or fails saying what is missing.
place() { # <name> <folder> [<as>]
  local from="$TARGET_DIR/$1$EXT"
  if [ ! -f "$from" ]; then
    echo "dist-bin: $from is not built; run without --no-build." >&2
    exit 1
  fi
  cp "$from" "$2/${3:-$1}$EXT"
}

# <program> <has a windowed form here: 1 or 0>
PROGRAMS=()
BUNDLED=()
gather() {
  local program="$1" twin="$2"
  PROGRAMS+=("$program")
  if [ "$PLATFORM" = windows ] && [ "$twin" -eq 1 ]; then
    place "$program" "$BIN"
    place "$program-console" "$CONSOLE"
  elif [ "$PLATFORM" = macos ] && [ "$twin" -eq 1 ]; then
    # The `.app` goes into bin/ below, once app-bundle.sh has made it from this one.
    place "$program" "$CONSOLE"
    BUNDLED+=("$program")
  else
    place "$program" "$BIN"
    place "$program" "$CONSOLE"
  fi
}

gather pianomachine 1
gather pm-package-builder "$DESKTOP"
# The song library: an icon in the bar and a window on Windows and macOS, headless on Linux.
gather pm-library "$DESKTOP"
gather pm-pack 0

# app-bundle.sh makes every bundle into dist/macos, from the executables in bin-console/, and signs
# them (with PM_SIGN_IDENTITY when set, else ad hoc). The .pkg is built from the same bundles.
if [ "${#BUNDLED[@]}" -gt 0 ]; then
  if [ "$VERBOSE" -eq 1 ]; then
    bash tools/platform/macos/app-bundle.sh --no-build -v
  else
    bash tools/platform/macos/app-bundle.sh --no-build >/dev/null
  fi
  . tools/dist/common.sh
  for program in "${BUNDLED[@]}"; do
    ditto "dist/macos/$(dist_program_title "$program").app" "$BIN/$(dist_program_title "$program").app"
  done
fi

for dir in "$BIN" "$CONSOLE"; do
  cp LICENSE "$dir/LICENSE.txt"
  # The bank is compiled into every program that plays, so its terms travel with them.
  cp crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt "$dir/LICENSE-GeneralUser-GS.txt"
done

# The README of each folder. <folder> <console: 1 or 0>
readme() {
  local dir="$1" console="$2" exe line title
  {
    echo "PianoMachine $VERSION -- every program, in one folder"
    title="PianoMachine $VERSION -- every program, in one folder"
    echo "${title//?/=}"
    echo
    echo "Learn to play songs from MIDI and KAR files, on any instrument, alone or in a band rehearsal."
    echo
    echo "What is here"
    echo "------------"
    echo
    for exe in "$dir"/*"$EXT"; do
      exe="$(basename "$exe")"
      case "$exe" in
        "Piano Machine.app") line="the app: the song browser, and a song's falling notes over a keyboard" ;;
        "PM Package Builder.app") line="the Package Builder: curate a folder of MIDI and KAR files into .pmpkg packages" ;;
        "PM Library.app") line="the song library: one computer's packages for every PianoMachine at home" ;;
        pianomachine*) line="the app: the song browser, and a song's falling notes over a keyboard" ;;
        pm-package-builder*) line="the Package Builder: curate a folder of MIDI and KAR files into .pmpkg packages" ;;
        pm-library*) line="the song library: one computer's packages for every PianoMachine at home" ;;
        pm-pack*) line="the command line over specs: build, score and describe .pmpkg packages" ;;
        *) continue ;;
      esac
      printf '    %-34s %s\n' "$exe" "$line"
    done
    echo
    if [ "$PLATFORM" = windows ]; then
      if [ "$console" -eq 1 ]; then
        echo "These are the console forms: each prints to the terminal that started it, so --help"
        echo "and the log work. The forms to double-click, with no console beside their window,"
        echo "are in the bin folder."
      else
        echo "These are the forms to double-click: no console opens beside their window, and so"
        echo "--help prints nowhere. The forms to type, which print, are in the bin-console folder."
      fi
      echo
    elif [ "$PLATFORM" = macos ] && [ "${#BUNDLED[@]}" -gt 0 ]; then
      if [ "$console" -eq 1 ]; then
        echo "These are the commands to type: each prints to the terminal that started it, so"
        echo "--help and the log work. The apps to double-click are in the bin folder."
      else
        echo "The .app bundles are the forms to double-click, with a Dock icon; drag them into"
        echo "Applications if you like. The commands to type, which print --help and the log,"
        echo "are in the bin-console folder."
      fi
      echo
    fi
    echo "Nothing needs installing: the instrument bank and the pages are inside the programs."
    echo "Delete the folder to remove them; your packages and settings are kept in your user"
    echo "folder, not here."
    echo
    echo "PianoMachine is under the terms in LICENSE.txt. The bundled GeneralUser GS bank is"
    echo "under LICENSE-GeneralUser-GS.txt."
  } >"$dir/README.txt"
}
readme "$BIN" 0
readme "$CONSOLE" 1

echo "dist-bin: ${PROGRAMS[*]} gathered into $BIN and $CONSOLE"

# -- the archives, if asked for ---------------------------------------------------------------------

# Archives <folder> as <name>.zip (Windows, with its own tar.exe) or <name>.tar.gz (elsewhere), with
# one top folder <name> inside, so unpacking it never spills files into the current folder.
archive() { # <folder> <name>
  local dir="$1" name="$2" parent stage
  parent="$(dirname "$dir")"
  stage="$parent/$name"
  rm -rf "$stage" "$parent/$name.zip" "$parent/$name.tar.gz"
  cp -R "$dir" "$stage"
  if [ "$PLATFORM" = windows ]; then
    # Git Bash's tar is GNU tar, which writes no zip; Windows' own is bsdtar, which does.
    "$(cygpath "$SYSTEMROOT")/System32/tar.exe" -a -c -f "$parent/$name.zip" -C "$parent" "$name"
    echo "dist-bin: wrote $parent/$name.zip"
  else
    tar -czf "$parent/$name.tar.gz" -C "$parent" "$name"
    echo "dist-bin: wrote $parent/$name.tar.gz"
  fi
  rm -rf "$stage"
}

if [ "$ZIP" -eq 1 ]; then
  archive "$BIN" "pianomachine-bin-$VERSION-$TRIPLE"
  archive "$CONSOLE" "pianomachine-bin-console-$VERSION-$TRIPLE"
fi
