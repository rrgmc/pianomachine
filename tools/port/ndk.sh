# shellcheck shell=bash
#
# Finding the Android NDK, and the paths inside it the Android scripts need. Copied from
# KaraokeMachine's tools/port/ndk.sh, without its GNU make (which only its ffmpeg build wanted).
# The ABIs are its two, `arm64-v8a` and `armeabi-v7a` (a television's), and the emulator's `x86_64`.
#
#   . tools/port/ndk.sh          # from the repository root, which every caller cd's to first
#   ndk_require                  # then this, which exports the variables below
#
# Sourced, never executed: no shebang and no `set -euo pipefail`, since a sourced file that sets
# shell options changes the caller's shell. Shared because `build.sh` needs the NDK to compile,
# `stage.sh` needs its `llvm-readelf` to check what it staged, and `apk.sh` and `install.sh` need
# the SDK it is found in (`sdk_require`, `sdk_adb`).
#
# What it sets, on success:
#
#   ANDROID_NDK_HOME   the NDK root (also exported as ANDROID_NDK_ROOT; some tooling reads only one)
#   NDK_HOST           the prebuilt host tag: `windows-x86_64`, `linux-x86_64`, `darwin-x86_64`
#   NDK_BIN            the LLVM toolchain's bin directory: clang, llvm-ar, llvm-readelf
#   NDK_SYSROOT        the sysroot every Android target compiles against
#   NDK_TOOLCHAIN      build/cmake/android.toolchain.cmake, which the SDL `-sys` crates want

# **The API level, 29 (Android 10), and both apps share it.** midir's Android backend uses AMidi,
# which starts at 29; cpal's AAudio needs 26. cargo-ndk's default, 21, fails at the link with
# `unable to find library -laaudio`. The Gradle project's `minSdk` must be the same.
ANDROID_PLATFORM="${ANDROID_PLATFORM:-29}"

# The Gradle file whose `ndkVersion` pins the NDK.
NDK_PIN_FILE="ports/machine/android/app/build.gradle.kts"

# The Android SDK's folder, as a POSIX path: `ANDROID_HOME`, `ANDROID_SDK_ROOT`, or the platform's
# default location (Android Studio's). Printed whether or not it exists; callers check.
android_sdk() {
  local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
  if [ -z "$sdk" ]; then
    case "$(uname -s)" in
      Darwin) sdk="$HOME/Library/Android/sdk" ;;
      Linux) sdk="$HOME/Android/Sdk" ;;
      *) sdk="${LOCALAPPDATA:-$HOME}/Android/Sdk" ;;
    esac
  fi
  command -v cygpath >/dev/null 2>&1 && sdk="$(cygpath -u "$sdk")"
  printf '%s\n' "$sdk"
}

# Finds the SDK for Gradle and adb and exports it as `ANDROID_HOME`, so Gradle needs no
# `local.properties`; or explains what to install and returns 1.
sdk_require() {
  ANDROID_HOME="$(android_sdk)"
  if [ ! -d "$ANDROID_HOME/platforms" ]; then
    echo "error: no Android SDK at $ANDROID_HOME. Install one with Android Studio's SDK Manager," >&2
    echo "       or set ANDROID_HOME to it." >&2
    return 1
  fi
  # Gradle is a Windows program on Windows, and reads `/c/...` as no path at all.
  command -v cygpath >/dev/null 2>&1 && ANDROID_HOME="$(cygpath -m "$ANDROID_HOME")"
  export ANDROID_HOME
}

# Returns 1, saying why, unless `JAVA_HOME` names a JDK 17 or 21, the ones AGP 9 and its Gradle run
# on. Checked before anything is built, as KaraokeMachine's Taskfile does: the JDK Android Studio
# bundles is newer, and Gradle's error for it is about class file versions, which names neither the
# JDK nor the fix. A JDK on PATH is not looked for: which of several is meant is the person's choice.
java_require() {
  if [ -z "${JAVA_HOME:-}" ]; then
    echo "error: JAVA_HOME is unset, and Gradle needs a JDK 17 or 21 there." >&2
    echo "       'task build:android:native' builds the native half without one." >&2
    return 1
  fi
  local java major
  java="$JAVA_HOME/bin/java"
  command -v cygpath >/dev/null 2>&1 && java="$(cygpath -u "$java")"
  major="$("$java" -version 2>&1 | sed -n 's/.*version "\([0-9]*\).*/\1/p' | head -1)"
  case "$major" in
    17 | 21) ;;
    "")
      echo "error: JAVA_HOME ($JAVA_HOME) holds no java that runs; Gradle needs a JDK 17 or 21." >&2
      return 1
      ;;
    *)
      echo "error: JAVA_HOME ($JAVA_HOME) is a JDK $major, and Gradle here needs a 17 or 21." >&2
      return 1
      ;;
  esac
}

# The SDK's adb, or else the one on PATH; empty when there is none.
sdk_adb() {
  local adb
  adb="$(android_sdk)/platform-tools/adb"
  [ -x "$adb" ] || [ -x "$adb.exe" ] || adb="$(command -v adb || true)"
  printf '%s\n' "$adb"
}

