#!/usr/bin/env bash
#
# Builds an app for iOS: the Rust static library for the device and the simulator, the
# xcframework holding them, the Xcode project, and the app. Copied from KaraokeMachine's
# tools/port/machine/ios/build.sh, without its video decoder.
#
#   tools/port/machine/ios/build.sh [--release] [--device-only | --sim-only] [--no-app] [--no-midi]
#   tools/port/machine/ios/build.sh --release --device-only --ipa
#                                   # ...and dist/ipa/ios/pianomachine-<version>-ios-unsigned.ipa
#
# The app is one, for the iPhone and the iPad (`pm-machine-ios`, the Xcode target PianoMachine).
# --device-only  skips the simulator's slice (a whole second SDL build)
# --sim-only     skips the device's slice, and compiles the app for the simulator
# --no-app       stops after generating the project
# --no-midi      builds without MIDI in and out, which is otherwise on: a piano over MIDI is what
#                the iPad is for
# --ipa          packages the app just compiled as the release's unsigned .ipa; needs --release and
#                the device's slice, with MIDI, as KaraokeMachine's --ipa
#
# Anything else goes to cargo. Prerequisites, all checked before anything is built:
#   - Xcode, with the iOS platform (not only the Command Line Tools)
#   - rustup target add aarch64-apple-ios aarch64-apple-ios-sim
#   - brew install xcodegen

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=build

# **Must match `deploymentTarget.iOS` in ports/machine/ios/project.yml.** The C code cargo compiles
# obeys this variable and Xcode compiles main.m against its own setting; a mismatch is a link error
# inside Xcode naming object files.
MIN_IOS=15.0
export IPHONEOS_DEPLOYMENT_TARGET="$MIN_IOS"
# SDL3's CMake build declares an old minimum, and CMake 4 refuses it (the FreeType inside SDL3_ttf
# fails with an error naming neither). The Taskfile sets it too; this is for running the script alone.
export CMAKE_POLICY_VERSION_MINIMUM="${CMAKE_POLICY_VERSION_MINIMUM:-3.5}"

PORT=ports/machine/ios
OUT=$PORT/Frameworks
# The library exports this header's functions, which main.m calls.
HEADER=crates/machine/pm-machine-ios/include/pm_machine.h

SLICES=("device" "sim")
APP=1
MIDI=1
IPA=0
CARGO_ARGS=()
for arg in "$@"; do
  case "$arg" in
    --device-only) SLICES=("device") ;;
    --sim-only) SLICES=("sim") ;;
    --no-app) APP=0 ;;
    --no-midi) MIDI=0 ;;
    --ipa) IPA=1 ;;
    *) CARGO_ARGS+=("$arg") ;;
  esac
done

CRATE=pm-machine-ios
XCF=PmMachine
TARGET=PianoMachine
ICON=icon/pianomachine-1024.png
ICON_SET=$PORT/PianoMachine/Assets.xcassets/AppIcon.appiconset
CARRIER=pianomachine
ARCHIVE="lib${CRATE//-/_}.a"
BUILD=$PORT/build/lib/$CRATE

# App Store Connect refuses an app whose icon has an alpha channel, and only once it is uploaded.
if ! sips -g hasAlpha "$ICON" | grep -q 'hasAlpha: no'; then
  echo "$DIST_SCRIPT: $ICON has an alpha channel, which the App Store refuses. Run: task icon" >&2
  exit 1
fi

triple_of() {
  case "$1" in
    device) echo "aarch64-apple-ios" ;;
    sim) echo "aarch64-apple-ios-sim" ;;
  esac
}

# -- Xcode ---------------------------------------------------------------------------------------
#
# **`DEVELOPER_DIR` for this process rather than `sudo xcode-select -s`**: xcode-select often points
# at the Command Line Tools, which have no iOS SDK. A `DEVELOPER_DIR` already set still wins.
XCODE="${XCODE:-/Applications/Xcode.app}"
if [ ! -d "$XCODE" ]; then
  echo "$DIST_SCRIPT: no Xcode at $XCODE; install it, or set XCODE to its path." >&2
  exit 1
fi
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

# The iOS platform is a download of its own; without it every destination is reported ineligible.
if ! xcodebuild -showsdks 2>/dev/null | grep -q -- '-sdk iphoneos'; then
  echo "$DIST_SCRIPT: no iOS platform in $XCODE." >&2
  echo "       Run: xcodebuild -downloadPlatform iOS" >&2
  exit 1
