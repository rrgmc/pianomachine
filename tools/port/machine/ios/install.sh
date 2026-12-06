#!/usr/bin/env bash
#
# Builds an app signed for a device and installs and starts it there, as KaraokeMachine's machine
# is deployed (its ports/machine/ios notes): the iPad app, or with --pocket PianoMachine Pocket on an
# iPhone.
#
#   tools/port/machine/ios/install.sh [--pocket] DEVICE [cargo arguments...]
#
# DEVICE is the iPad's or the iPhone's identifier, as `xcrun devicectl list devices` prints it. The
# device must be paired, in developer mode and unlocked: a locked one fails with CoreDeviceError
# 12040, "the developer disk image could not be mounted", whose last line says it is locked.
#
# **Two builds**: build.sh's own compile is unsigned, which is right for a check and wrong for
# installing, so it is skipped (`--no-app`) and the app is compiled again here, signed with the
# development team in project.yml. `-allowProvisioningUpdates` lets Xcode make the profile for the
# bundle identifier the first time. **Release**, because a debug static library is several hundred
# megabytes and its synthesizer is slow.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

POCKET_ARG=()
TARGET=PianoMachine
BUNDLE_ID=com.rrgmc.pianomachine
if [ "${1:-}" = "--pocket" ]; then
  POCKET_ARG=(--pocket)
  TARGET=PianoMachinePocket
  BUNDLE_ID=com.rrgmc.pianomachine.pocket
  shift
fi

DEVICE="${1:-}"
if [ -z "$DEVICE" ]; then
  echo "install: usage: install.sh [--pocket] DEVICE; the identifier is in: xcrun devicectl list devices" >&2
  exit 2
fi
shift

XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

tools/port/machine/ios/build.sh ${POCKET_ARG+"${POCKET_ARG[@]}"} --release --device-only --no-app "$@"

echo "== compiling $TARGET, signed (Release)"
log=ports/machine/ios/build/xcodebuild-signed.log
if ! (cd ports/machine/ios && xcodebuild \
  -project PianoMachine.xcodeproj \
  -scheme "$TARGET" \
  -configuration Release \
  -destination 'generic/platform=iOS' \
  -derivedDataPath build/dd \
  -allowProvisioningUpdates \
  build) >"$log" 2>&1; then
  echo "install: the signed build failed. The errors, from $log:" >&2
  grep -E 'error:' "$log" >&2 || tail -30 "$log" >&2
  exit 1
fi

app="ports/machine/ios/build/dd/Build/Products/Release-iphoneos/$TARGET.app"
echo "== installing on $DEVICE"
xcrun devicectl device install app --device "$DEVICE" "$app"
# `--terminate-existing`, or a running copy keeps the screen and the new one seems not to start.
xcrun devicectl device process launch --terminate-existing --device "$DEVICE" "$BUNDLE_ID"
