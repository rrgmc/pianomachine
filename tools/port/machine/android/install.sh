#!/usr/bin/env bash
#
# Installs a built APK on a phone, a tablet or an emulator, and starts it, as
# tools/port/machine/ios/install.sh does for an iPhone or an iPad.
#
#   tools/port/machine/android/install.sh [--pocket] [--release] DEVICE
#
# DEVICE is the serial `adb devices` lists (an emulator's is `emulator-5554`). The APK is the one
# apk.sh wrote (`task build:android:pocket` builds Pocket's); this builds nothing. `install -r` keeps
# the app's data, so the settings and packages already on the device stay.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
DIST_SCRIPT=install

FLAVOR=machine
TYPE=debug
DEVICE=""
for arg in "$@"; do
  case "$arg" in
    --pocket) FLAVOR=pocket ;;
    --release) TYPE=release ;;
    -*) echo "$DIST_SCRIPT: unknown argument $arg" >&2; exit 2 ;;
    *) DEVICE="$arg" ;;
  esac
done
if [ -z "$DEVICE" ]; then
  echo "$DIST_SCRIPT: usage: install.sh [--pocket] [--release] DEVICE; the serial is in: adb devices" >&2
  exit 2
fi

case "$FLAVOR" in
  pocket) PACKAGE=com.rrgmc.pianomachine.pocket ;;
  machine) PACKAGE=com.rrgmc.pianomachine ;;
esac
# Both flavors' activity is the namespace's, whatever the application id.
ACTIVITY=com.rrgmc.pianomachine.MainActivity

ADB="$(sdk_adb)"
if [ -z "$ADB" ]; then
  echo "$DIST_SCRIPT: no adb in the SDK's platform-tools or on PATH." >&2
  exit 1
fi

apk="ports/machine/android/app/build/outputs/apk/$FLAVOR/$TYPE/app-$FLAVOR-$TYPE.apk"
if [ ! -f "$apk" ]; then
  echo "$DIST_SCRIPT: no $apk; build it first: tools/port/machine/android/apk.sh --$FLAVOR" >&2
  exit 1
fi

dist_step "installing $apk on $DEVICE"
"$ADB" -s "$DEVICE" install -r "$apk"
dist_step "starting $PACKAGE"
"$ADB" -s "$DEVICE" shell am start -n "$PACKAGE/$ACTIVITY"
echo "its log:  adb -s $DEVICE logcat -s $( [ "$FLAVOR" = pocket ] && echo pm-pocket || echo pianomachine ) SDL"
