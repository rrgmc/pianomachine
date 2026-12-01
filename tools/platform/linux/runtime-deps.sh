# shellcheck shell=bash
#
# What the tarball and the portable copy need from the system they run on, per distribution family,
# as KaraokeMachine's tools/platform/linux/runtime-deps.sh.
#
#   . tools/platform/linux/runtime-deps.sh
#   runtime_deps_for <family>            # one family's list, on one line
#   runtime_deps_install_cmd <family>    # the command that installs it
#   runtime_deps_readme_block            # the block README.txt shows
#
# Sourced by verify-tarball.sh, which installs exactly these in a clean container and starts every
# program there, and by tarball-in-container.sh, which writes them into the README; one list for both.
#
# SDL3 and SDL3_ttf are compiled into the app and the instrument bank is inside every program that
# plays, so what is left is what SDL opens at run time, ALSA, and a font for the app's words.

deps_debian="libx11-6 libxext6 libxrandr2 libxcursor1 libxi6 libxfixes3 libxss1 libxtst6
             libxrender1 libdrm2 libgbm1 libegl1 libgl1 libgles2 libgl1-mesa-dri libudev1
             libasound2t64 fonts-dejavu-core"
deps_fedora="libX11 libXext libXrandr libXcursor libXi libXfixes libXScrnSaver libXtst
             libXrender libdrm mesa-libgbm mesa-libEGL mesa-libGL mesa-dri-drivers
             systemd-libs alsa-lib dejavu-sans-fonts"
deps_arch="libx11 libxext libxrandr libxcursor libxi libxfixes libxss libxtst libxrender
           libdrm mesa systemd-libs alsa-lib ttf-dejavu"

runtime_deps_for() { # <family>
  case "$1" in
    debian) printf '%s' "$deps_debian" ;;
    fedora) printf '%s' "$deps_fedora" ;;
    arch) printf '%s' "$deps_arch" ;;
    *)
      echo "runtime-deps: unknown family '$1'" >&2
      return 1
      ;;
  esac | tr -s '[:space:]' ' '
}

runtime_deps_install_cmd() { # <family>
  case "$1" in
    debian) printf 'apt-get update -qq && apt-get install -y -qq --no-install-recommends %s >/dev/null' "$(runtime_deps_for debian)" ;;
    fedora) printf 'dnf install -y -q %s >/dev/null' "$(runtime_deps_for fedora)" ;;
    arch) printf 'pacman -Syu --noconfirm --needed %s >/dev/null' "$(runtime_deps_for arch)" ;;
    *)
      echo "runtime-deps: unknown family '$1'" >&2
      return 1
      ;;
  esac
}

runtime_deps_readme_block() {
  _rd_row "Debian, Ubuntu" "$(runtime_deps_for debian)"
  _rd_row "Fedora" "$(runtime_deps_for fedora)"
  _rd_row "Arch" "$(runtime_deps_for arch)"
}

# A label and its list, wrapped under the first package.
_rd_row() { # <label> <words>
  printf '%s' "$2" | awk -v label="$1" '
    BEGIN { indent = "                   "; width = 98 }
    {
      line = sprintf("  %-17s", label)
      for (i = 1; i <= NF; i++) {
        if (length(line) + 1 + length($i) > width) { print line; line = indent }
        line = line (line ~ / $/ || line == indent ? "" : " ") $i
      }
      print line
    }'
}
