#!/usr/bin/env bash
#
# Builds the macOS setup package: every PianoMachine program, an `.app` per windowed one, as
# KaraokeMachine's tools/platform/macos/installer.sh does.
#
#   tools/platform/macos/installer.sh              # bundle (staging first), then the .pkg
#   tools/platform/macos/installer.sh --no-build   # from what dist/bin-console/macos already holds
#   tools/platform/macos/installer.sh --notarize   # signed with Developer ID, notarized, stapled
#   tools/platform/macos/installer.sh -v
#
#   -> dist/setup/macos/pianomachine-setup-<version>-macos-<arch>.pkg            (--notarize)
#   -> dist/setup/macos/pianomachine-setup-<version>-macos-<arch>-unsigned.pkg   (otherwise)
#
# **A release takes only the notarized package**: Gatekeeper refuses anything else on a Mac it was
# downloaded to. See `macOS packages are notarized or not published` in
# docs/decisions/distribution.md. The unsigned one is for trying the installer on this Mac.
#
# --notarize needs, in a keychain:
#   - a "Developer ID Application" identity (PM_SIGN_IDENTITY, else the first one found), which signs
#     the bundles and pm-pack with the hardened runtime;
#   - a "Developer ID Installer" identity (PM_SIGN_INSTALLER_IDENTITY, else the first found), which
#     signs the package;
#   - a notarytool profile, PM_NOTARY_PROFILE (default `pianomachine`), made once with
#       xcrun notarytool store-credentials pianomachine --key KEY.p8 --key-id ... --issuer ...
#     (an App Store Connect API key, as the release workflow uses; --apple-id ... works too)
#     and looked up in PM_NOTARY_KEYCHAIN when that is set (the release workflow's own keychain).
#
# Components: the three bundles (the app, the Package Builder and the song library) in
# /Applications, pm-pack in /usr/local/pianomachine with a link in /usr/local/bin, and (always) the
# README and the uninstaller in /usr/local/pianomachine. The bundles' commands are shims in
# /usr/local/bin that run the executable in the bundle. **The library's start at sign-in is not the
# package's to make**: it installs as root, and a login item belongs to one user, so the library's
# first start asks (`On a desktop the library lives in the icon bar` in docs/decisions/library.md).

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=installer

BUILD=1
NOTARIZE=0
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    --notarize) NOTARIZE=1 ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    -h | --help)
      echo "usage: tools/platform/macos/installer.sh [--no-build] [--notarize] [-v]"
      exit 0
      ;;
    *)
      echo "installer: unknown option $arg" >&2
      exit 2
      ;;
  esac
done

if [ "$(dist_platform)" != macos ]; then
  echo "installer: this builds a macOS package and has to run on macOS." >&2
  exit 1
fi
for tool in pkgbuild productbuild pkgutil lipo xmllint codesign sips iconutil; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "installer: $tool is not on PATH; xcode-select --install" >&2
    exit 1
  }
done

# -- signing ------------------------------------------------------------------------------------------

first_identity() { # <kind, e.g. "Developer ID Application">
  security find-identity -v 2>/dev/null | sed -n "s/.*\"\\($1: [^\"]*\\)\".*/\\1/p" | head -1
}
SIGN_INSTALLER=""
SUFFIX="-unsigned"
if [ "$NOTARIZE" -eq 1 ]; then
  PM_SIGN_IDENTITY="${PM_SIGN_IDENTITY:-$(first_identity "Developer ID Application")}"
  SIGN_INSTALLER="${PM_SIGN_INSTALLER_IDENTITY:-$(first_identity "Developer ID Installer")}"
  PM_NOTARY_PROFILE="${PM_NOTARY_PROFILE:-pianomachine}"
  if [ -z "$PM_SIGN_IDENTITY" ] || [ -z "$SIGN_INSTALLER" ]; then
    echo "installer: --notarize needs a Developer ID Application and a Developer ID Installer" >&2
    echo "           identity in a keychain; security find-identity -v lists what is there." >&2
    exit 1
  fi
  export PM_SIGN_IDENTITY
  SUFFIX=""
  dist_detail "application  $PM_SIGN_IDENTITY"
  dist_detail "installer    $SIGN_INSTALLER"
else
  # An unsigned package over ad-hoc bundles, for this Mac only.
  unset PM_SIGN_IDENTITY
fi

# -- the bundles ---------------------------------------------------------------------------------------

args=()
[ "$BUILD" -eq 0 ] && args+=(--no-build)
dist_verbose && args+=(-v)
bash tools/platform/macos/app-bundle.sh "${args[@]+"${args[@]}"}"

