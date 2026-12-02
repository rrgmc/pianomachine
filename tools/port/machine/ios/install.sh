#!/usr/bin/env bash
#
# Builds the app signed for an iPad and installs and starts it there, as KaraokeMachine's machine is
# deployed (its ports/machine/ios notes).
#
#   tools/port/machine/ios/install.sh DEVICE [cargo arguments...]
#
# DEVICE is the iPad's identifier, as `xcrun devicectl list devices` prints it. The iPad must be
# paired, in developer mode and unlocked: a locked iPad fails with CoreDeviceError 12040, "the
# developer disk image could not be mounted", whose last line says it is locked.
#
# **Two builds**: build.sh's own compile is unsigned, which is right for a check and wrong for
# installing, so it is skipped (`--no-app`) and the app is compiled again here, signed with the
# development team in project.yml. `-allowProvisioningUpdates` lets Xcode make the profile for the
# bundle identifier the first time. **Release**, because a debug static library is several hundred
# megabytes and its synthesizer is slow.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

DEVICE="${1:-}"
if [ -z "$DEVICE" ]; then
  echo "install: usage: install.sh DEVICE; the identifier is in: xcrun devicectl list devices" >&2
  exit 2
fi
shift

XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

tools/port/machine/ios/build.sh --release --device-only --no-app "$@"

echo "== compiling the app, signed (Release)"
log=ports/machine/ios/build/xcodebuild-signed.log
if ! (cd ports/machine/ios && xcodebuild \
  -project PianoMachine.xcodeproj \
  -scheme PianoMachine \
  -configuration Release \
  -destination 'generic/platform=iOS' \
  -derivedDataPath build/dd \
  -allowProvisioningUpdates \
  build) >"$log" 2>&1; then
  echo "install: the signed build failed. The errors, from $log:" >&2
  grep -E 'error:' "$log" >&2 || tail -30 "$log" >&2
  exit 1
fi

app=ports/machine/ios/build/dd/Build/Products/Release-iphoneos/PianoMachine.app
echo "== installing on $DEVICE"
xcrun devicectl device install app --device "$DEVICE" "$app"
# `--terminate-existing`, or a running copy keeps the screen and the new one seems not to start.
xcrun devicectl device process launch --terminate-existing --device "$DEVICE" com.rrgmc.pianomachine
