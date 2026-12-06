#!/usr/bin/env bash
#
# Unpacks the tarball and the portable copy in clean containers of other distributions, with only the
# runtime libraries runtime-deps.sh lists, and starts every program there, as KaraokeMachine's
# tools/platform/linux/verify-tarball.sh does.
#
#   tools/platform/linux/verify-tarball.sh                    # Debian 13 and Fedora 42
#   tools/platform/linux/verify-tarball.sh --image fedora:42  # one image
#
# In each it checks that every program starts with nothing inherited, that the app draws a frame
# with SDL's dummy video driver, and that install.sh puts the menu entries under ~/.local/share and
# `install.sh --uninstall` takes them away. The lists in runtime-deps.sh are what make it pass, and
# the README the tarball carries prints the same lists.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=verify-tarball
. tools/platform/linux/runtime-deps.sh

IMAGES=(debian:13-slim fedora:42)
while [ $# -gt 0 ]; do
  case "$1" in
    --image)
      shift
      IMAGES=("$1")
      ;;
    *)
      echo "verify-tarball: unknown option $1" >&2
      exit 2
      ;;
  esac
  shift
done

TARBALL="$(ls -t dist/tarball/linux/*.tar.gz 2>/dev/null | head -1 || true)"
PORTABLE="$(ls -t dist/portable/linux/*.tar.gz 2>/dev/null | head -1 || true)"
if [ -z "$TARBALL" ]; then
  echo "verify-tarball: no tarball in dist/tarball/linux; run tools/platform/linux/tarball.sh first." >&2
  exit 1
fi

script=$(
  cat <<'SCRIPT'
set -eu
install_cmd="$1" tarball="$2" portable="$3"
fail() { echo "  FAIL: $*"; exit 1; }
echo "== the runtime libraries, and nothing else"
sh -c "$install_cmd"
# What unpacking needs, which a minimal image may lack: not a dependency of the programs.
command -v tar >/dev/null 2>&1 || dnf install -y -q tar gzip >/dev/null

check_folder() { # <folder>
  cd "$1"
  for program in pianomachine pianomachine-pocket pm-package-builder; do
    env -i HOME=/tmp PATH=/usr/bin:/bin "./$program" --help >/dev/null || fail "$program will not start"
  done
  env -i HOME=/tmp PATH=/usr/bin:/bin ./pm-package-builder --version
  out="$(./pm-pack 2>&1 || true)"
  case "$out" in *usage*) ;; *) fail "pm-pack: $out" ;; esac
  env -i HOME=/tmp/frame PATH=/usr/bin:/bin SDL_VIDEO_DRIVER=dummy \
    ./pianomachine --no-api --no-download --screenshot /tmp/frame.bmp >/dev/null 2>&1 \
    || fail "the app did not draw its browser"
  [ -s /tmp/frame.bmp ] || fail "no frame was written"
  rm -f /tmp/frame.bmp
  env -i HOME=/tmp/frame PATH=/usr/bin:/bin SDL_VIDEO_DRIVER=dummy \
    ./pianomachine-pocket --screenshot /tmp/frame.bmp >/dev/null 2>&1 \
    || fail "Pocket did not draw its song list"
  [ -s /tmp/frame.bmp ] || fail "Pocket wrote no frame"
  rm -f /tmp/frame.bmp
  echo "  ok   every program starts, and the app and Pocket draw a frame"
  cd /
}

echo "== the tarball"
mkdir -p /t && tar -xzf "/dist/$tarball" -C /t
dir="$(echo /t/*)"
check_folder "$dir"
export HOME=/tmp/user
mkdir -p "$HOME"
"$dir/install.sh" >/dev/null
for f in applications/pianomachine.desktop applications/pianomachine-pocket.desktop \
         applications/pm-package-builder.desktop \
         mime/packages/pianomachine-package.xml mime/packages/pm-package-builder.xml; do
  [ -f "$HOME/.local/share/$f" ] || fail "install.sh wrote no $f"
done
grep -q "^Exec=$dir/pianomachine %f$" "$HOME/.local/share/applications/pianomachine.desktop" \
  || fail "the menu entry does not point into the folder"
grep -q "^Exec=$dir/pianomachine-pocket %f$" "$HOME/.local/share/applications/pianomachine-pocket.desktop" \
  || fail "Pocket's menu entry does not point into the folder"
"$dir/install.sh" --uninstall >/dev/null
[ ! -e "$HOME/.local/share/applications/pianomachine.desktop" ] || fail "--uninstall left the entry"
[ ! -e "$HOME/.local/share/applications/pianomachine-pocket.desktop" ] || fail "--uninstall left Pocket's entry"
echo "  ok   install.sh adds the menu entries, --uninstall removes them"

if [ -n "$portable" ]; then
  echo "== the portable copy"
  mkdir -p /p && tar -xzf "/dist/$portable" -C /p
  check_folder "$(echo /p/*)"
fi
echo "== every check passed"
SCRIPT
)

for image in "${IMAGES[@]}"; do
  case "$image" in
    debian:* | ubuntu:*) family=debian ;;
    fedora:*) family=fedora ;;
    archlinux:*) family=arch ;;
    *)
      echo "verify-tarball: no runtime list for $image" >&2
      exit 2
      ;;
  esac
  echo "verifying $(basename "$TARBALL")${PORTABLE:+ and $(basename "$PORTABLE")} in $image"
  MSYS2_ARG_CONV_EXCL='*' docker run --rm -i \
    -v "$(host_path "$PWD/dist")":/dist:ro \
    "$image" bash -c "$script" _ "$(runtime_deps_install_cmd "$family")" \
    "${TARBALL#dist/}" "${PORTABLE#dist/}"
  echo
done
