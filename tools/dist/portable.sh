#!/usr/bin/env bash
#
# Stages the portable copy: every program in one folder, archived, to unpack anywhere and run with
# nothing installed. KaraokeMachine's tools/dist/portable.sh, for PianoMachine's programs.
#
#   tools/dist/portable.sh               # stage with tools/dist/bin.sh, then archive
#   tools/dist/portable.sh --no-build    # archive what dist/bin/<platform> already holds
#   tools/dist/portable.sh --from DIR    # archive the gathered folder DIR (the Linux container's)
#   tools/dist/portable.sh -v
#
#   -> dist/portable/windows/pianomachine-portable-<version>-windows-x86_64.zip
#   -> dist/portable/linux/pianomachine-portable-<version>-linux-<arch>.tar.gz
#
# **Windows and Linux only**: a macOS program is an `.app` in /Applications, and a bundle cannot
# keep files beside itself. On Linux the build happens in the Debian image, so the folder runs on
# that distribution's glibc and newer: without --from this hands over to
# tools/platform/linux/portable.sh, which builds there and comes back here with --from.
#
# **On Windows the folder holds both forms of each windowed program**: the one to double-click, with
# no console beside its window, and its `-console` twin, which prints, for `--help` and the log.
#
# **The song library rides along**, as KaraokeMachine's portable copies carry km-library: with its
# icon in the bar and its window on Windows, headless on Linux. It is the one program here that is
# meant to keep running, so the README says how it is started and stopped.
#
# **What is portable is the programs, not your files.** PianoMachine has no portable mode yet: the
# programs keep packages, the downloaded bank and their settings in your user profile as an installed
# copy does, and the README says so. A copy registers no file type until `--register` is run.

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/dist/common.sh
DIST_SCRIPT=portable

BUILD=1
FROM=""
ARGS=("$@")
while [ $# -gt 0 ]; do
  case "$1" in
    --no-build) BUILD=0 ;;
    --from)
      shift
      [ $# -gt 0 ] || {
        echo "portable: --from needs a folder" >&2
        exit 2
      }
      FROM="$1"
      BUILD=0
      ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    -h | --help)
      echo "usage: tools/dist/portable.sh [--no-build] [--from <folder>] [-v]"
      exit 0
      ;;
    *)
      echo "portable: unknown option $1" >&2
      exit 2
      ;;
  esac
  shift
done

PLATFORM="$(dist_platform)"
case "$PLATFORM" in
  windows | linux) ;;
  *)
    echo "portable: no portable copy on $PLATFORM; the .pkg is the carrier there." >&2
    exit 1
    ;;
esac
if [ "$PLATFORM" = linux ] && [ -z "$FROM" ]; then
  exec tools/platform/linux/portable.sh "${ARGS[@]+"${ARGS[@]}"}"
fi
EXT=""
[ "$PLATFORM" = windows ] && EXT=".exe"

if [ "$BUILD" -eq 1 ]; then
  args=()
  if dist_verbose; then args=(-v); fi
  dist_step "staging every program"
  dist_run "bin.sh" bash tools/dist/bin.sh "${args[@]+"${args[@]}"}"
fi

BIN="${FROM:-dist/bin/$PLATFORM}"
CONSOLE="dist/bin-console/$PLATFORM"
PROGRAMS=("${DIST_PROGRAMS[@]}" "${DIST_LIBRARY_PROGRAMS[@]}")
# The programs with a console twin on Windows: those with a window there.
TWINNED=("${DIST_GUI_PROGRAMS[@]}" "${DIST_LIBRARY_PROGRAMS[@]}")
for program in "${PROGRAMS[@]}"; do
  if [ ! -f "$BIN/$program$EXT" ]; then
    echo "portable: $BIN/$program$EXT is not staged; run tools/dist/bin.sh first." >&2
    exit 1
  fi
done

VERSION="$(dist_version)"
NAME="pianomachine-portable-$VERSION-$PLATFORM-$(dist_arch)"
PARENT="dist/portable/$PLATFORM"
OUT="$PARENT/$NAME"
dist_step "staging $OUT"
rm -rf "$OUT" "$PARENT/$NAME.zip" "$PARENT/$NAME.tar.gz"
mkdir -p "$OUT"
for program in "${PROGRAMS[@]}"; do
  cp "$BIN/$program$EXT" "$OUT/"
done
cp "$BIN"/LICENSE*.txt "$OUT/"
twins=0
if [ "$PLATFORM" = windows ] && [ -z "$FROM" ]; then
  for program in "${TWINNED[@]}"; do
    if [ -f "$CONSOLE/$program-console$EXT" ]; then
      cp "$CONSOLE/$program-console$EXT" "$OUT/"
      twins=$((twins + 1))
    fi
  done
  if [ "$twins" -ne "${#TWINNED[@]}" ]; then
    echo "portable: $CONSOLE holds $twins of the ${#TWINNED[@]} console twins; run tools/dist/bin.sh." >&2
    exit 1
  fi
