#!/usr/bin/env bash
#
# Inside the build image: stages every program into dist/bin/linux with tools/dist/bin.sh, the step
# every Linux carrier starts from. Run by deb.sh, tarball.sh and portable.sh unless they are given
# --no-build; not meant to be run directly.
#
# The build output stays in the image's volume (CARGO_TARGET_DIR=/build/target); only the staged
# executables land in the checkout.

set -euo pipefail

cd /src

. tools/dist/common.sh
DIST_SCRIPT=stage

dist_step "stage (tools/dist/bin.sh)"
started=$SECONDS
args=()
if dist_verbose; then args=(-v); fi
bash tools/dist/bin.sh "${args[@]+"${args[@]}"}"
printf '   staged in %s\n' "$(dist_elapsed "$started")"
echo
