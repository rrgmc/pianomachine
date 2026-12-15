#!/usr/bin/env bash
#
# Clippy over the app's static library for iOS, warnings as errors: what `build.sh` compiles for
# the device, checked without the xcframework, the Xcode project or the app, so CI can catch code
# only iOS compiles (the `ios.rs` files, `ffi.rs`, `phone.rs`) before a release does. The device's
# target alone: the simulator's compiles the same Rust for the same OS.
#
#   tools/port/machine/ios/lint.sh
#
# Needs a Mac with Xcode and its iOS platform, and `rustup target add aarch64-apple-ios`: SDL's
# `-sys` crates still build SDL from source in their build scripts, against the iOS SDK.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

TRIPLE=aarch64-apple-ios

# build.sh's settings for the C code cargo compiles: project.yml's deployment target, and the
# CMake policy floor SDL3's CMake build needs under CMake 4.
min_ios="$(sed -n 's/^ *iOS: *"\([^"]*\)".*/\1/p' ports/machine/ios/project.yml | head -1)"
[ -n "$min_ios" ] || { echo "lint.sh: no deploymentTarget iOS in ports/machine/ios/project.yml" >&2; exit 1; }
export IPHONEOS_DEPLOYMENT_TARGET="$min_ios"
export CMAKE_POLICY_VERSION_MINIMUM="${CMAKE_POLICY_VERSION_MINIMUM:-3.5}"

XCODE="${XCODE:-/Applications/Xcode.app}"
[ -d "$XCODE" ] || { echo "lint.sh: no Xcode at $XCODE; install it, or set XCODE to its path." >&2; exit 1; }
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"
if ! xcodebuild -showsdks 2>/dev/null | grep -q -- '-sdk iphoneos'; then
  echo "lint.sh: no iOS platform in $XCODE. Run: xcodebuild -downloadPlatform iOS" >&2
  exit 1
fi
if ! rustup target list --installed | grep -qx "$TRIPLE"; then
  echo "lint.sh: the $TRIPLE target is not installed. Run: rustup target add $TRIPLE" >&2
  exit 1
fi

cargo clippy --locked -p pm-machine-ios --lib --target "$TRIPLE" --features midi -- -D warnings
