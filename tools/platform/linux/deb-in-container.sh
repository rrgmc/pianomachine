#!/usr/bin/env bash
#
# The half of tools/platform/linux/deb.sh that runs inside the build image: packages what
# tools/dist/bin.sh staged in dist/bin/linux as one Debian package holding every program, or with
# --library as the song library's own package. Not meant to be run directly.
#
#   -> dist/deb/linux/pianomachine_<version>-1_<arch>.deb
#   -> dist/deb/linux/pianomachine-library_<version>-1_<arch>.deb      (--library)
#
# **One package for the programs, not KaraokeMachine's machine and tools pair.** KaraokeMachine
# splits them so a television box can leave the curation tools out; PianoMachine has no appliance,
# and its three programs together are smaller than one of KaraokeMachine's. **The song library is
# the exception, as KaraokeMachine's is**: a package of its own, with its service (see below).
#
# **Built with dpkg-deb from a staged tree rather than with cargo-deb**, because the programs are
# built already (by bin.sh, with the features every carrier shares) and cargo-deb's metadata lives in
# one crate's manifest while this package holds three.
#
# The program package installs:
#
#   /usr/bin/{pianomachine,pm-package-builder,pm-pack}
#   /usr/share/applications/{pianomachine,pm-package-builder}.desktop
#   /usr/share/mime/packages/{pianomachine-package,pm-package-builder}.xml   (.pmpkg, .pmbuild)
#   /usr/share/icons/hicolor/256x256/apps/<program>.png
#   /usr/share/doc/pianomachine/copyright
#
# No maintainer scripts for it: Debian's desktop-file-utils, shared-mime-info and hicolor-icon-theme
# refresh their caches by dpkg trigger when files land in those folders.

set -euo pipefail

cd /src

. tools/dist/common.sh
DIST_SCRIPT=deb

BIN="dist/bin/linux"
VERSION="$(dist_version)"
ARCH="$(dpkg --print-architecture)"
OUT="dist/deb/linux"

LIBRARY=0
for arg in "$@"; do
  case "$arg" in
    --library) LIBRARY=1 ;;
    *)
      echo "deb: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

