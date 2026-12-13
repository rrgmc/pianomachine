#!/usr/bin/env bash
#
# Cross-compiles the app's native library for Android, `libpm_machine_android.so`, with `libSDL3.so`
# and `libSDL3_ttf.so` built from source beside it. Copied from KaraokeMachine's tools/port/machine/android/build.sh, without
# its ffmpeg.
#
#   tools/port/machine/android/build.sh                 # armeabi-v7a + arm64-v8a, debug
#   tools/port/machine/android/build.sh --release       # the same, release
#   tools/port/machine/android/build.sh --arm64-only    # arm64-v8a alone, for a phone or a tablet
#   tools/port/machine/android/build.sh --armv7-only    # armeabi-v7a alone, for a television
#   tools/port/machine/android/build.sh --emulator      # x86_64 as well, for the emulator
#   tools/port/machine/android/build.sh --no-midi       # without MIDI in and out, which is otherwise on
#
# **Both ARM ABIs are the default, as KaraokeMachine's**, because they are what a release carries:
# `arm64-v8a` is every phone's and tablet's, and `armeabi-v7a` a television's. Every Google TV
# device runs a 32-bit system and loads `armeabi-v7a` alone, so an arm64-only APK installs on a
# phone and fails on a television. `x86_64` is the emulator's, asked for by name. Anything else goes
# to cargo. Then tools/port/machine/android/stage.sh, with the same flags, copies the libraries
# where Gradle looks.
#
# Prerequisites, all checked before anything is built:
#   - an Android NDK (Android Studio's SDK Manager, or `sdkmanager "ndk;<version>"`), found through
#     ANDROID_NDK_HOME, ANDROID_NDK_ROOT, ANDROID_HOME or the SDK's default location
#   - cargo install cargo-ndk
#   - rustup target add aarch64-linux-android armv7-linux-androideabi (and x86_64-linux-android)
#   - ninja and cmake on PATH

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
DIST_SCRIPT=build

ABIS=("armeabi-v7a" "arm64-v8a")
EMULATOR=0
MIDI=1
CARGO_ARGS=()
for arg in "$@"; do
  case "$arg" in
    --arm64-only) ABIS=("arm64-v8a") ;;
    --armv7-only) ABIS=("armeabi-v7a") ;;
    --emulator) EMULATOR=1 ;;
    --no-midi) MIDI=0 ;;
    *) CARGO_ARGS+=("$arg") ;;
  esac
done

[ "$EMULATOR" = "0" ] || ABIS+=("x86_64")

# -- The tools ------------------------------------------------------------------------------------

ndk_require || exit 1

for tool in cargo-ndk ninja cmake; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "$DIST_SCRIPT: $tool is not on PATH." >&2
    case "$tool" in
      cargo-ndk) echo "       Run: cargo install cargo-ndk" >&2 ;;
      *) echo "       Install it, or add the Android SDK's cmake package, which bundles both." >&2 ;;
    esac
    exit 1
  fi
done

for abi in "${ABIS[@]}"; do
  triple="$(ndk_triple "$abi")"
  if ! rustup target list --installed | grep -qx "$triple"; then
    echo "$DIST_SCRIPT: the $triple target is not installed." >&2
    echo "       Run: rustup target add $triple" >&2
    exit 1
  fi
done

