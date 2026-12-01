#!/usr/bin/env bash
#
# Builds the Linux tarball, in the same container as the .deb, as KaraokeMachine's
# tools/platform/linux/tarball.sh does.
#
#   tools/platform/linux/tarball.sh              # build the image if needed, stage, then the tarball
#   tools/platform/linux/tarball.sh --no-build   # archive what dist/bin/linux already holds
#   tools/platform/linux/tarball.sh -v
#
#   -> dist/tarball/linux/pianomachine-<version>-<target>.tar.gz
#
# Check it with tools/platform/linux/verify-tarball.sh.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=tarball
. tools/platform/linux/image-tag.sh

BUILD=1
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    *)
      echo "tarball: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

docker_require
image_ensure
echo
if [ "$BUILD" -eq 1 ]; then
  in_image bash tools/platform/linux/stage-in-container.sh
fi
in_image bash tools/platform/linux/tarball-in-container.sh
