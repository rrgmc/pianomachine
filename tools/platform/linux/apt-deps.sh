#!/usr/bin/env bash
#
# Installs the system libraries a Linux build of this workspace needs, as KaraokeMachine's
# tools/platform/linux/apt-deps.sh does.
#
#   tools/platform/linux/apt-deps.sh
#
# **One list, read by the release workflow and baked into the build image**, so the two cannot
# disagree. SDL3 and SDL3_ttf are compiled from source (`build-from-source-static`) and `cpal` binds
# ALSA. It is SDL's own README-linux list rather than a minimal one, deliberately: SDL's CMake stops
# at the first missing package and names only that one, so trimming it costs a build per package to
# rediscover.

set -euo pipefail

for arg in "$@"; do
  case "$arg" in
    -h | --help)
      sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "apt-deps: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

# Root in a container, an unprivileged user with passwordless sudo on a CI runner.
SUDO=""
if [ "$(id -u)" -ne 0 ]; then
  if command -v sudo >/dev/null 2>&1; then
    SUDO="sudo"
  else
    echo "apt-deps: not root and no sudo; run this as root or install sudo." >&2
    exit 1
  fi
fi

PKGS=(
  cmake pkg-config
  libasound2-dev libpulse-dev libudev-dev
  libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxi-dev libxfixes-dev
  libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgl1-mesa-dev
  libxss-dev libxtst-dev libxrender-dev libxinerama-dev
  libibus-1.0-dev libdbus-1-dev libdrm-dev libgbm-dev libgles2-mesa-dev
  libdecor-0-dev libpipewire-0.3-dev libsamplerate0-dev wayland-protocols
)

echo "apt-deps: installing ${#PKGS[@]} package(s)"
$SUDO apt-get update
$SUDO apt-get install -y --no-install-recommends "${PKGS[@]}"
