#!/usr/bin/env bash
#
# Packages the Android app's APK, or its App Bundle for Google Play, with Gradle, from the libraries build.sh and stage.sh left in its
# jniLibs. KaraokeMachine runs Gradle from its Taskfile (`build:android:gradle`); here it is a
# script, because the version and the SDK have to be found first.
#
#   tools/port/machine/android/apk.sh              # debug
#   tools/port/machine/android/apk.sh --release    # release: not debuggable, the release key if set
#   tools/port/machine/android/apk.sh --bundle     # the release as an App Bundle (.aab), for Google Play
#   tools/port/machine/android/apk.sh --check      # the shell's unit tests and lint, no APK
#
# Anything else goes to Gradle. It stages the font first (assets.sh), then runs
# `gradlew assemble<Type>` (or `bundleRelease`) with:
#
#   - **`-PappVersion`, Cargo.toml's workspace version**, as the iOS build hands `PM_VERSION` to
#     xcodegen: the APK's versionName and versionCode come from it and nowhere else;
#   - **`ANDROID_HOME`** found as ndk.sh finds the NDK, so no `local.properties` is needed.
#
# The APK is ports/machine/android/app/build/outputs/apk/<type>/app-<type>.apk. A release APK is
# signed with the release key when `PM_ANDROID_KEYSTORE` or a `keystore.local.properties` names one,
# else the debug key; app/build.gradle.kts says which, and BUILDING.md how to set it. A release APK
# is also copied to dist/apk/android/ under the name a release gives it
# (`pianomachine-<version>-android.apk`), and tools/port/apk-signer.sh says which key signed it.
#
# **The bundle is the release APK in the form Google Play takes**: the same Gradle build type, so the
# same libraries, version and key, copied beside the APK as `pianomachine-<version>-android.aab`. No
# device installs it; Play makes an APK for each device from it (ports/machine/android/README.md).

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
DIST_SCRIPT=apk

TYPE=debug
CHECK=
KIND=apk
GRADLE_ARGS=()
for arg in "$@"; do
  case "$arg" in
    --release) TYPE=release ;;
    --bundle)
      TYPE=release
      KIND=aab
      ;;
    --check) CHECK=1 ;;
    *) GRADLE_ARGS+=("$arg") ;;
  esac
done

java_require || exit 1
sdk_require || exit 1

tools/port/machine/android/assets.sh

version="$(dist_version)"
capital() { printf '%s%s' "$(printf '%s' "${1:0:1}" | tr '[:lower:]' '[:upper:]')" "${1:1}"; }
if [ -n "$CHECK" ]; then
  # **What the shell's own code is checked with**: its unit tests (src/test) and lint with warnings
  # as errors. Neither needs the native libraries staged, so no cargo run comes first.
  tasks=(testDebugUnitTest lintDebug)
elif [ "$KIND" = aab ]; then
  tasks=(bundleRelease)
else
  tasks=("assemble$(capital "$TYPE")")
fi

# **The release key's local file, from the main checkout when this is a worktree**: it is ignored by
# git, so a new worktree has none, and copying a password file into every one is worse than looking.
# Gradle reads this checkout's own first; the environment's PM_ANDROID_KEYSTORE wins over both.
KEY_PROPERTIES=ports/machine/android/keystore.local.properties
if [ ! -f "$KEY_PROPERTIES" ]; then
  main="$(git worktree list --porcelain 2>/dev/null | sed -n '1s/^worktree //p')"
  if [ -n "$main" ] && [ -f "$main/$KEY_PROPERTIES" ]; then
    GRADLE_ARGS+=("-PkeystoreProperties=$main/$KEY_PROPERTIES")
  fi
fi

dist_step "packaging ($TYPE $KIND) $version"
dist_detail "SDK: $ANDROID_HOME"
# The POSIX gradlew through bash on every platform, as KaraokeMachine's Taskfile does: `gradlew.bat`
# needs `cmd`, which does not take the directory `-p` names.
bash ports/machine/android/gradlew -p ports/machine/android --console=plain \
  "-PappVersion=$version" "${tasks[@]}" ${GRADLE_ARGS+"${GRADLE_ARGS[@]}"}

if [ -n "$CHECK" ]; then
  dist_step "checked: unit tests and lint pass"
  exit 0
fi

echo
dist_step "packaged"
outputs=ports/machine/android/app/build/outputs
apk="$outputs/apk/$TYPE/app-$TYPE.apk"
[ "$KIND" = apk ] || apk="$outputs/bundle/release/app-release.aab"
[ -f "$apk" ] || { echo "$DIST_SCRIPT: Gradle wrote no $apk" >&2; exit 1; }
dist_detail "$(printf '%s  %s' "$apk" "$(du -h "$apk" | cut -f1)")"
if [ "$TYPE" = release ]; then
  # **A release APK or bundle is staged under its release name**, in dist/apk/android/, as the iOS build leaves
  # its .ipa in dist/ipa/ios/: tools/dist/release.sh takes it from there, and refuses it if the debug
  # key signed it.
  staged="dist/apk/android/pianomachine-$version-android.$KIND"
  mkdir -p dist/apk/android
  cp "$apk" "$staged"
  dist_detail "staged   $staged"
  bash tools/port/apk-signer.sh "$staged"
fi