# The debian/copyright of a package whose programs are under <license file>s; MIT first.
copyright() { # [<comment> <license name> <license file>]
  echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
  echo "Upstream-Name: PianoMachine"
  echo "Source: https://github.com/rrgmc/pianomachine"
  echo
  echo "Files: *"
  echo "License: MIT"
  sed 's/^$/./; s/^/ /' LICENSE
  if [ $# -eq 3 ]; then
    echo
    echo "Files: usr/bin/*"
    echo "Comment: $1"
    echo "License: $2"
    sed 's/^$/./; s/^/ /' "$3"
  fi
}

# What dpkg-shlibdeps reads the <binaries> to need, as a Depends list; fails if it reads nothing.
shlibs_depends() { # <stage folder> <package> <binary...>
  local dir="$1/shlibs" package="$2" shlibs
  shift 2
  mkdir -p "$dir/debian"
  printf 'Source: %s\n\nPackage: %s\nArchitecture: any\n' "$package" "$package" >"$dir/debian/control"
  shlibs="$(cd "$dir" && dpkg-shlibdeps -O "$@" 2>/dev/null)"
  shlibs="${shlibs#shlibs:Depends=}"
  if [ -z "$shlibs" ]; then
    echo "deb: dpkg-shlibdeps derived no dependencies for $package." >&2
    exit 1
  fi
  printf '%s' "$shlibs"
}

# Builds <root> into <out>/<package>_<version>-1_<arch>.deb and reports it.
build_deb() { # <root> <package>
  local deb="$OUT/${2}_${VERSION}-1_${ARCH}.deb" bytes
  mkdir -p "$OUT"
  rm -f "$deb"
  dist_run "dpkg-deb" dpkg-deb --root-owner-group --build "$1" "$deb"
  echo
  dpkg-deb --field "$deb" Package Version Architecture Installed-Size Depends
  bytes="$(stat -c %s "$deb")"
  echo
  printf 'built %s, %s bytes (~%s MiB)\n' "$deb" "$bytes" "$((bytes / 1024 / 1024))"
}

# -- pianomachine-library: the song library, headless, and its service ---------------------------------
#
# **A package of its own**, as KaraokeMachine's karaokemachine-library: the computer that holds the
# home's packages is often one with no screen, which wants neither the app nor SDL's libraries. It
# installs:
#
#   /usr/bin/pm-library                              (built without `desktop`: no icon, no window)
#   /usr/lib/systemd/system/pm-library.service       installed, and **not enabled**
#   /usr/share/doc/pianomachine-library/copyright
#
# and its maintainer scripts (crates/machine/pm-library/debian) make the pm-library account and keep
# the unit disabled: `sudo systemctl enable --now pm-library` is the owner's decision. See `On a
# desktop the library lives in the icon bar; it can start at sign-in; Linux gets a package` in
# docs/decisions/library.md.
if [ "$LIBRARY" -eq 1 ]; then
  for program in "${DIST_LIBRARY_PROGRAMS[@]}"; do
    [ -x "$BIN/$program" ] || {
      echo "deb: $BIN/$program is not staged; tools/dist/bin.sh runs first." >&2
      exit 1
    }
  done
  STAGE="$(mktemp -d)"
  ROOT="$STAGE/pianomachine-library"
  trap 'rm -rf "$STAGE"' EXIT
  dist_step "package pianomachine-library $VERSION ($ARCH)"

  install -Dm755 "$BIN/pm-library" "$ROOT/usr/bin/pm-library"
  strip --strip-unneeded "$ROOT/usr/bin/pm-library"
  # /usr/lib rather than KaraokeMachine's /lib: Debian 13 has merged /usr, and its packages ship units
  # under /usr/lib/systemd/system.
  install -Dm644 crates/machine/pm-library/linux/pm-library.service \
    "$ROOT/usr/lib/systemd/system/pm-library.service"
  DOC="$ROOT/usr/share/doc/pianomachine-library"
  mkdir -p "$DOC"
  copyright >"$DOC/copyright"
  chmod 644 "$DOC/copyright"

  mkdir -p "$ROOT/DEBIAN"
  for script in postinst prerm postrm; do
    install -m755 "crates/machine/pm-library/debian/$script" "$ROOT/DEBIAN/$script"
  done

  # The library plays nothing and draws nothing, so what it links is all it needs: glibc and libgcc,
  # which dpkg-shlibdeps reads. `passwd` carries the useradd postinst calls, and is Priority:
  # required, so it is named for the record rather than for apt.
  DEPENDS="$(shlibs_depends "$STAGE" pianomachine-library "$ROOT/usr/bin/pm-library"), passwd"
  installed_kb="$(du -sk "$ROOT" | cut -f1)"
  cat >"$ROOT/DEBIAN/control" <<CONTROL
Package: pianomachine-library
Version: $VERSION-1
Architecture: $ARCH
Maintainer: Rangel Reale <rangelspam@gmail.com>
Installed-Size: $installed_kb
Depends: $DEPENDS
Section: sound
Priority: optional
Homepage: https://github.com/rrgmc/pianomachine
Description: the home's song library for PianoMachine
 pm-library holds a home's PianoMachine song packages on one computer, and
 every PianoMachine on the network can list them beside its own. It has no
 screen and no sound; its page is at http://<this computer>:7372/admin/.
 .
 It includes a systemd service, shipped disabled:
 'sudo systemctl enable --now pm-library' starts it now and at every boot,
 as the system user pm-library, with its files in /var/lib/pm-library.
 Installing this package opens no port by itself.
CONTROL
  build_deb "$ROOT" pianomachine-library
  exit 0
fi

# -- pianomachine: every program -----------------------------------------------------------------------

for program in "${DIST_PROGRAMS[@]}"; do
  [ -x "$BIN/$program" ] || {
    echo "deb: $BIN/$program is not staged; tools/dist/bin.sh runs first." >&2
    exit 1
  }
done

STAGE="$(mktemp -d)"
ROOT="$STAGE/pianomachine"
trap 'rm -rf "$STAGE"' EXIT

dist_step "package pianomachine $VERSION ($ARCH)"

for program in "${DIST_PROGRAMS[@]}"; do
  install -Dm755 "$BIN/$program" "$ROOT/usr/bin/$program"
  strip --strip-unneeded "$ROOT/usr/bin/$program"
done

# The desktop entries and the type definitions are the ones `--register` writes per user, from the
# same files, so the two cannot come to disagree.
install -Dm644 crates/machine/pianomachine/linux/pianomachine.desktop \
  "$ROOT/usr/share/applications/pianomachine.desktop"
install -Dm644 tools/cmd/pm-package-builder/linux/pm-package-builder.desktop \
  "$ROOT/usr/share/applications/pm-package-builder.desktop"
install -Dm644 crates/machine/pianomachine/linux/pianomachine-package.xml \
  "$ROOT/usr/share/mime/packages/pianomachine-package.xml"
install -Dm644 tools/cmd/pm-package-builder/linux/pm-package-builder.xml \
  "$ROOT/usr/share/mime/packages/pm-package-builder.xml"
for program in "${DIST_GUI_PROGRAMS[@]}"; do
  install -Dm644 "$(dist_program_icon "$program")" \
    "$ROOT/usr/share/icons/hicolor/256x256/apps/$program.png"
done

DOC="$ROOT/usr/share/doc/pianomachine"
mkdir -p "$DOC"
copyright "The GeneralUser GS instrument bank is compiled into the programs that play." \
  GeneralUser-GS crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt >"$DOC/copyright"
chmod 644 "$DOC/copyright"

# -- the dependencies ---------------------------------------------------------------------------------
#
# **dpkg-shlibdeps reads what the binaries link** (glibc, libgcc, ALSA for cpal), with the version
# floors their symbols need. **It cannot see what SDL opens at run time**: SDL3 is linked statically
# and loads X11, Wayland, EGL and GL with dlopen, as KaraokeMachine's Cargo.toml found on its first
# real build. So those are named here: what every backend needs as Depends, and the two display
# backends as Recommends, since SDL picks one at run time. The font is DejaVu Sans, the first
# pm-display looks for on Linux; without one the screen has no words.
DEPENDS="$(shlibs_depends "$STAGE" pianomachine "${DIST_PROGRAMS[@]/#/$ROOT/usr/bin/}")"
DEPENDS="$DEPENDS, libegl1, libgl1, libgl1-mesa-dri, libgbm1, libdrm2, libudev1, fonts-dejavu-core"
RECOMMENDS="libx11-6, libxext6, libxrandr2, libxcursor1, libxi6, libxfixes3, libxss1, libxtst6, libxrender1, libwayland-client0, libwayland-cursor0, libwayland-egl1, libxkbcommon0, libdecor-0-0, xdg-utils"

installed_kb="$(du -sk "$ROOT" | cut -f1)"
mkdir -p "$ROOT/DEBIAN"
cat >"$ROOT/DEBIAN/control" <<CONTROL
Package: pianomachine
Version: $VERSION-1
Architecture: $ARCH
Maintainer: Rangel Reale <rangelspam@gmail.com>
Installed-Size: $installed_kb
Depends: $DEPENDS
Recommends: $RECOMMENDS
Section: sound
Priority: optional
Homepage: https://github.com/rrgmc/pianomachine
Description: learn songs from MIDI and KAR files, on any instrument, alone or in a band
 PianoMachine shows a song's notes falling onto a keyboard, plays the other
 parts, and keeps time while you play yours, with practice aids: slower and
 faster, loops, transposing and a metronome. In a band rehearsal it shows a
 lane for each player and plays the parts of whoever is missing. Songs come
 in .pmpkg packages, or as plain MIDI and KAR files.
 In a small window it lays itself out as on a phone.
 .
 The package also holds the PM Package Builder, which curates MIDI and KAR
 files into packages in the browser, and pm-pack, the command line over
 specs. Double-clicking a .pmpkg adds it to the app, and a .pmbuild
 opens its folder in the Package Builder.
CONTROL

build_deb "$ROOT" pianomachine
