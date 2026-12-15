#!/usr/bin/env bash
#
# Builds an `.app` bundle for each windowed PianoMachine program, as KaraokeMachine's
# tools/platform/macos/app-bundle.sh does for its own.
#
#   tools/platform/macos/app-bundle.sh              # stage with tools/dist/bin.sh, which bundles
#   tools/platform/macos/app-bundle.sh --no-build   # bundle what dist/bin-console/macos holds
#   tools/platform/macos/app-bundle.sh -v
#
#   -> dist/macos/Piano Machine.app, PM Package Builder.app, PM Library.app, pm-pack
#
# **tools/dist/bin.sh runs this with --no-build** and copies the bundles into dist/bin/macos, so
# staging without --no-build only runs bin.sh. The bundles wrap the bare executables in
# dist/bin-console/macos, since dist/bin/macos holds the bundles instead of them.
#
# Each bundle is the executable bin.sh staged, its Info.plist (with the document type it opens, if any) and
# its icon as an `.icns`, drawn from the program's 256-pixel PNG with sips and iconutil, so no
# `.icns` is kept in the repository. The instrument bank and the pages are inside the executables,
# so a bundle holds nothing else.
#
# **Signing.** With PM_SIGN_IDENTITY set (a "Developer ID Application: ..." identity in a keychain),
# every bundle is signed with it, with the hardened runtime and a timestamp, which notarization
# requires; installer.sh --notarize sets it. Without it they are signed ad hoc, which runs on this
# Mac and is refused by Gatekeeper on another.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT="app-bundle"

BUILD=1
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    *)
      echo "app-bundle: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

if [ "$(dist_platform)" != macos ]; then
  echo "app-bundle: this builds macOS bundles and has to run on macOS." >&2
  exit 1
fi

PM_SIGN_IDENTITY="${PM_SIGN_IDENTITY:-}"

if [ "$BUILD" -eq 1 ]; then
  dist_step "staging every program"
  args=()
  if dist_verbose; then args=(-v); fi
  dist_run "bin.sh" bash tools/dist/bin.sh "${args[@]+"${args[@]}"}"
  exit 0
fi

BIN="dist/bin-console/macos"
VERSION="$(dist_version)"
OUT="dist/macos"
mkdir -p "$OUT"

plist_of() { # <program>
  case "$1" in
    pianomachine) printf 'tools/platform/macos/Info.plist' ;;
    pm-package-builder) printf 'tools/platform/macos/Info.package-builder.plist' ;;
    pm-library) printf 'tools/platform/macos/Info.library.plist' ;;
  esac
}

# Signs <path> with the identity, or ad hoc.
sign() { # <path>
  if [ -n "$PM_SIGN_IDENTITY" ]; then
    codesign --force --sign "$PM_SIGN_IDENTITY" --options runtime --timestamp "$1"
  else
    codesign --force --sign - "$1"
  fi
}

# Draws <png> into <out>.icns at every size macOS asks for.
icns_from() { # <png> <out.icns>
  local set
  set="$(mktemp -d)/icon.iconset"
  mkdir -p "$set"
  for size in 16 32 128 256; do
    sips -z "$size" "$size" "$1" --out "$set/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) "$1" --out "$set/icon_${size}x${size}@2x.png" >/dev/null
  done
  iconutil -c icns "$set" -o "$2"
  rm -rf "$(dirname "$set")"
}

dist_step "bundles ($([ -n "$PM_SIGN_IDENTITY" ] && printf 'Developer ID' || printf 'ad hoc'))"
for program in "${DIST_GUI_PROGRAMS[@]}" "${DIST_LIBRARY_PROGRAMS[@]}"; do
  [ -x "$BIN/$program" ] || {
    echo "app-bundle: $BIN/$program is not staged; run tools/dist/bin.sh." >&2
    exit 1
  }
  app="$OUT/$(dist_program_title "$program").app"
  rm -rf "$app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  cp "$BIN/$program" "$app/Contents/MacOS/$program"
  chmod 755 "$app/Contents/MacOS/$program"
  sed "s/@VERSION@/$VERSION/g" "$(plist_of "$program")" >"$app/Contents/Info.plist"
  plutil -lint "$app/Contents/Info.plist" >/dev/null
  printf 'APPL????' >"$app/Contents/PkgInfo"
  icns_from "$(dist_program_icon "$program")" "$app/Contents/Resources/$program.icns"
  cp LICENSE "$app/Contents/Resources/LICENSE.txt"
  cp crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt "$app/Contents/Resources/"
  sign "$app"
  codesign --verify --deep --strict "$app"
  dist_detail "$app"
done

# pm-pack has no window, so no bundle: installer.sh puts it in /usr/local/bin. Signed here with the
# same identity, since notarization looks at every Mach-O in the package.
cp "$BIN/pm-pack" "$OUT/pm-pack"
sign "$OUT/pm-pack"
dist_detail "$OUT/pm-pack"