# Locates the NDK and everything inside it, or explains what to install and returns 1.
#
# **The version Gradle pins comes first**, from the SDK at `ANDROID_HOME`, `ANDROID_SDK_ROOT` or the
# platform's default location (Android Studio's): Gradle strips and packages with that NDK, so the
# Rust half and SDL are compiled with the same one. It wins over an `ANDROID_NDK_HOME` or
# `ANDROID_NDK_ROOT` that names another version, because GitHub's runners export their own default
# there. NDK 27 linked the released SDL libraries through that, and only NDK 28 and later align a
# 64-bit library to 16 KB without being asked. The two variables are used when the SDK does not hold
# the pinned version, with a warning when they name another. Never a path in the repository.
ndk_require() {
  local sdk pin found
  if [ -z "${ANDROID_NDK_HOME:-}" ] && [ -n "${ANDROID_NDK_ROOT:-}" ]; then
    ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
  fi
  sdk="$(android_sdk)"
  pin="$(sed -n 's/.*ndkVersion *= *"\([^"]*\)".*/\1/p' "$NDK_PIN_FILE" 2>/dev/null | head -1)"
  if [ -n "$pin" ] && [ -d "$sdk/ndk/$pin" ]; then
    ANDROID_NDK_HOME="$sdk/ndk/$pin"
  elif [ -z "${ANDROID_NDK_HOME:-}" ] && [ -d "$sdk/ndk" ] && [ -n "$(ls -1 "$sdk/ndk")" ]; then
    # The newest installed version stands in, and the warning below names what Gradle will ask for.
    ANDROID_NDK_HOME="$sdk/ndk/$(ls -1 "$sdk/ndk" | sort -V | tail -1)"
  fi
  if [ -n "$pin" ] && [ -n "${ANDROID_NDK_HOME:-}" ] && [ -d "$ANDROID_NDK_HOME" ]; then
    found="$(sed -n 's/^Pkg.Revision *= *\([^ ]*\).*/\1/p' "$ANDROID_NDK_HOME/source.properties" 2>/dev/null)"
    if [ "$found" != "$pin" ]; then
      echo "warning: NDK $pin is not installed, so this build uses ${found:-an unknown version}," >&2
      echo "         $ANDROID_NDK_HOME. Gradle uses the pinned one. Install it:" >&2
      echo "         sdkmanager \"ndk;$pin\"" >&2
    fi
  fi
  if [ -z "${ANDROID_NDK_HOME:-}" ] || [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "error: no Android NDK found. Install one with sdkmanager \"ndk;${pin:-<version>}\" or" >&2
    echo "       Android Studio's SDK Manager, or set ANDROID_NDK_HOME (or ANDROID_HOME)." >&2
    return 1
  fi

  # **A POSIX path before anything is built from it**: on Windows the fallback comes from
  # $LOCALAPPDATA, which is `C:\Users\...`, and a backslash path concatenated into another breaks
  # in ways that name neither the NDK nor the backslash.
  if command -v cygpath >/dev/null 2>&1; then
    ANDROID_NDK_HOME="$(cygpath -u "$ANDROID_NDK_HOME")"
  fi

  export ANDROID_NDK_HOME
  # The CMake toolchain file reads this one; some tooling only sets the other.
  export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"

  NDK_TOOLCHAIN="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake"
  if [ ! -f "$NDK_TOOLCHAIN" ]; then
    echo "error: $NDK_TOOLCHAIN is missing; is ANDROID_NDK_HOME really an NDK?" >&2
    return 1
  fi

  # Listed rather than derived from `uname`: the NDK's spelling (`windows-x86_64`) is not what
  # `uname -s` says anywhere, and the directory is the authority on which prebuilt is installed.
  NDK_HOST="$(ls -1 "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt" 2>/dev/null | head -1)"
  if [ -z "$NDK_HOST" ]; then
    echo "error: no LLVM prebuilt under $ANDROID_NDK_HOME/toolchains/llvm/prebuilt" >&2
    return 1
  fi

  NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$NDK_HOST/bin"
  NDK_SYSROOT="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$NDK_HOST/sysroot"

  export NDK_HOST NDK_BIN NDK_SYSROOT NDK_TOOLCHAIN
}

# The Rust target triple for an ABI, the folder cargo builds it in.
ndk_triple() {
  case "$1" in
    arm64-v8a) echo "aarch64-linux-android" ;;
    armeabi-v7a) echo "armv7-linux-androideabi" ;;
    x86_64) echo "x86_64-linux-android" ;;
    *) return 1 ;;
  esac
}

# The sysroot's library folder for an ABI, which holds the system's stubs and `libc++_shared.so`:
# the Rust triple, except for 32-bit ARM, whose folder the NDK names `arm-linux-androideabi`.
ndk_sysroot_triple() {
  case "$1" in
    armeabi-v7a) echo "arm-linux-androideabi" ;;
    *) ndk_triple "$1" ;;
  esac
}
