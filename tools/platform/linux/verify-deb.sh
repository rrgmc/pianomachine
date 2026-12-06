#!/usr/bin/env bash
#
# Installs the .deb in a clean Debian container and checks what it installed, as KaraokeMachine's
# tools/platform/linux/verify-deb.sh does: the only look anybody takes at the package before a draft.
#
#   tools/platform/linux/verify-deb.sh       # the newest dist/deb/linux/*.deb
#
# It checks that the package installs with its Depends alone (no Recommends), that every program on
# /usr/bin starts, that the app draws a frame with SDL's dummy video driver, that the desktop entries
# validate and the two file types are known to shared-mime-info, that `--register` and
# `--unregister` write and remove the per-user files, and that removing the package takes the
# programs away. The container is the Docker host's architecture.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=verify-deb

BASE="debian:13-slim"
DEB="$(ls -t dist/deb/linux/*.deb 2>/dev/null | head -1 || true)"
if [ -z "$DEB" ]; then
  echo "verify-deb: no .deb in dist/deb/linux; run tools/platform/linux/deb.sh first." >&2
  exit 1
fi
echo "verifying $(basename "$DEB") in $BASE"
echo

script=$(
  cat <<'SCRIPT'
set -eu
deb="$1"
fail() { echo "  FAIL: $*"; exit 1; }

echo "== install, Depends alone"
apt-get update -qq
apt-get install -y -qq --no-install-recommends "/debs/$deb" shared-mime-info desktop-file-utils >/dev/null
dpkg -L pianomachine | grep -E '^/usr/(bin|share/(applications|mime/packages|icons))/' | sort

echo
echo "== every program starts"
pianomachine --help | head -1
pianomachine-pocket --help | head -1
pm-package-builder --version
out="$(pm-pack 2>&1 || true)"
case "$out" in *usage*) echo "pm-pack: usage, as without arguments" ;; *) fail "pm-pack: $out" ;; esac

echo
echo "== the app and Pocket draw a frame (SDL's dummy video driver, no sound)"
HOME=/tmp/home SDL_VIDEO_DRIVER=dummy pianomachine --no-api --no-download --screenshot /tmp/frame.bmp >/dev/null 2>&1 \
  || fail "the app did not draw its browser"
[ -s /tmp/frame.bmp ] || fail "no frame was written"
echo "  ok   $(wc -c </tmp/frame.bmp) bytes"
HOME=/tmp/home SDL_VIDEO_DRIVER=dummy pianomachine-pocket --screenshot /tmp/pocket.bmp >/dev/null 2>&1 \
  || fail "Pocket did not draw its song list"
[ -s /tmp/pocket.bmp ] || fail "Pocket wrote no frame"
echo "  ok   Pocket: $(wc -c </tmp/pocket.bmp) bytes"

echo
echo "== desktop entries and file types"
for entry in pianomachine pianomachine-pocket pm-package-builder; do
  desktop-file-validate "/usr/share/applications/$entry.desktop" || fail "$entry.desktop does not validate"
  [ -f "/usr/share/icons/hicolor/256x256/apps/$entry.png" ] || fail "no icon for $entry"
  echo "  ok   $entry.desktop and its icon"
done
globs="$(cat /usr/share/mime/globs2)"
case "$globs" in *"application/x-pianomachine-package:*.pmpkg"*) ;; *) fail ".pmpkg is not a known type" ;; esac
case "$globs" in *"application/x-pm-package-builder:*.pmbuild"*) ;; *) fail ".pmbuild is not a known type" ;; esac
echo "  ok   .pmpkg and .pmbuild are known to shared-mime-info"
cache="$(cat /usr/share/applications/mimeinfo.cache)"
case "$cache" in *"application/x-pianomachine-package=pianomachine.desktop"*) ;; *) fail ".pmpkg does not open with the app" ;; esac
case "$cache" in *"application/x-pm-package-builder=pm-package-builder.desktop"*) ;; *) fail ".pmbuild does not open with the Builder" ;; esac
echo "  ok   .pmpkg opens with pianomachine.desktop, .pmbuild with pm-package-builder.desktop"
case "$cache" in *audio/midi*) fail "a program claims audio/midi" ;; esac

echo
echo "== --register and --unregister, per user"
export HOME=/tmp/user XDG_DATA_HOME=
mkdir -p "$HOME"
pianomachine --register
pianomachine-pocket --register
pm-package-builder --register
share="$HOME/.local/share"
for f in applications/pianomachine.desktop applications/pianomachine-pocket.desktop \
         applications/pm-package-builder.desktop \
         mime/packages/pianomachine-package.xml mime/packages/pm-package-builder.xml \
         icons/hicolor/256x256/apps/pianomachine.png icons/hicolor/256x256/apps/pianomachine-pocket.png \
         icons/hicolor/256x256/apps/pm-package-builder.png; do
  [ -f "$share/$f" ] || fail "--register wrote no $f"
done
grep -q '^Exec=/usr/bin/pianomachine %f$' "$share/applications/pianomachine.desktop" \
  || fail "the per-user entry does not name /usr/bin/pianomachine"
desktop-file-validate "$share/applications/pianomachine.desktop"
grep -q '^Exec=/usr/bin/pianomachine-pocket %f$' "$share/applications/pianomachine-pocket.desktop" \
  || fail "the per-user entry does not name /usr/bin/pianomachine-pocket"
desktop-file-validate "$share/applications/pianomachine-pocket.desktop"
pianomachine --unregister
pianomachine-pocket --unregister
pm-package-builder --unregister
left="$(find "$share" -type f -name 'p*' | grep -E 'pianomachine|pm-package-builder' || true)"
[ -z "$left" ] || fail "--unregister left: $left"
echo "  ok   written, then removed"

echo
echo "== remove"
apt-get remove -y -qq pianomachine >/dev/null
for program in pianomachine pianomachine-pocket pm-package-builder pm-pack; do
  [ ! -e "/usr/bin/$program" ] || fail "/usr/bin/$program survived the removal"
done
echo "  ok   the programs are gone"
echo
echo "== every check passed"
SCRIPT
)

MSYS2_ARG_CONV_EXCL='*' docker run --rm -i \
  -v "$(host_path "$PWD/$(dirname "$DEB")")":/debs:ro \
  "$BASE" bash -c "$script" _ "$(basename "$DEB")"