fi

if [ "$PLATFORM" = windows ]; then
  ROOT='%APPDATA%\PianoMachine'
  RUN='pianomachine.exe'
  REGISTER='pianomachine-console --register'
  BUILDER_REGISTER='pm-package-builder-console --register'
  LIBRARY_RUN='pm-library.exe'
  LIBRARY_DATA='%APPDATA%\PianoMachine Library'
else
  # Printed for the reader, who expands the tilde.
  # shellcheck disable=SC2088
  ROOT='~/.local/share/pianomachine'
  RUN='./pianomachine'
  REGISTER='./pianomachine --register'
  BUILDER_REGISTER='./pm-package-builder --register'
  LIBRARY_RUN='./pm-library'
  # shellcheck disable=SC2088
  LIBRARY_DATA='~/.local/share/pianomachine-library'
fi

{
  title="PianoMachine $VERSION -- a portable copy"
  echo "$title"
  echo "${title//?/=}"
  echo
  echo "Every PianoMachine program in one folder. Nothing needs installing: the instrument bank"
  echo "and the pages are inside the programs. Unpack it anywhere and run $RUN."
  echo
  echo "What is here"
  echo "------------"
  echo
  for exe in "$OUT"/*; do
    base="$(basename "$exe")"
    case "$base" in
      pianomachine-console*) line="the app, printing to the terminal that started it" ;;
      pianomachine*) line="the app: the song browser, and a song's falling notes over a keyboard" ;;
      pm-package-builder-console*) line="the Package Builder, printing to its terminal" ;;
      pm-package-builder*) line="the Package Builder: curate a folder of MIDI and KAR files into packages" ;;
      pm-library-console*) line="the song library, printing to its terminal" ;;
      pm-library*) line="the song library: this computer's packages for every PianoMachine at home" ;;
      pm-pack*) line="the command line over specs: build, score and describe packages" ;;
      *) continue ;;
    esac
    printf '    %-32s %s\n' "$base" "$line"
  done
  echo
  echo "Your files"
  echo "----------"
  echo
  echo "The programs keep your packages, the instrument bank the app downloads and their settings"
  echo "in your user profile, under $ROOT, as an installed copy does. Deleting this"
  echo "folder removes the programs and nothing else."
  echo
  echo "The song library"
  echo "----------------"
  echo
  echo "$LIBRARY_RUN serves this computer's packages to every PianoMachine at home. Its page is at"
  echo "http://<this computer>:7372/admin/, and it keeps its packages and settings in"
  echo "$LIBRARY_DATA unless given --data-dir."
  if [ "$PLATFORM" = windows ]; then
    echo "It lives in the icon bar: closing its window leaves it serving, and Quit on the icon"
    echo "stops it. 'pm-library-console --autostart on' starts it when you sign in."
  else
    echo "It has no window and serves until stopped. For a library that starts with the computer,"
    echo "install the Debian package pianomachine-library instead."
  fi
  echo
  echo "Opening files with a double-click"
  echo "---------------------------------"
  echo
  echo "A portable copy associates nothing until you ask. To open .pmpkg packages with this app"
  echo "and .pmbuild files with this Package Builder, run once:"
  echo
  echo "    $REGISTER"
  echo "    $BUILDER_REGISTER"
  echo
  echo "and --unregister to take that back. Move the folder and run them again."
  echo
  echo "PianoMachine is under the terms in LICENSE.txt. The bundled GeneralUser GS bank is under"
  echo "LICENSE-GeneralUser-GS.txt."
} >"$OUT/README.txt"

dist_step "archive"
if [ "$PLATFORM" = windows ]; then
  # Git Bash's tar is GNU tar, which writes no zip; Windows' own is bsdtar, which does.
  "$(cygpath "$SYSTEMROOT")/System32/tar.exe" -a -c -f "$PARENT/$NAME.zip" -C "$PARENT" "$NAME"
  ARCHIVE="$PARENT/$NAME.zip"
else
  tar -czf "$PARENT/$NAME.tar.gz" -C "$PARENT" --owner=0 --group=0 --numeric-owner --sort=name "$NAME"
  ARCHIVE="$PARENT/$NAME.tar.gz"
fi
bytes="$(wc -c <"$ARCHIVE" | tr -d ' ')"
echo
printf 'built %s\n' "$ARCHIVE"
printf '  %s programs%s, %s bytes (~%s MiB)\n' "${#PROGRAMS[@]}" \
  "$([ "$twins" -gt 0 ] && printf ' and %s console twins' "$twins")" "$bytes" "$((bytes / 1024 / 1024))"