fi

for slice in "${SLICES[@]}"; do
  triple="$(triple_of "$slice")"
  if ! rustup target list --installed | grep -qx "$triple"; then
    echo "$DIST_SCRIPT: the $triple target is not installed." >&2
    echo "       Run: rustup target add aarch64-apple-ios aarch64-apple-ios-sim" >&2
    exit 1
  fi
done

XCODEGEN="${XCODEGEN:-$(command -v xcodegen || true)}"
if [ -z "$XCODEGEN" ]; then
  echo "$DIST_SCRIPT: no xcodegen found; brew install xcodegen, or set XCODEGEN." >&2
  exit 1
fi

# **The bundle's version is Cargo.toml's**: project.yml says `${PM_VERSION}`, which xcodegen
# expands from this export, so there is no copy to bump by hand and fall behind.
version="$(dist_version)"
export PM_VERSION="$version"
# **The build number comes from the version too**, as Android's versionCode does (1.33.0 is 13300): the
# App Store refuses one it has had for the same version, and a number raised by hand is forgotten.
PM_BUILD="$(awk -F'[.-]' '{ print $1 * 10000 + $2 * 100 + $3 }' <<<"$version")"
export PM_BUILD

# -- Build ---------------------------------------------------------------------------------------

profile="debug"
for arg in ${CARGO_ARGS+"${CARGO_ARGS[@]}"}; do [ "$arg" = "--release" ] && profile="release"; done
features=""
[ "$MIDI" = "1" ] && features="midi"

# **The refusals are about what goes on a release page**: a debug build is slow, a simulator build
# installs on no device, and one without MIDI lacks what the apps are for; a file name says none of
# it.
if [ "$IPA" = "1" ]; then
  why=""
  [ "$APP" = "1" ] || why="--ipa packages the app, which --no-app declines to build."
  [ "$profile" = "release" ] || why="--ipa needs --release; a debug build is not a carrier."
  [ "${SLICES[*]}" != "sim" ] || why="--ipa needs the device's slice, not --sim-only."
  [ "$MIDI" = "1" ] || why="--ipa carries MIDI; --no-midi is not a carrier."
  if [ -n "$why" ]; then
    echo "$DIST_SCRIPT: $why" >&2
    exit 2
  fi
fi

dist_step "building $TARGET for ${SLICES[*]} (iOS $MIN_IOS, $profile)"
dist_detail "features: ${features:-<none>}"
dist_detail "developer dir: $DEVELOPER_DIR"

for slice in "${SLICES[@]}"; do
  # `--lib`: the package has no binary; an app links the archive.
  cargo build --locked -p "$CRATE" --lib --target "$(triple_of "$slice")" \
    --features "$features" ${CARGO_ARGS+"${CARGO_ARGS[@]}"}
done

# -- Assemble ------------------------------------------------------------------------------------

target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"

# `-create-xcframework` refuses an output that exists.
rm -rf "$OUT/$XCF.xcframework" "$BUILD"
mkdir -p "$OUT"

args=()
for slice in "${SLICES[@]}"; do
  triple="$(triple_of "$slice")"
  archive="$target_dir/$triple/$profile/$ARCHIVE"
  if [ ! -f "$archive" ]; then
    echo "$DIST_SCRIPT: $slice produced no archive at $archive" >&2
    exit 1
  fi
  mkdir -p "$BUILD/$slice/inc"
  cp "$archive" "$BUILD/$slice/"
  cp "$HEADER" "$BUILD/$slice/inc/"
  args+=(-library "$BUILD/$slice/$ARCHIVE" -headers "$BUILD/$slice/inc")
done

dist_step "assembling $XCF.xcframework"
# **Two `-library` arguments, never one fat archive**: both slices are arm64, and `lipo` would
# merge them into something no linker can tell apart.
xcodebuild -create-xcframework "${args[@]}" -output "$OUT/$XCF.xcframework" >/dev/null

# -- The assets and the icon ---------------------------------------------------------------------
#
# Before the project, because xcodegen writes a reference to a folder that has to exist.
tools/port/machine/ios/assets.sh
cp "$ICON" "$ICON_SET/icon-1024.png"

dist_step "generating the Xcode project"
(cd "$PORT" && "$XCODEGEN" generate --quiet)

