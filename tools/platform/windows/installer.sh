#!/usr/bin/env bash
#
# Builds the Windows setup program: one installer carrying every PianoMachine program, as
# KaraokeMachine's tools/platform/windows/installer.sh does.
#
#   tools/platform/windows/installer.sh              # stage everything, compile the installer, test it
#   tools/platform/windows/installer.sh --no-build   # compile from what is already staged
#   tools/platform/windows/installer.sh --no-verify  # ...and skip the install round trip
#   tools/platform/windows/installer.sh -v           # watch the staging and the compile
#
#   -> dist/setup/windows/pianomachine-setup-<version>-windows-x86_64.exe
#
# **It gathers; it does not build.** The payload is `dist/bin/windows`, which tools/dist/bin.sh
# stages (the app with `midi`, the Builder and the song library with their windows), so nothing about how the
# programs are built is restated here.
#
# **Then it installs what it built, runs it, and uninstalls it**, into a scratch folder, per user and
# with every task off: no PATH entry, no association, no desktop shortcut. What it does write outside
# the scratch folder is a Start menu group and the uninstall registration, and the uninstaller takes
# both back out (`inno_cleanup_scratch` makes sure of it, even when a check fails). When PianoMachine
# is installed on this account already, those two are its own, so they are kept aside first and put
# back after (`inno_keep_install`, `inno_put_back_install`).
#
# Prerequisite: Inno Setup 6. `winget install JRSoftware.InnoSetup`.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
. tools/platform/windows/inno.sh
DIST_SCRIPT=installer

ISS="tools/platform/windows/installer.iss"
BUILD=1
VERIFY=1

for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    --no-verify) VERIFY=0 ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    -h | --help)
      echo "usage: tools/platform/windows/installer.sh [--no-build] [--no-verify] [-v]"
      exit 0
      ;;
    *)
      echo "installer: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

if [ "$(dist_platform)" != windows ]; then
  echo "installer: this builds a Windows setup program and has to run on Windows." >&2
  exit 1
fi

inno_require_compiler

# -- the payload ------------------------------------------------------------------------------------

PAYLOAD="dist/bin/windows"
if [ "$BUILD" -eq 1 ]; then
  dist_step "staging every program"
  started=$SECONDS
  args=()
  if dist_verbose; then args=(-v); fi
  dist_run "bin.sh" bash tools/dist/bin.sh "${args[@]+"${args[@]}"}"
  printf '   staged in %s\n' "$(dist_elapsed "$started")"
fi
if [ ! -d "$PAYLOAD" ]; then
  echo "installer: nothing staged at $PAYLOAD; run tools/dist/bin.sh first, or drop --no-build." >&2
  exit 1
fi

# **What the .iss installs, against what is there.** README.txt is the one exclusion: it is the
# folder document bin.sh writes, wrong about an installed build in most sentences, so the installed
# one comes from {#Generated} instead.
inno_coverage_check "$ISS" "$PAYLOAD" README.txt || exit 1

COMPONENTS=()
while IFS= read -r component; do COMPONENTS+=("$component"); done < <(inno_components "$ISS")
case " ${COMPONENTS[*]} " in
  *" app "*) ;;
  *)
    echo "installer: no [Components] found in $ISS; the round trip would verify nothing." >&2
    exit 1
    ;;
esac

VERSION="$(dist_version)"
OUTDIR="dist/setup/windows"
OUTBASE="pianomachine-setup-$VERSION-windows-x86_64"
mkdir -p "$OUTDIR"
rm -f "$OUTDIR/$OUTBASE.exe"

# -- the README an installed build gets --------------------------------------------------------------

GENDIR="$OUTDIR/generated"
rm -rf "$GENDIR"
mkdir -p "$GENDIR"
cat >"$GENDIR/README.txt" <<README
PianoMachine $VERSION
====================

Learn to play songs from MIDI and KAR files, on any instrument, alone or in a band rehearsal.

What is installed
-----------------

    pianomachine.exe         the app: the song browser, and a song's falling notes over a keyboard
    pm-package-builder.exe   the Package Builder: curate a folder of MIDI and KAR files into packages
    pm-library.exe           the song library: one computer's packages for every PianoMachine at home
    pm-pack.exe              the command line over specs: build, score and describe packages

Each is in the Start menu under Piano Machine, apart from pm-pack, which is typed: the installer
adds this folder to your PATH when that box is ticked. Only the programs you ticked are here.

Your files
----------

Song packages (.pmpkg) go in the folder the "PianoMachine packages" entry of the Start menu opens,
%APPDATA%\\PianoMachine\\packages. Double-clicking a package adds it there, when the installer
associated .pmpkg files with PianoMachine; so does dropping one on the app's window. The
recommended instrument bank the app downloads is kept beside it.

Removing it
-----------

