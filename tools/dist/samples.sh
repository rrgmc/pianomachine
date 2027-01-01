#!/usr/bin/env bash
#
# Builds the sample songs that the iOS and Android apps carry (`pm-machine-core`'s `samples`) into OUT,
# a `.pmpkg`: the public-domain tunes of the README's pictures, from tools/dev/screenshots/demo.json.
# tools/port/machine/{ios,android}/assets.sh stage it.
#
#   tools/dist/samples.sh OUT.pmpkg
set -euo pipefail

out="${1:?usage: samples.sh OUT.pmpkg}"
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
cd "$(dirname "$0")/../.."

mkdir -p "$(dirname "$out")"
# For this computer, whatever target the app is being built for.
cargo run --locked -q -p pm-pack -- build tools/dev/screenshots/demo.json "$out" >/dev/null
