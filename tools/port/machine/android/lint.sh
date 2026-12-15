#!/usr/bin/env bash
#
# Clippy over the app's native library for Android, warnings as errors: what `build.sh` compiles,
# checked without linking or staging, so CI can catch code only Android compiles (the `android.rs`
# files, `ffi.rs`) before a release does. Both ARM ABIs, as a release builds them: armv7 is where
# 32-bit surprises live.
#
#   tools/port/machine/android/lint.sh                 # armeabi-v7a + arm64-v8a, with MIDI
#   tools/port/machine/android/lint.sh --arm64-only    # arm64-v8a alone
#   tools/port/machine/android/lint.sh --armv7-only    # armeabi-v7a alone
#
# Needs what build.sh needs (an NDK, cargo-ndk, Ninja, CMake, the Android Rust targets): SDL's
# `-sys` crates still build SDL from source in their build scripts, so this costs about what a
# build does, less the link.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/port/ndk.sh

ABIS=("armeabi-v7a" "arm64-v8a")
for arg in "$@"; do
  case "$arg" in
    --arm64-only) ABIS=("arm64-v8a") ;;
    --armv7-only) ABIS=("armeabi-v7a") ;;
    *) echo "lint.sh: unknown argument $arg" >&2; exit 2 ;;
  esac
done

ndk_require || exit 1
for tool in cargo-ndk ninja cmake; do
  command -v "$tool" >/dev/null 2>&1 || { echo "lint.sh: $tool is not on PATH; see build.sh." >&2; exit 1; }
done

# build.sh's fixes 1 and 2: Ninja, and the NDK's own toolchain file, for SDL's CMake build.
export CMAKE_GENERATOR="${CMAKE_GENERATOR:-Ninja}"
export CMAKE_TOOLCHAIN_FILE="${CMAKE_TOOLCHAIN_FILE:-$NDK_TOOLCHAIN}"

target_args=()
for abi in "${ABIS[@]}"; do target_args+=(-t "$abi"); done

cargo ndk "${target_args[@]}" -P "$ANDROID_PLATFORM" clippy --locked \
  -p pm-machine-android --lib --features pm-machine-android/midi -- -D warnings