Settings > Apps > Installed apps, or "Uninstall PianoMachine" in the Start menu. Your packages,
settings and the downloaded bank are left where they are.

PianoMachine is under the terms in LICENSE.txt. The bundled GeneralUser GS bank is under
LICENSE-GeneralUser-GS.txt.
README

# -- compile ----------------------------------------------------------------------------------------
#
# MSYS2_ARG_CONV_EXCL, because Git Bash rewrites anything that looks like a POSIX path: `/DPayload=`
# would reach ISCC as `C:/Program Files/Git/DPayload=`. Every value is converted to a Windows path.

dist_step "compiling the installer"
started=$SECONDS
MSYS2_ARG_CONV_EXCL='*' dist_run "iscc" "$ISCC" \
  "/DPayload=$(host_path "$PWD/$PAYLOAD")" \
  "/DGenerated=$(host_path "$PWD/$GENDIR")" \
  "/DVersion=$VERSION" \
  "/DOutDir=$(host_path "$PWD/$OUTDIR")" \
  "/DOutBase=$OUTBASE" \
  "$(host_path "$PWD/$ISS")"
printf '   compiled in %s\n' "$(dist_elapsed "$started")"

SETUP="$OUTDIR/$OUTBASE.exe"
if [ ! -f "$SETUP" ]; then
  echo "installer: $SETUP was not produced" >&2
  exit 1
fi
setup_bytes="$(wc -c <"$SETUP" | tr -d ' ')"
echo
printf 'built %s\n' "$SETUP"
printf '  PianoMachine %s; components: %s\n' "$VERSION" "${COMPONENTS[*]}"
printf '  %s bytes (~%s MiB)\n' "$setup_bytes" "$((setup_bytes / 1024 / 1024))"

if [ "$VERIFY" -eq 0 ]; then
  exit 0
fi

# -- the round trip ---------------------------------------------------------------------------------
#
# Install it, run every program from where it landed with a PATH holding Windows alone, uninstall
# it, and look: the two faults the compiler cannot see are a payload file no component installs and
# a program that needs something the folder does not hold.

echo
dist_step "round trip"
scratch_root="$(mktemp -d)"
# An install of PianoMachine already on this account shares the AppId, so its registration and
# Start menu group are kept aside and put back once the scratch installs are gone (inno.sh says why).
keep_root="$(mktemp -d)"
trap 'inno_cleanup_scratch "$scratch_root"; inno_put_back_install "$keep_root" && rm -rf "$keep_root"' EXIT
inno_keep_install "$ISS" "$keep_root" || exit 1
fail() {
  echo "installer: $*" >&2
  exit 1
}

# Each program answers a question and exits, which proves it starts from the installed folder:
# --help for the app, --version for the Builder, and pm-pack's usage.
# The output is captured before it is searched: under pipefail, a `grep -q` that matches early kills
# its producer, and the pipeline then reads as a failure.
runs() { # <folder> <exe> [argument]
  local out
  out="$(cd "$1" && PATH="/c/Windows/System32:/c/Windows" "./$2" ${3:+"$3"} 2>&1 || true)"
  grep -qi "usage\|PM Package Builder" <<<"$out"
}

full="$scratch_root/full"
inno_install_to "$SETUP" "$full" "$(
  IFS=,
  printf '%s' "${COMPONENTS[*]}"
)" || fail "the silent install failed"
[ -f "$full/unins000.exe" ] || fail "no uninstaller in $full -- the install did not complete"
runs "$full" pianomachine.exe --help || fail "pianomachine.exe would not start from the installed folder"
runs "$full" pm-package-builder.exe --version || fail "pm-package-builder.exe would not start"
runs "$full" pm-library.exe --help || fail "pm-library.exe would not start"
runs "$full" pm-pack.exe || fail "pm-pack.exe would not start"
[ -f "$full/pianomachine-console.exe" ] && fail "a console twin was installed"
grep -q "Installed apps" "$full/README.txt" || fail "the installed README is the folder document"
inno_uninstall_from "$full"
[ -d "$full" ] && fail "the uninstaller left $full behind"

lean="$scratch_root/lean"
inno_install_to "$SETUP" "$lean" "app" || fail "the app-only silent install failed"
[ -f "$lean/pianomachine.exe" ] || fail "pianomachine.exe missing from an app-only install"
[ -f "$lean/pm-package-builder.exe" ] && fail "the Builder was installed by an app-only selection"
[ -f "$lean/pm-library.exe" ] && fail "the song library was installed by an app-only selection"
[ -f "$lean/LICENSE.txt" ] || fail "the license is not installed with every selection"
inno_uninstall_from "$lean"
[ -d "$lean" ] && fail "the uninstaller left $lean behind"

echo "verified: installs per user, every program starts from the installed folder with a bare"
echo "          PATH, an app-only selection holds the app alone, and it uninstalls clean."
echo
echo "now:  ./$SETUP"