APPS="dist/macos"
VERSION="$(dist_version)"
ARCH="$(dist_arch)"
case "$(lipo -archs "$APPS/Piano Machine.app/Contents/MacOS/pianomachine")" in
  *x86_64*arm64* | *arm64*x86_64*) ARCHS="x86_64,arm64" ;;
  *arm64*) ARCHS="arm64" ;;
  *) ARCHS="x86_64" ;;
esac

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$STAGE/pkgs" "$STAGE/resources"
for comp in app builder library tools docs; do mkdir -p "$STAGE/root/$comp" "$STAGE/scripts/$comp"; done

ditto "$APPS/Piano Machine.app" "$STAGE/root/app/Piano Machine.app"
ditto "$APPS/PM Package Builder.app" "$STAGE/root/builder/PM Package Builder.app"
ditto "$APPS/PM Library.app" "$STAGE/root/library/PM Library.app"
ditto "$APPS/pm-pack" "$STAGE/root/tools/pm-pack"
cp tools/platform/macos/uninstall.sh "$STAGE/root/docs/uninstall.sh"
cp tools/platform/macos/uninstall.command "$STAGE/root/docs/Uninstall PianoMachine.command"
chmod 755 "$STAGE/root/docs/uninstall.sh" "$STAGE/root/docs/Uninstall PianoMachine.command"
cp LICENSE "$STAGE/root/docs/LICENSE.txt"
cp crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt "$STAGE/root/docs/"
cat >"$STAGE/root/docs/README.txt" <<README
PianoMachine $VERSION

The programs are in /Applications: Piano Machine, PM Package Builder and PM Library, the song
library. pm-pack, and the commands pianomachine, pm-package-builder and pm-library, are in
/usr/local/bin.

Song packages go in ~/Library/Application Support/PianoMachine/packages; double-clicking a .pmpkg
puts it there. To remove everything this installed, open "Uninstall PianoMachine.command" in this
folder. Your packages and settings are left alone.
README

# A command in /usr/local/bin that runs <program> inside <bundle>. <component> <program> <bundle>
shim() {
  cat >"$STAGE/scripts/$1/postinstall" <<POST
#!/bin/sh
set -eu
mkdir -p /usr/local/bin
printf '#!/bin/sh\nexec "/Applications/$3.app/Contents/MacOS/$2" "\$@"\n' >/usr/local/bin/$2
chmod 755 /usr/local/bin/$2
POST
}
shim app pianomachine "Piano Machine"
# **The bundle under its one-word name is this component's, and an upgrade takes it.** Installer
# places the new name and leaves the old one standing, so /Applications would hold two apps sharing
# one identifier. Taken only when the identifier inside is the app's, as uninstall.sh tests.
cat >>"$STAGE/scripts/app/postinstall" <<'POST'
old=/Applications/PianoMachine.app
if [ -d "$old" ]; then
  case "$(plutil -extract CFBundleIdentifier raw -o - "$old/Contents/Info.plist" 2>/dev/null || true)" in
    com.rrgmc.pianomachine) rm -rf "$old" ;;
  esac
fi
exit 0
POST
shim builder pm-package-builder "PM Package Builder"
echo 'exit 0' >>"$STAGE/scripts/builder/postinstall"
shim library pm-library "PM Library"
echo 'exit 0' >>"$STAGE/scripts/library/postinstall"
# The PM Spec Editor, which earlier versions installed, is retired: an upgrade takes away its
# bundle and its command, and only those this package put there.
cat >"$STAGE/scripts/docs/postinstall" <<'POST'
#!/bin/sh
retire() { # <bundle name> <command> <component>
  bundle="/Applications/$1.app"
  if [ -d "$bundle" ]; then
    case "$(plutil -extract CFBundleIdentifier raw -o - "$bundle/Contents/Info.plist" 2>/dev/null)" in
      com.rrgmc.pianomachine*) rm -rf "$bundle" ;;
    esac
  fi
  if grep -q "$1" "/usr/local/bin/$2" 2>/dev/null; then
    rm -f "/usr/local/bin/$2"
  fi
  pkgutil --forget "com.rrgmc.pianomachine.$3" >/dev/null 2>&1 || true
}
retire "PM Spec Editor" pm-spec-editor speceditor
exit 0
POST
cat >"$STAGE/scripts/tools/postinstall" <<'POST'
#!/bin/sh
set -eu
mkdir -p /usr/local/bin
ln -sfn /usr/local/pianomachine/pm-pack /usr/local/bin/pm-pack
exit 0
POST
chmod 755 "$STAGE"/scripts/*/postinstall
for script in "$STAGE"/scripts/*/postinstall; do sh -n "$script"; done

location() { # <component>
  case "$1" in
    app | builder | library) printf '/Applications' ;;
    tools | docs) printf '/usr/local/pianomachine' ;;
  esac
}

