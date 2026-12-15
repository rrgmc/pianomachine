#!/usr/bin/env bash
#
# Builds the Debian package of every PianoMachine program, in a container, as KaraokeMachine's
# tools/platform/linux/deb.sh does.
#
#   tools/platform/linux/deb.sh              # build the image if needed, stage, then the .deb
#   tools/platform/linux/deb.sh --no-build   # package what dist/bin/linux already holds
#   tools/platform/linux/deb.sh --library    # pianomachine-library instead: pm-library and its unit
#   tools/platform/linux/deb.sh --rebuild    # rebuild the image from scratch first
#   tools/platform/linux/deb.sh --shell      # a shell in the build image
#   tools/platform/linux/deb.sh -v
#
#   -> dist/deb/linux/pianomachine_<version>-1_<arch>.deb
#   -> dist/deb/linux/pianomachine-library_<version>-1_<arch>.deb   (--library)
#
# Both come from the same staging (tools/dist/bin.sh builds pm-library with the rest), so a run of
# each, the second with --no-build, is what the release does.
#
# **Why a container.** The package has to link against the glibc of the distribution it is for, and
# this is developed on Windows: tools/platform/linux/Dockerfile names Debian 13 in its FROM line, and
# that line is the compatibility floor. Nothing Linux has to be installed on the developer's machine.
# The architecture is the Docker host's: an arm64 runner builds the arm64 package.
#
# Requirements: Docker. Check the package with tools/platform/linux/verify-deb.sh (--library for the
# library's).

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=deb
. tools/platform/linux/image-tag.sh

BUILD=1
REBUILD=""
SHELL_ONLY=0
PACKAGE=()
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    --rebuild) REBUILD=--rebuild ;;
    --shell) SHELL_ONLY=1 ;;
    --library) PACKAGE=(--library) ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    *)
      echo "deb: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

docker_require
image_ensure $REBUILD
echo

if [ "$SHELL_ONLY" -eq 1 ]; then
  MSYS2_ARG_CONV_EXCL='*' docker run --rm -it -v "$(host_path "$PWD")":/src -v "$VOLUME":/build "$IMAGE" bash
  exit
fi

if [ "$BUILD" -eq 1 ]; then
  in_image bash tools/platform/linux/stage-in-container.sh
fi
in_image bash tools/platform/linux/deb-in-container.sh "${PACKAGE[@]+"${PACKAGE[@]}"}"
