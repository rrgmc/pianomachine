#!/usr/bin/env bash
#
# Copies the built native libraries where Gradle looks, and checks they will load. Copied from
# KaraokeMachine's tools/port/machine/android/stage.sh, without its ffmpeg and television warning,
# and with its symbol checks made into failures.
#
#   tools/port/machine/android/stage.sh               # debug, armeabi-v7a and arm64-v8a
#   tools/port/machine/android/stage.sh --release
#   tools/port/machine/android/stage.sh --arm64-only  # arm64-v8a alone, and the others removed
#   tools/port/machine/android/stage.sh --armv7-only  # armeabi-v7a alone, and the others removed
#   tools/port/machine/android/stage.sh --emulator    # x86_64 as well
#
# Run after tools/port/machine/android/build.sh, with the same flags. Per ABI, into
# ports/machine/android/app/src/main/jniLibs/<abi>/ (generated, gitignored):
#
#   libpm_machine_android.so  libSDL3.so  libSDL3_ttf.so  [libc++_shared.so]
#
# **The checks, with the NDK's `llvm-readelf`** (not a readelf on PATH, which on Windows is often a
# MinGW one that does not read an ARM object), fail the staging:
#
#   - `JNI_OnLoad`, `SDL_main` and the shell's two natives (`AudioFocus.onAudioFocusChange`,
#     `MainActivity.nativeOpen`) defined in the app library's `.dynsym`: Android's loader, SDL and
#     the JVM look them up by name, and a missing one is an `UnsatisfiedLinkError` or a black screen;
#   - `libc.so` in its `DT_NEEDED`: without it the library linked a static bionic, which crashes at
#     `dlopen` (see the `-L` note in build.sh);
#   - `libSDL3.so` in its `DT_NEEDED`: without it SDL was linked statically after all (see the split
#     in `pm-ui`'s Cargo.toml), and SDL's Java finds no natives;
#   - every library any staged one needs is either the system's (a stub in the NDK's sysroot for
#     this API level) or staged beside it, so nothing is missing at `dlopen`;
#   - every `LOAD` segment of a 64-bit library is aligned to 16 KB or more: a device with 16 KB
#     memory pages refuses the library otherwise, and Google Play refuses the app. 32-bit systems
#     have 4 KB pages only, so `armeabi-v7a` is not checked.
#
# `Java_org_libsdl_app_*` not exported from the app's library is correct: `libSDL3.so` holds them
# and registers them from its own `JNI_OnLoad`.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
DIST_SCRIPT=stage

PROFILE="debug"
hint=""
ABIS=("armeabi-v7a" "arm64-v8a")
EMULATOR=0
for arg in "$@"; do
  case "$arg" in
    --release) PROFILE="release"; hint=" --release" ;;
    --arm64-only) ABIS=("arm64-v8a") ;;
    --armv7-only) ABIS=("armeabi-v7a") ;;
    --emulator) EMULATOR=1 ;;
    # build.sh's, which changes nothing staged.
    --no-midi) ;;
    *) echo "$DIST_SCRIPT: unknown argument $arg" >&2; exit 2 ;;
  esac
done
[ "$EMULATOR" = "0" ] || ABIS+=("x86_64")

ndk_require || exit 1
READELF="$NDK_BIN/llvm-readelf"
[ -x "$READELF" ] || READELF="$READELF.exe"
if [ ! -x "$READELF" ]; then
  echo "$DIST_SCRIPT: no llvm-readelf in $NDK_BIN" >&2
  exit 1
fi

# Every ABI this script stages, which is all the pruning below may touch: a folder put there by
# hand is left alone.
KNOWN_ABIS=("arm64-v8a" "armeabi-v7a" "x86_64")
# The app's library.
APP_LIB=libpm_machine_android.so

SRC="ports/machine/android/app/src"
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p' | sed 's/\\\\/\//g')"
command -v cygpath >/dev/null 2>&1 && target_dir="$(cygpath -u "$target_dir")"

fail() {
  echo "$DIST_SCRIPT: $*" >&2
  exit 1
}

# The `DT_NEEDED` names of a library, one a line.
needed() {
  "$READELF" -d "$1" | sed -n 's/.*(NEEDED).*\[\(.*\)\].*/\1/p'
}

# Fails unless the library defines `symbol` in its dynamic symbol table.
check_exported() { # <library> <symbol>
  "$READELF" --dyn-syms -W "$1" | awk -v s="$2" '$8 == s && $7 != "UND" { found = 1 } END { exit !found }' ||
    fail "$(basename "$1") does not export $2"
}

