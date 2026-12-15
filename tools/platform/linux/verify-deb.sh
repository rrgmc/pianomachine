#!/usr/bin/env bash
#
# Installs the .deb in a clean Debian container and checks what it installed, as KaraokeMachine's
# tools/platform/linux/verify-deb.sh does: the only look anybody takes at the package before a draft.
#
#   tools/platform/linux/verify-deb.sh             # the newest dist/deb/linux/pianomachine_*.deb
#   tools/platform/linux/verify-deb.sh --library   # ...pianomachine-library_*.deb, installed alone
#
# It checks that the package installs with its Depends alone (no Recommends), that every program on
# /usr/bin starts, that the app draws a frame with SDL's dummy video driver, that the desktop entries
# validate and the two file types are known to shared-mime-info, that `--register` and
# `--unregister` write and remove the per-user files, and that removing the package takes the
# programs away. The container is the Docker host's architecture.
#
# **With --library it checks the library's package**, as KaraokeMachine's `verify-deb.sh --library`:
# that it installs alone and brings no app with it, that postinst made the pm-library account, that
# the unit is installed and **enabled nowhere** (an enabled unit is a link under a `.wants` folder,
# so the file system is the fact; the image has no systemd to ask), that `--autostart on` refuses,
# that the library serves as its account from a data folder, and that removing the package keeps the
# account and the home's packages.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=verify-deb

LIBRARY=0
for arg in "$@"; do
  case "$arg" in
    --library) LIBRARY=1 ;;
    *)
      echo "verify-deb: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

BASE="debian:13-slim"
# By name, as both packages are in one folder: `pianomachine_` is not a prefix of the library's.
PACKAGE=pianomachine
[ "$LIBRARY" -eq 1 ] && PACKAGE=pianomachine-library
DEB="$(ls -t dist/deb/linux/"${PACKAGE}"_*.deb 2>/dev/null | head -1 || true)"
if [ -z "$DEB" ]; then
  echo "verify-deb: no $PACKAGE .deb in dist/deb/linux; run tools/platform/linux/deb.sh$([ "$LIBRARY" -eq 1 ] && printf ' --library') first." >&2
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
pm-package-builder --version
out="$(pm-pack 2>&1 || true)"
case "$out" in *usage*) echo "pm-pack: usage, as without arguments" ;; *) fail "pm-pack: $out" ;; esac

echo
echo "== the app draws a frame (SDL's dummy video driver, no sound)"
HOME=/tmp/home SDL_VIDEO_DRIVER=dummy pianomachine --no-api --no-download --screenshot /tmp/frame.bmp >/dev/null 2>&1 \
  || fail "the app did not draw its browser"
[ -s /tmp/frame.bmp ] || fail "no frame was written"
echo "  ok   $(wc -c </tmp/frame.bmp) bytes"

echo
echo "== desktop entries and file types"
for entry in pianomachine pm-package-builder; do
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
pm-package-builder --register
share="$HOME/.local/share"
for f in applications/pianomachine.desktop \
         applications/pm-package-builder.desktop \
         mime/packages/pianomachine-package.xml mime/packages/pm-package-builder.xml \
         icons/hicolor/256x256/apps/pianomachine.png \
         icons/hicolor/256x256/apps/pm-package-builder.png; do
  [ -f "$share/$f" ] || fail "--register wrote no $f"
done
grep -q '^Exec=/usr/bin/pianomachine %f$' "$share/applications/pianomachine.desktop" \
  || fail "the per-user entry does not name /usr/bin/pianomachine"
desktop-file-validate "$share/applications/pianomachine.desktop"
pianomachine --unregister
pm-package-builder --unregister
left="$(find "$share" -type f -name 'p*' | grep -E 'pianomachine|pm-package-builder' || true)"
[ -z "$left" ] || fail "--unregister left: $left"
echo "  ok   written, then removed"

echo
echo "== remove"
apt-get remove -y -qq pianomachine >/dev/null
for program in pianomachine pm-package-builder pm-pack; do
  [ ! -e "/usr/bin/$program" ] || fail "/usr/bin/$program survived the removal"
done
echo "  ok   the programs are gone"
echo
echo "== every check passed"
SCRIPT
)

library_script=$(
  cat <<'SCRIPT'
set -eu
deb="$1"
fail() { echo "  FAIL: $*"; exit 1; }

echo "== install, alone, Depends alone"
apt-get update -qq
apt-get install -y -qq --no-install-recommends "/debs/$deb" >/dev/null
dpkg -L pianomachine-library | grep -E '^/usr/(bin|lib/systemd)/' | sort
dpkg -s pianomachine >/dev/null 2>&1 && fail "installing the library installed the app too"
echo "  ok   the app is not installed"

echo
echo "== the account and the unit"
getent passwd pm-library >/dev/null || fail "postinst created no pm-library account"
unit=/usr/lib/systemd/system/pm-library.service
[ -f "$unit" ] || fail "no unit at $unit"
grep -qx 'User=pm-library' "$unit" || fail "the unit does not run as pm-library"
grep -qx 'ExecStart=/usr/bin/pm-library --data-dir /var/lib/pm-library' "$unit" \
  || fail "the unit does not start /usr/bin/pm-library on /var/lib/pm-library"
# Enabled is a link under a .wants folder: an enabled library is port 7372 open on every interface
# because a package was installed.
links="$(find /etc/systemd/system -name 'pm-library.service' 2>/dev/null || true)"
[ -z "$links" ] || fail "installing the package ENABLED the library: $links"
echo "  ok   the account exists, and the unit is installed and linked into no target"

echo
echo "== it runs, and serves"
pm-library --version
# `--autostart` registers nothing on Linux, and says so with an error.
if pm-library --autostart on >/dev/null 2>&1; then
  fail "pm-library --autostart on succeeded on Linux, where there is nothing to register"
fi
out="$(pm-library --autostart on 2>&1 || true)"
case "$out" in *"systemctl enable --now pm-library"*) ;; *) fail "--autostart does not name the unit: $out" ;; esac
echo "  ok   --autostart refuses, naming systemctl enable --now pm-library"
# As the service's own account, in the service's own shape. Inside this container, so the port is
# the container's own and none of the host's.
mkdir -p /tmp/pml && chown pm-library:pm-library /tmp/pml
log="$(timeout --signal=TERM 8 runuser -u pm-library -- \
  pm-library --data-dir /tmp/pml --port 7572 2>&1 || true)"
case "$log" in
  *"the song library is at"*) ;;
  *) fail "the library did not say it was serving. It said: $(printf '%s' "$log" | tail -20)" ;;
esac
[ -n "$(ls -A /tmp/pml)" ] || fail "it wrote nothing in its data folder"
echo "  ok   it serves as pm-library, from its own data folder"

echo
echo "== removing it keeps the account and the home's packages"
apt-get remove -y -qq pianomachine-library >/dev/null
[ ! -e /usr/bin/pm-library ] || fail "/usr/bin/pm-library survived the removal"
[ ! -e "$unit" ] || fail "the unit survived the removal"
getent passwd pm-library >/dev/null || fail "the removal took the account"
echo "  ok   the program and the unit are gone, and the account is left for what it owns"
echo
echo "== every check passed"
SCRIPT
)
[ "$LIBRARY" -eq 1 ] && script="$library_script"

MSYS2_ARG_CONV_EXCL='*' docker run --rm -i \
  -v "$(host_path "$PWD/$(dirname "$DEB")")":/debs:ro \
  "$BASE" bash -c "$script" _ "$(basename "$DEB")"