dist_step "pkgbuild"
for comp in app builder library tools docs; do
  args=(--root "$STAGE/root/$comp" --identifier "com.rrgmc.pianomachine.$comp" --version "$VERSION"
    --install-location "$(location "$comp")" --ownership recommended)
  case "$comp" in
    app | builder | library)
      # Installed where it is put, never moved after a copy found elsewhere: an upgrade lands in
      # /Applications even when a person once dragged the bundle somewhere else.
      plist="$STAGE/$comp.plist"
      pkgbuild --analyze --root "$STAGE/root/$comp" "$plist" >/dev/null
      plutil -replace 0.BundleIsRelocatable -bool false "$plist"
      args+=(--component-plist "$plist")
      ;;
  esac
  [ -f "$STAGE/scripts/$comp/postinstall" ] && args+=(--scripts "$STAGE/scripts/$comp")
  dist_run "pkgbuild $comp" pkgbuild "${args[@]}" "$STAGE/pkgs/pianomachine-$comp.pkg"
done

sed -e "s/@VERSION@/$VERSION/g" -e "s/@ARCHS@/$ARCHS/g" \
  tools/platform/macos/pkg/distribution.xml >"$STAGE/distribution.xml"
xmllint --noout "$STAGE/distribution.xml"
cp tools/platform/macos/pkg/readme.html tools/platform/macos/pkg/conclusion.html "$STAGE/resources/"

OUTDIR="dist/setup/macos"
PKG="$OUTDIR/pianomachine-setup-$VERSION-macos-$ARCH$SUFFIX.pkg"
mkdir -p "$OUTDIR"
rm -f "$PKG"
dist_step "productbuild"
productbuild_args=(--distribution "$STAGE/distribution.xml" --package-path "$STAGE/pkgs"
  --resources "$STAGE/resources")
[ -n "$SIGN_INSTALLER" ] && productbuild_args+=(--sign "$SIGN_INSTALLER" --timestamp)
dist_run "productbuild" productbuild "${productbuild_args[@]}" "$PKG"

# -- a look inside ----------------------------------------------------------------------------------
#
# Expanded and read back: every component holds what it should, every bundle's signature holds, and
# its Info.plist declares the document type it is meant to open.
dist_step "check"
EXPANDED="$STAGE/expanded"
pkgutil --expand-full "$PKG" "$EXPANDED"
fail() {
  echo "installer: $*" >&2
  exit 1
}
for pair in "app:Piano Machine" "builder:PM Package Builder" "library:PM Library"; do
  comp="${pair%%:*}" app="${pair#*:}.app"
  bundle="$EXPANDED/pianomachine-$comp.pkg/Payload/$app"
  [ -d "$bundle" ] || fail "$app is not in the $comp component"
  codesign --verify --deep --strict "$bundle" || fail "$app's signature does not hold"
done
grep -q "com.rrgmc.pianomachine.pmpkg" "$EXPANDED/pianomachine-app.pkg/Payload/Piano Machine.app/Contents/Info.plist" \
  || fail "Piano Machine.app declares no .pmpkg type"
grep -q "com.rrgmc.pianomachine.pmbuild" \
  "$EXPANDED/pianomachine-builder.pkg/Payload/PM Package Builder.app/Contents/Info.plist" \
  || fail "PM Package Builder.app declares no .pmbuild type"
[ -x "$EXPANDED/pianomachine-tools.pkg/Payload/pm-pack" ] || fail "pm-pack is not in the tools component"
[ -x "$EXPANDED/pianomachine-docs.pkg/Payload/uninstall.sh" ] || fail "the uninstaller is not in the package"
dist_detail "every component holds what it should, and every bundle's signature holds"

if [ "$NOTARIZE" -eq 1 ]; then
  dist_step "notarizing (this goes to Apple and takes minutes)"
  keychain=()
  [ -n "${PM_NOTARY_KEYCHAIN:-}" ] && keychain=(--keychain "$PM_NOTARY_KEYCHAIN")
  xcrun notarytool submit "$PKG" --keychain-profile "$PM_NOTARY_PROFILE" \
    "${keychain[@]+"${keychain[@]}"}" --wait || {
    echo "installer: notarization was refused; the submission log says which file and why:" >&2
    echo "           xcrun notarytool log <submission-id> --keychain-profile $PM_NOTARY_PROFILE" >&2
    exit 1
  }
  xcrun stapler staple "$PKG"
  xcrun stapler validate "$PKG"
fi

bytes="$(wc -c <"$PKG" | tr -d ' ')"
echo
printf 'built %s, %s bytes (~%s MiB)\n' "$PKG" "$bytes" "$((bytes / 1024 / 1024))"
if [ "$NOTARIZE" -eq 1 ]; then
  echo "  notarized and stapled: a recipient double-clicks it and Installer opens"
else
  echo "  unsigned: for this Mac only. A release takes the --notarize one."
fi
