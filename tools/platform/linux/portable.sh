#!/usr/bin/env bash
#
# Builds the Linux portable copy, in the same container as the .deb and the tarball, as
# KaraokeMachine's tools/platform/linux/portable.sh does: the build image stages the programs, and
# tools/dist/portable.sh archives them there with --from.
#
#   tools/platform/linux/portable.sh              # build the image if needed, stage, then archive
#   tools/platform/linux/portable.sh --no-build   # archive what dist/bin/linux already holds
#   tools/platform/linux/portable.sh -v
#
#   -> dist/portable/linux/pianomachine-portable-<version>-linux-<arch>.tar.gz

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=portable
. tools/platform/linux/image-tag.sh

BUILD=1
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    *)
      echo "portable: unknown option $arg" >&2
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
in_image bash tools/dist/portable.sh --from dist/bin/linux