# -- KaraokeMachine's four build fixes ------------------------------------------------------------
#
# Each was a failed build there; they are set here rather than rediscovered.
#
# 1. **Ninja as CMake's generator.** On Windows CMake defaults to the Visual Studio generator, and
#    building SDL3 for Android then tries to compile a `.vcxproj` with MSBuild for `Platform=x64` and
#    fails deep inside `Microsoft.Common.CurrentVersion.targets`.
export CMAKE_GENERATOR="${CMAKE_GENERATOR:-Ninja}"
# 2. **The NDK's own toolchain file.** Without it the `cmake` crate guesses `CMAKE_SYSTEM_PROCESSOR`
#    and says `arm64`, which CMake's built-in Android support rejects (it wants `aarch64`). The file
#    skips the guessing, and cargo-ndk already passes the `ANDROID_ABI` it reads. It also keeps the
#    host's compilers (a MinGW or TDM-GCC on PATH) out of SDL's build: CMake uses the NDK's clang.
export CMAKE_TOOLCHAIN_FILE="${CMAKE_TOOLCHAIN_FILE:-$NDK_TOOLCHAIN}"
# 3. **The API level through `-P`, not `-p`** (in the cargo-ndk line below): lowercase `-p` goes to
#    cargo as `--package`, which fails with "unknown package: 29".
# 4. **The `LIBC_N` version node, for armv7.** The 32-bit ARM link of the `cdylib` fails with
#    `symbol __aeabi_memcpy8@@LIBC_N has undefined version LIBC_N` unless the output declares that
#    node; `.cargo/config.toml` hands the linker tools/port/libc_n.map, which declares it empty, for
#    `armv7-linux-androideabi` alone. The diagnosis is in the map. It is in cargo's configuration
#    rather than here so any cargo run for the target has it; a `RUSTFLAGS` in the environment
#    would replace it, which the check below refuses.
#
# **And no `-L` on the NDK sysroot, anywhere.** `<sysroot>/usr/lib/<triple>` holds `libc.a` next to
# `libc++_static.a`, while the shared stubs are in the per-API-level folder below it; on the search
# path it makes `-lc` resolve to *static* bionic. KaraokeMachine's first launch crashed on exactly
# that: a library with no `libc.so` in `DT_NEEDED`, carrying its own copy of bionic's internals,
# whose constructors segfault at `dlopen` before `SDL_main`. SDL is shared here, so its C++ runtime
# is inside `libSDL3.so` and the Rust libraries need none; stage.sh checks `libc.so` is needed.
if [ -n "${RUSTFLAGS:-}" ] && printf '%s' "$RUSTFLAGS" | grep -q -- '-L'; then
  echo "$DIST_SCRIPT: RUSTFLAGS has a -L ($RUSTFLAGS); unset it, see the note above this check." >&2
  exit 1
fi
# A RUSTFLAGS (or its encoded form) replaces `.cargo/config.toml`'s target flags, the `LIBC_N` map.
case " ${ABIS[*]} " in
  *" armeabi-v7a "*)
    if [ -n "${RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:-}" ]; then
      echo "$DIST_SCRIPT: RUSTFLAGS is set, which would drop armv7's LIBC_N map (fix 4); unset it." >&2
      exit 1
    fi
    ;;
esac

# -- Build ----------------------------------------------------------------------------------------

features="pm-machine-android/midi"
[ "$MIDI" = "1" ] || features=""

target_args=()
for abi in "${ABIS[@]}"; do target_args+=(-t "$abi"); done

dist_step "building the app for ${ABIS[*]} (android-$ANDROID_PLATFORM)"
dist_detail "NDK: $ANDROID_NDK_HOME"
dist_detail "generator: $CMAKE_GENERATOR"
dist_detail "features: ${features:-<none>}"

# `--lib`: the APK loads libraries; Android runs no executable. cargo-ndk builds the ABIs in the
# order given, so armv7, where 32-bit surprises live (the `LIBC_N` link was one), fails first.
cargo ndk "${target_args[@]}" -P "$ANDROID_PLATFORM" build --locked \
  -p pm-machine-android --lib \
  ${features:+--features "$features"} ${CARGO_ARGS+"${CARGO_ARGS[@]}"}

# -- Report ---------------------------------------------------------------------------------------

profile="debug"
for arg in ${CARGO_ARGS+"${CARGO_ARGS[@]}"}; do [ "$arg" = "--release" ] && profile="release"; done
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p' | sed 's/\\\\/\//g')"
command -v cygpath >/dev/null 2>&1 && target_dir="$(cygpath -u "$target_dir")"

echo
dist_step "built"
for abi in "${ABIS[@]}"; do
  triple="$(ndk_triple "$abi")"
  for lib in libpm_machine_android.so; do
    path="$target_dir/$triple/$profile/$lib"
    if [ ! -f "$path" ]; then
      echo "$DIST_SCRIPT: $abi produced no $lib at $path" >&2
      exit 1
    fi
    dist_detail "$abi  $path"
  done
done
echo "now:  tools/port/machine/android/stage.sh${CARGO_ARGS+ ${CARGO_ARGS[*]}}"