# Fails unless every `LOAD` segment is aligned to 16 KB or more. The alignment is the last column of
# `readelf -lW`, in hexadecimal.
check_page_aligned() { # <library>
  local aligns align
  aligns="$("$READELF" -lW "$1" | awk '$1 == "LOAD" { print $NF }')"
  [ -n "$aligns" ] || fail "$(basename "$1") has no LOAD segments to check"
  for align in $aligns; do
    [ $((align)) -ge 16384 ] ||
      fail "$1 has a LOAD segment aligned to $((align)) bytes, not 16384: build with the NDK that app/build.gradle.kts pins (this run found $ANDROID_NDK_HOME), then stage again"
  done
}

size() { du -h "$1" | cut -f1; }

for abi in "${ABIS[@]}"; do
  triple="$(ndk_triple "$abi")"
  out="$target_dir/$triple/$PROFILE"
  # The system's libraries for this API level: what a staged library may need without staging it.
  # The sysroot names 32-bit ARM's folder apart from its Rust triple (ndk.sh).
  sysroot_lib="$NDK_SYSROOT/usr/lib/$(ndk_sysroot_triple "$abi")"
  stubs="$sysroot_lib/$ANDROID_PLATFORM"
  [ -d "$stubs" ] || fail "no API $ANDROID_PLATFORM stubs at $stubs"

  # SDL3 and SDL3_ttf are built by their -sys crates into a build-script folder whose name holds a
  # hash, so they are found rather than named. The newest, in case an old build left another.
  sdl_libs=()
  for lib in libSDL3.so libSDL3_ttf.so; do
    found=""
    while IFS= read -r candidate; do
      [ -z "$found" ] || [ "$candidate" -nt "$found" ] && found="$candidate"
    done < <(find "$out/build" -path "*/out/*/$lib" 2>/dev/null)
    [ -n "$found" ] || fail "$lib not found under $out/build; was SDL built shared for Android? Run build.sh first."
    sdl_libs+=("$found")
  done

  {
    [ -f "$out/$APP_LIB" ] || fail "no $APP_LIB under $out; run tools/port/machine/android/build.sh$hint first."
    dest="$SRC/main/jniLibs/$abi"
    rm -rf "$dest"
    mkdir -p "$dest"
    cp "$out/$APP_LIB" "${sdl_libs[@]}" "$dest/"

    # -- the checks --
    check_exported "$dest/$APP_LIB" JNI_OnLoad
    check_exported "$dest/$APP_LIB" SDL_main
    check_exported "$dest/$APP_LIB" Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange
    check_exported "$dest/$APP_LIB" Java_com_rrgmc_pianomachine_MainActivity_nativeOpen
    app_needed="$(needed "$dest/$APP_LIB")"
    for want in libc.so libSDL3.so; do
      grep -qx "$want" <<<"$app_needed" || fail "$APP_LIB does not need $want (DT_NEEDED: $(echo $app_needed))"
    done

    # The C++ runtime, only if something staged needs it shared; SDL's default is static, inside
    # libSDL3.so.
    if cat <(needed "$dest/$APP_LIB") <(needed "$dest/libSDL3.so") <(needed "$dest/libSDL3_ttf.so") |
      grep -qx 'libc++_shared.so'; then
      cp "$sysroot_lib/libc++_shared.so" "$dest/"
    fi

    # Nothing may be missing at `dlopen`.
    for staged in "$dest"/*.so; do
      while IFS= read -r dep; do
        [ -n "$dep" ] || continue
        [ -f "$dest/$dep" ] || [ -f "$stubs/$dep" ] ||
          fail "$(basename "$staged") needs $dep, which is neither staged nor the system's"
      done < <(needed "$staged")
    done

    case "$abi" in
      arm64-v8a | x86_64)
        for staged in "$dest"/*.so; do check_page_aligned "$staged"; done
        ;;
    esac

    dist_step "$abi"
    for staged in "$dest"/*.so; do
      dist_detail "$(printf '%-26s %s' "$(basename "$staged")" "$(size "$staged")")"
    done
    dist_detail "needs: $(echo $app_needed)"
    dist_detail "exports JNI_OnLoad, SDL_main and the shell's natives"
    case "$abi" in arm64-v8a | x86_64) dist_detail "every LOAD segment aligned to 16 KB or more" ;; esac
  }
done

# **An ABI folder survives only if this run staged it**: an `--arm64-only` run would otherwise leave
# an older armv7 or x86_64 build to be packaged beside the new arm64 one.
for abi in "${KNOWN_ABIS[@]}"; do
  case " ${ABIS[*]} " in *" $abi "*) continue ;; esac
  [ -d "$SRC/main/jniLibs/$abi" ] || continue
  rm -rf "${SRC:?}/main/jniLibs/$abi"
  dist_detail "$abi removed: not part of this build"
done

echo
echo "staged ${ABIS[*]} ($PROFILE) into $SRC/main/jniLibs"