# -- Compile the app -----------------------------------------------------------------------------
#
# **Generating a project is not compiling it**: xcodegen reads no line of main.m. Unsigned
# (`CODE_SIGNING_ALLOWED=NO`), because the question here is whether it compiles; Xcode signs it on
# Run, and `task install:ios` signs it for a device. The log is printed only on failure.
if [ "$APP" = "1" ]; then
  case "$profile" in
    release) configuration=Release ;;
    *) configuration=Debug ;;
  esac
  if [ "${SLICES[*]}" = "sim" ]; then
    destination='generic/platform=iOS Simulator'
    products="$configuration-iphonesimulator"
  else
    destination='generic/platform=iOS'
    products="$configuration-iphoneos"
  fi
  dist_step "compiling the app ($configuration, $destination)"
  app_log="$PORT/build/xcodebuild.log"
  mkdir -p "$(dirname "$app_log")"
  if ! (cd "$PORT" && xcodebuild \
    -project PianoMachine.xcodeproj \
    -scheme "$TARGET" \
    -configuration "$configuration" \
    -destination "$destination" \
    -derivedDataPath build/dd \
    CODE_SIGNING_ALLOWED=NO \
    build) >"$app_log" 2>&1; then
    echo >&2
    echo "$DIST_SCRIPT: the app did not compile. The errors, from $app_log:" >&2
    grep -E 'error:' "$app_log" >&2 || tail -30 "$app_log" >&2
    exit 1
  fi
  APP_BUNDLE="$PORT/build/dd/Build/Products/$products/$TARGET.app"
  # The expansion is xcodegen's, so whether it happened is checked on what was built.
  bundled="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP_BUNDLE/Info.plist" 2>/dev/null || true)"
  if [ "$bundled" != "$version" ]; then
    echo "$DIST_SCRIPT: the app says version '$bundled' where Cargo.toml says $version." >&2
    exit 1
  fi
  # **Code that can reach the camera, which nothing here uses on iOS.** App Store Connect refuses such
  # an app unless `Info.plist` says what the camera is for, and only after the upload. A library can
  # bring the code in: SDL did, until `pm-display`'s Cargo.toml left its camera part out. A debug
  # build keeps the app's code in a library beside the executable.
  if ! /usr/libexec/PlistBuddy -c 'Print :NSCameraUsageDescription' "$APP_BUNDLE/Info.plist" >/dev/null 2>&1; then
    for binary in "$APP_BUNDLE/$TARGET" "$APP_BUNDLE"/*.dylib "$APP_BUNDLE"/Frameworks/*.dylib \
      "$APP_BUNDLE"/Frameworks/*.framework/*; do
      # A pattern that matches nothing stays as it is, and a framework holds more than its library.
      [ -f "$binary" ] && file -b "$binary" | grep -q 'Mach-O' || continue
      # Into a variable first: a failing `nm` stops the script instead of passing for a clean app.
      undefined="$(xcrun nm -u "$binary")"
      if grep -qF '_OBJC_CLASS_$_AVCaptureDevice' <<<"$undefined"; then
        echo "$DIST_SCRIPT: $binary can reach the camera (AVCaptureDevice), and Info.plist has no" >&2
        echo "       NSCameraUsageDescription: App Store Connect would refuse the app." >&2
        exit 1
      fi
    done
  fi
fi

# -- The carrier ---------------------------------------------------------------------------------
#
# Named from Cargo.toml's version, the one the bundle says it is; release.sh
# looks for it under that name.
if [ "$IPA" = "1" ]; then
  IPA_PATH="dist/ipa/ios/$CARRIER-$version-ios-unsigned.ipa"
  mkdir -p "$(dirname "$IPA_PATH")"
  dist_step "packaging the .ipa"
  dist_ipa "$APP_BUNDLE" "$IPA_PATH"
fi

echo
echo "built:"
for slice in "${SLICES[@]}"; do
  printf '  %-8s %s\n' "$slice" "$(du -h "$BUILD/$slice/$ARCHIVE" | cut -f1)"
done
if [ "$APP" = "1" ]; then
  printf '  %-8s %s %s\n' "app" "$(du -sh "$APP_BUNDLE" | cut -f1)" "$APP_BUNDLE"
else
  printf '  %-8s %s\n' "app" "not compiled: --no-app was given"
fi
if [ "$IPA" = "1" ]; then
  printf '  %-8s %s %s\n' "ipa" "$(du -h "$IPA_PATH" | cut -f1)" "$IPA_PATH"
fi
