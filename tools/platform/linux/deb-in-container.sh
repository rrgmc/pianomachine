#!/usr/bin/env bash
#
# The half of tools/platform/linux/deb.sh that runs inside the build image: packages what
# tools/dist/bin.sh staged in dist/bin/linux as one Debian package holding every program. Not meant to
# be run directly.
#
#   -> dist/deb/linux/pianomachine_<version>-1_<arch>.deb
#
# **One package, not KaraokeMachine's machine and tools pair.** KaraokeMachine splits them so a
# television box can leave the curation tools out; PianoMachine has no appliance, and its four
# programs together are smaller than one of KaraokeMachine's.
#
# **Built with dpkg-deb from a staged tree rather than with cargo-deb**, because the programs are
# built already (by bin.sh, with the features every carrier shares) and cargo-deb's metadata lives in
# one crate's manifest while this package holds four.
#
# The package installs:
#
#   /usr/bin/{pianomachine,pianomachine-pocket,pm-package-builder,pm-pack}
#   /usr/share/applications/{pianomachine,pianomachine-pocket,pm-package-builder}.desktop
#   /usr/share/mime/packages/{pianomachine-package,pm-package-builder}.xml   (.pmpkg, .pmbuild)
#   /usr/share/icons/hicolor/256x256/apps/<program>.png
#   /usr/share/doc/pianomachine/copyright
#
# No maintainer scripts: Debian's desktop-file-utils, shared-mime-info and hicolor-icon-theme
# refresh their caches by dpkg trigger when files land in those folders.

set -euo pipefail

cd /src

. tools/dist/common.sh
DIST_SCRIPT=deb

BIN="dist/bin/linux"
for program in "${DIST_PROGRAMS[@]}"; do
  [ -x "$BIN/$program" ] || {
    echo "deb: $BIN/$program is not staged; tools/dist/bin.sh runs first." >&2
    exit 1
  }
done

VERSION="$(dist_version)"
ARCH="$(dpkg --print-architecture)"
OUT="dist/deb/linux"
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
install -Dm644 crates/machine/pm-pocket/linux/pianomachine-pocket.desktop \
  "$ROOT/usr/share/applications/pianomachine-pocket.desktop"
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
{
  echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
  echo "Upstream-Name: PianoMachine"
  echo "Source: https://github.com/rrgmc/pianomachine"
  echo
  echo "Files: *"
  echo "License: MIT"
  sed 's/^$/./; s/^/ /' LICENSE
  echo
  echo "Files: usr/bin/*"
  echo "Comment: The GeneralUser GS instrument bank is compiled into the programs that play."
  echo "License: GeneralUser-GS"
  sed 's/^$/./; s/^/ /' crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt
} >"$DOC/copyright"
chmod 644 "$DOC/copyright"

# -- the dependencies ---------------------------------------------------------------------------------
#
# **dpkg-shlibdeps reads what the binaries link** (glibc, libgcc, ALSA for cpal), with the version
# floors their symbols need. **It cannot see what SDL opens at run time**: SDL3 is linked statically
# and loads X11, Wayland, EGL and GL with dlopen, as KaraokeMachine's Cargo.toml found on its first
# real build. So those are named here: what every backend needs as Depends, and the two display
# backends as Recommends, since SDL picks one at run time. The font is DejaVu Sans, the first
# pm-display looks for on Linux; without one the screen has no words.
shlibs_dir="$STAGE/shlibs"
mkdir -p "$shlibs_dir/debian"
printf 'Source: pianomachine\n\nPackage: pianomachine\nArchitecture: any\n' >"$shlibs_dir/debian/control"
shlibs="$(cd "$shlibs_dir" && dpkg-shlibdeps -O "${DIST_PROGRAMS[@]/#/$ROOT/usr/bin/}" 2>/dev/null)"
shlibs="${shlibs#shlibs:Depends=}"
if [ -z "$shlibs" ]; then
  echo "deb: dpkg-shlibdeps derived no dependencies." >&2
  exit 1
fi
DEPENDS="$shlibs, libegl1, libgl1, libgl1-mesa-dri, libgbm1, libdrm2, libudev1, fonts-dejavu-core"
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
Description: learn to play songs from MIDI and KAR files, on any instrument
 PianoMachine shows a song's notes falling onto a keyboard, plays the other
 parts, and keeps time while you play yours, with practice aids: slower and
 faster, loops, transposing and a metronome. Songs come in .pmpkg packages,
 or as plain MIDI and KAR files.
 .
 The package also holds PianoMachine Pocket, a simpler app for picking a
 song and playing along: the whole song in one lane, or your parts in one
 lane or two.
 .
 And it holds the PM Package Builder, which curates MIDI and KAR
 files into packages in the browser, and pm-pack, the command line over
 specs. Double-clicking a .pmpkg adds it to the app, and a .pmbuild
 opens its folder in the Package Builder.
CONTROL

mkdir -p "$OUT"
DEB="$OUT/pianomachine_${VERSION}-1_${ARCH}.deb"
rm -f "$DEB"
dist_run "dpkg-deb" dpkg-deb --root-owner-group --build "$ROOT" "$DEB"

echo
dpkg-deb --field "$DEB" Package Version Architecture Installed-Size Depends
bytes="$(stat -c %s "$DEB")"
echo
printf 'built %s, %s bytes (~%s MiB)\n' "$DEB" "$bytes" "$((bytes / 1024 / 1024))"
