#!/usr/bin/env bash
#
# The half of tools/platform/linux/tarball.sh that runs inside the build image: a folder holding every
# program, with an install.sh that puts the windowed ones in the desktop's menus, archived. Not meant
# to be run directly.
#
#   -> dist/tarball/linux/pianomachine-<version>-<target>.tar.gz
#
# **The tarball is for a desktop that is not Debian's**, or a person who wants no package manager
# involved: unpack it anywhere, run `./install.sh`, and the app and the Package Builder are
# in the menus with their icons, with .pmpkg and .pmbuild opening in them. install.sh is the
# programs' own `--register`, which writes under ~/.local/share and needs no root;
# `./install.sh --uninstall` takes it back. The portable copy is the same programs without the install step.
#
# **The song library rides along, headless**, as KaraokeMachine's tarball carries km-library:
# `./pm-library` serves this computer's packages to every PianoMachine at home, in the terminal that
# started it. It is in no menu (it has no window on Linux), and the README points at the
# pianomachine-library package for a library that starts with the computer.

set -euo pipefail

cd /src

. tools/dist/common.sh
DIST_SCRIPT=tarball
. tools/platform/linux/runtime-deps.sh

BIN="dist/bin/linux"
PROGRAMS=("${DIST_PROGRAMS[@]}" "${DIST_LIBRARY_PROGRAMS[@]}")
for program in "${PROGRAMS[@]}"; do
  [ -x "$BIN/$program" ] || {
    echo "tarball: $BIN/$program is not staged; tools/dist/bin.sh runs first." >&2
    exit 1
  }
done

VERSION="$(dist_version)"
TARGET="$(rustc -vV | sed -n 's/^host: //p')"
NAME="pianomachine-$VERSION-$TARGET"
PARENT="dist/tarball/linux"
DEST="$PARENT/$NAME"

dist_step "stage $NAME"
rm -rf "$DEST" "$PARENT/$NAME.tar.gz"
mkdir -p "$DEST/LICENSES"
for program in "${PROGRAMS[@]}"; do
  install -m755 "$BIN/$program" "$DEST/$program"
  strip --strip-unneeded "$DEST/$program"
done
cp LICENSE "$DEST/LICENSES/LICENSE.txt"
cp crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt "$DEST/LICENSES/"

cat >"$DEST/install.sh" <<'INSTALL'
#!/bin/sh
# Puts PianoMachine and the PM Package Builder in this desktop's menus, with
# their icons, and makes .pmpkg and .pmbuild files open with them: each program's own --register,
# under ~/.local/share. No root. `./install.sh --uninstall` takes it all back. Move the folder and run it again.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
action=--register
[ "${1:-}" = "--uninstall" ] && action=--unregister
"$here/pianomachine" "$action"
"$here/pm-package-builder" "$action"
if [ "$action" = --register ]; then
  echo
  echo "PianoMachine and the PM Package Builder should now be in your menus."
  echo "If they are not, log out and back in: some desktops read the menus only when a session"
  echo "starts."
fi
INSTALL
chmod 755 "$DEST/install.sh"

{
  printf 'PianoMachine %s\n' "$VERSION"
  printf '=============%s\n\n' "$(printf '%*s' ${#VERSION} '' | tr ' ' '=')"
  cat <<'README'
Learn to play songs from MIDI and KAR files, on any instrument, alone or in a band rehearsal.
A build for Linux: unpack it anywhere and run it.

    ./pianomachine                the app: the song browser, and a song's falling notes
    ./pianomachine song.mid       play a MIDI or KAR file at once
    ./pianomachine songs.pmpkg    add a song package and list its songs
    ./pm-package-builder DIR      curate a folder of MIDI and KAR files into packages, in the browser
    ./pm-pack                     the command line over specs: build, score and describe packages
    ./pm-library                  the song library: this computer's packages for every PianoMachine
                                  at home, until you stop it

Adding them to the menus
------------------------

    ./install.sh                  menu entries and icons; .pmpkg and .pmbuild open with these
    ./install.sh --uninstall      takes all of it away again

The entries point at this folder: move it and run install.sh again. Neither needs root. For an
install the system keeps track of, use the Debian package instead.

The song library
----------------

    ./pm-library                  serve this computer's packages to every PianoMachine at home
    ./pm-library --data-dir DIR   ...keeping its settings and packages in DIR

Its page is at http://<this computer>:7372/admin/, and it prints the code that page asks for when
it starts. It has no window and no menu entry, and serves until stopped. For a library that starts
with the computer, install the Debian package pianomachine-library instead: it carries a system
service that stays switched off until `sudo systemctl enable --now pm-library`.

Your files
----------

Packages (.pmpkg) go in ~/.local/share/pianomachine/packages, which the app makes on its first
start; the instrument bank it downloads is kept beside them. The library keeps its own in
~/.local/share/pianomachine-library unless given --data-dir. Deleting this folder loses nothing
but the programs.

What this needs from your system
--------------------------------

SDL is compiled into the app and the instrument bank is inside the programs, so what is left is the
graphics, input and sound libraries SDL opens when it starts, and a font:

README
  runtime_deps_readme_block
  cat <<'README'

Every desktop has them already. It needs glibc 2.39 or newer: Debian 13, Ubuntu 24.04, Fedora 40
and anything more recent.

Licenses
--------

PianoMachine is under the MIT license, in LICENSES/LICENSE.txt. The GeneralUser GS instrument bank
inside the programs is under LICENSES/LICENSE-GeneralUser-GS.txt.
README
} >"$DEST/README.txt"

# The folder runs with nothing inherited from this shell.
for program in pianomachine pm-package-builder pm-library; do
  (cd "$DEST" && env -i HOME=/tmp PATH=/usr/bin:/bin "./$program" --help >/dev/null) \
    || {
      echo "tarball: ./$program would not start from the staged folder." >&2
      exit 1
    }
done

# The library is headless here: a `desktop` build would link webkit and the tray, which the README
# does not list and a server has no use for.
if (cd "$DEST" && ldd ./pm-library | grep -E 'webkit|appindicator|gtk'); then
  echo "tarball: pm-library links a desktop library it should not." >&2
  exit 1
fi

dist_step tar
tar -czf "$PARENT/$NAME.tar.gz" -C "$PARENT" --owner=0 --group=0 --numeric-owner --sort=name "$NAME"
bytes="$(wc -c <"$PARENT/$NAME.tar.gz" | tr -d ' ')"
echo
printf 'built %s/%s.tar.gz, %s bytes (~%s MiB)\n' "$PARENT" "$NAME" "$bytes" "$((bytes / 1024 / 1024))"
