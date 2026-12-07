#!/usr/bin/env bash
#
# Fills the GitHub release of the current version with the carriers the staging scripts left in
# dist/, as KaraokeMachine's tools/dist/release.sh does: the release workflow runs it on the files its
# platform jobs built, and a Mac runs it to add the macOS package.
#
#   tools/dist/release.sh --check-tag                     # HEAD is tagged v<version>, or fail
#   tools/dist/release.sh --list --platforms windows,linux  # the files a release would take
#   tools/dist/release.sh --notes [--elsewhere macos]     # print the release notes
#   tools/dist/release.sh --upload --platforms windows,linux,linux-arm64 [--elsewhere macos]
#                                                         # create the draft and upload every carrier
#   tools/dist/release.sh --add --platforms macos         # add carriers to the existing release
#
# **A release is a draft until a person publishes it**: --upload creates it as one, and nothing here
# publishes. `gh release edit v<version> --draft=false` does, from someone who has opened the page.
#
# **Every platform named must have every one of its carriers**, or nothing is uploaded: a release
# missing a file is the failure worth stopping for. `--elsewhere macos` names a platform whose
# carrier is added later from somewhere else; the notes say so and say how.
#
# Platforms and their carriers, by the names the staging scripts give them:
#
#   windows       pianomachine-setup-<v>-windows-x86_64.exe, pianomachine-portable-<v>-windows-x86_64.zip
#   linux         pianomachine_<v>-1_amd64.deb, pianomachine-<v>-x86_64-unknown-linux-gnu.tar.gz,
#                 pianomachine-portable-<v>-linux-x86_64.tar.gz
#   linux-arm64   the same three for arm64 / aarch64
#   macos         pianomachine-setup-<v>-macos-<arch>.pkg, notarized (never an -unsigned one)
#   ios           pianomachine-<v>-ios-unsigned.ipa (the iPad app) and
#                 pianomachine-pocket-<v>-ios-unsigned.ipa (PianoMachine Pocket, the iPhone's),
#                 unsigned on purpose: no signature this repository can make installs on a
#                 stranger's device, so the person installing signs it with their own Apple ID
#   android       pianomachine-<v>-android.apk (the full app, for tablets) and
#                 pianomachine-pocket-<v>-android.apk (PianoMachine Pocket, the phone's), signed with
#                 the project's release key; a debug-signed one is refused (see the end of the file)

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/dist/common.sh
DIST_SCRIPT=release

MODE=""
PLATFORMS=""
ELSEWHERE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --check-tag | --list | --notes | --upload | --add) MODE="${1#--}" ;;
    --platforms)
      shift
      PLATFORMS="$1"
      ;;
    --elsewhere)
      shift
      ELSEWHERE="$1"
      ;;
    -v | --verbose) DIST_VERBOSE=1 ;;
    -h | --help)
      sed -n '6,13p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "release: unknown option $1" >&2
      exit 2
      ;;
  esac
  shift
done
[ -n "$MODE" ] || {
  echo "release: say what to do: --check-tag, --list, --notes, --upload or --add" >&2
  exit 2
}

VERSION="$(dist_version)"
TAG="v$VERSION"

# The carriers of <platform>, one path per line; fails naming what is missing.
carriers() { # <platform>
  local patterns=() pattern found missing=0
  case "$1" in
    windows)
      patterns=("dist/setup/windows/pianomachine-setup-$VERSION-windows-x86_64.exe"
        "dist/portable/windows/pianomachine-portable-$VERSION-windows-x86_64.zip")
      ;;
    linux | linux-arm64)
      local deb=amd64 arch=x86_64
      [ "$1" = linux-arm64 ] && deb=arm64 arch=aarch64
      patterns=("dist/deb/linux/pianomachine_$VERSION-1_$deb.deb"
        "dist/tarball/linux/pianomachine-$VERSION-$arch-unknown-linux-gnu.tar.gz"
        "dist/portable/linux/pianomachine-portable-$VERSION-linux-$arch.tar.gz")
      ;;
    macos)
      patterns=("dist/setup/macos/pianomachine-setup-$VERSION-macos-*[0-9a-z].pkg")
      ;;
    ios)
      patterns=("dist/ipa/ios/pianomachine-$VERSION-ios-unsigned.ipa"
        "dist/ipa/ios/pianomachine-pocket-$VERSION-ios-unsigned.ipa")
      ;;
    android)
      patterns=("dist/apk/android/pianomachine-$VERSION-android.apk"
        "dist/apk/android/pianomachine-pocket-$VERSION-android.apk")
      ;;
    *)
      echo "release: unknown platform $1" >&2
      return 1
      ;;
  esac
  for pattern in "${patterns[@]}"; do
    found=0
    for file in $pattern; do
      case "$file" in *-unsigned.pkg) continue ;; esac
      if [ -f "$file" ]; then
        printf '%s\n' "$file"
        found=1
      fi
    done
    if [ "$found" -eq 0 ]; then
      echo "release: $1 has no $(basename "$pattern")" >&2
      missing=1
    fi
  done
  return "$missing"
}

# Every carrier of the platforms in PLATFORMS, into FILES.
collect() {
  [ -n "$PLATFORMS" ] || {
    echo "release: --platforms names none" >&2
    exit 2
  }
  FILES=()
  local platform missing=0 list
  for platform in ${PLATFORMS//,/ }; do
    if list="$(carriers "$platform")"; then
      while IFS= read -r file; do FILES+=("$file"); done <<<"$list"
    else
      missing=1
    fi
  done
  [ "$missing" -eq 0 ] || {
    echo "release: nothing uploaded; build the missing carriers first." >&2
    exit 1
  }
  check_apks "${FILES[@]}"
}

# **A debug-signed APK is refused here and nowhere else**, as in KaraokeMachine's release.sh. The
# build only reports which key it used, since anyone may build one; a release is a page people are
# sent, and the debug key is per machine, so an APK signed with it installs over nothing and a later
# release cannot install over it. **A machine with no apksigner says so rather than passing**: it
# is in the Android SDK's build-tools, and silence would read as a check that ran.
check_apks() { # <file...>
  local file cn refused=0
  for file in "$@"; do
    case "$file" in *.apk) ;; *) continue ;; esac
    if ! cn="$(bash tools/port/apk-signer.sh --cn "$file")"; then
      echo "release: no apksigner, or none that named a certificate, so $(basename "$file")" >&2
      echo "         cannot be checked for the debug key. Install the Android SDK's build-tools." >&2
      refused=1
    elif [ "$cn" = "Android Debug" ]; then
      echo "release: $(basename "$file") is signed with the debug key. Build it with the release key" >&2
      echo "         (PM_ANDROID_KEYSTORE, see BUILDING.md), or it installs over no release." >&2
      refused=1
    else
      dist_detail "signed $(basename "$file") -- $cn"
    fi
  done
  [ "$refused" -eq 0 ] || exit 1
}

# The release body, laid out as KaraokeMachine's: what PianoMachine is, a short table of the file
# each platform wants (linked, so it downloads from the top of the page), this version's changelog,
# every file with what it is for, and what each system asks on install.
REPO_URL="https://github.com/rrgmc/pianomachine"
notes() {
  local section dl="$REPO_URL/releases/download/$TAG"
  section="$(awk -v v="$VERSION" '
    /^## / { if (found) exit; if (index($0, "[" v "]")) { found = 1; next } }
    found { print }
  ' CHANGELOG.md | sed -e '/./,$!d')"
  cat <<NOTES
Learn to play songs from MIDI and KAR files, on any instrument. Notes fall toward an on-screen
keyboard in time with the music. Pick the parts you play yourself; the rest of the song plays along
as your accompaniment.

## Download

| File | For |
|---|---|
| [\`pianomachine-setup-$VERSION-windows-x86_64.exe\`]($dl/pianomachine-setup-$VERSION-windows-x86_64.exe) | Windows |
| [\`pianomachine-setup-$VERSION-macos-aarch64.pkg\`]($dl/pianomachine-setup-$VERSION-macos-aarch64.pkg) | macOS on Apple Silicon |
| [\`pianomachine_$VERSION-1_amd64.deb\`]($dl/pianomachine_$VERSION-1_amd64.deb) | Debian and Ubuntu |
| [\`pianomachine_$VERSION-1_arm64.deb\`]($dl/pianomachine_$VERSION-1_arm64.deb) | Raspberry Pi OS, and Debian on arm64 |
| [\`pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz\`]($dl/pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz) | Any other Linux |
| [\`pianomachine-$VERSION-ios-unsigned.ipa\`]($dl/pianomachine-$VERSION-ios-unsigned.ipa) | iPad |
| [\`pianomachine-pocket-$VERSION-ios-unsigned.ipa\`]($dl/pianomachine-pocket-$VERSION-ios-unsigned.ipa) | iPhone: PianoMachine Pocket |
| [\`pianomachine-$VERSION-android.apk\`]($dl/pianomachine-$VERSION-android.apk) | Android tablet |
| [\`pianomachine-pocket-$VERSION-android.apk\`]($dl/pianomachine-pocket-$VERSION-android.apk) | Android phone: PianoMachine Pocket |

Each of these has PianoMachine, PianoMachine Pocket, the PM Package Builder and \`pm-pack\`; the
iPad's and the Android tablet's have the app alone, and the iPhone's and the Android phone's
PianoMachine Pocket alone. **Every file** below describes them, and has the portable copies.
NOTES
  if [ -n "$section" ]; then
    printf '\n## What changed\n\n%s\n' "$section"
  fi
  cat <<NOTES

## Every file

| File | For |
|---|---|
| \`pianomachine-setup-$VERSION-windows-x86_64.exe\` | Windows 10 or 11, 64-bit. The setup program, with every program. It installs for your account only and does not ask for an administrator password. |
| \`pianomachine-portable-$VERSION-windows-x86_64.zip\` | Windows 10 or 11, 64-bit: **a portable copy**. Unzip it anywhere and run it. Every program is in it, and nothing is installed. |
| \`pianomachine-setup-$VERSION-macos-aarch64.pkg\` | macOS on Apple Silicon, notarized. The apps go to \`/Applications\` and the commands to \`/usr/local/bin\`. It asks for your administrator password once. |
| \`pianomachine_$VERSION-1_amd64.deb\` | Debian or Ubuntu, amd64. Install it with \`sudo apt install ./pianomachine_$VERSION-1_amd64.deb\`. |
| \`pianomachine_$VERSION-1_arm64.deb\` | Raspberry Pi OS, or Debian or Ubuntu on arm64. Install it with \`sudo apt install ./pianomachine_$VERSION-1_arm64.deb\`. |
| \`pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz\` | Any other 64-bit Linux. Unpack it anywhere, then run \`./install.sh\` for the menus and file types. |
| \`pianomachine-$VERSION-aarch64-unknown-linux-gnu.tar.gz\` | Any other 64-bit Linux on ARM, the same way. |
| \`pianomachine-portable-$VERSION-linux-x86_64.tar.gz\` | Any 64-bit Linux: **a portable copy**. Unpack it anywhere and run it; nothing is installed. |
| \`pianomachine-portable-$VERSION-linux-aarch64.tar.gz\` | Any 64-bit Linux on ARM: **a portable copy**, the same as the one above. |
| \`pianomachine-$VERSION-ios-unsigned.ipa\` | The app on an iPad. Sign it before installing it; see **Before you install** below. |
| \`pianomachine-pocket-$VERSION-ios-unsigned.ipa\` | PianoMachine Pocket on an iPhone, the simpler app for playing along. Sign it as the iPad's. |
| \`pianomachine-$VERSION-android.apk\` | The app on an Android tablet, Android 10 or later, 64-bit ARM. Open it on the tablet to install it; see **Before you install** below. |
| \`pianomachine-pocket-$VERSION-android.apk\` | PianoMachine Pocket on an Android phone, Android 10 or later, 64-bit ARM, the same way. |

\`SHA256SUMS.txt\` holds the checksum of each file. The portable copies and the tarballs register no
file types: run \`pianomachine --register\` and \`pm-package-builder --register\` for that.

## Before you install

- **Windows** shows *"Windows protected your PC"*, because the setup program is not code-signed yet.
  Click **More info**, then **Run anyway**.
- **The iPad and iPhone \`.ipa\` files are unsigned, and you sign them yourself** with your own
  Apple ID, using a sideloading tool on a computer. An app signed with a free Apple ID stops opening after seven days
  and is signed again the same way.
- **The Android \`.apk\` files** are not from Google Play, so Android asks once to allow installing
  apps from the browser or file manager that opened them. Each release installs over the last and
  keeps your settings and songs.
NOTES
  case ",$ELSEWHERE," in
    *,macos,*)
      cat <<'NOTES'

**The macOS package is added from a Mac.** It is published notarized or not at all, and this
release was built without the signing secrets, so a maintainer adds it with `task release:macos`.
NOTES
      ;;
  esac
}

# Fails naming every file in <file...> that the body does not name: a carrier added to `carriers`
# and forgotten in `notes` would otherwise be uploaded with no word about what it is.
check_notes() { # <notes file> <file...>
  local body="$1" file missing=0
  shift
  for file in "$@"; do
    if ! grep -qF "\`$(basename "$file")\`" "$body"; then
      echo "release: the notes do not name $(basename "$file"); add it to notes() in $0." >&2
      missing=1
    fi
  done
  return "$missing"
}

sums() { # <file...> -> SHA256SUMS lines, by file name
  local file
  for file in "$@"; do
    if command -v sha256sum >/dev/null 2>&1; then
      printf '%s  %s\n' "$(sha256sum "$file" | cut -d' ' -f1)" "$(basename "$file")"
    else
      printf '%s  %s\n' "$(shasum -a 256 "$file" | cut -d' ' -f1)" "$(basename "$file")"
    fi
  done
}

case "$MODE" in
  check-tag)
    at="$(git describe --exact-match --tags HEAD 2>/dev/null || true)"
    if [ "$at" != "$TAG" ]; then
      echo "release: HEAD is ${at:-not tagged}; the release of $VERSION is built at $TAG." >&2
      exit 1
    fi
    echo "release: HEAD is $TAG"
    ;;
  list)
    collect
    printf '%s\n' "${FILES[@]}"
    ;;
  notes)
    notes
    ;;
  upload)
    collect
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    notes >"$work/notes.md"
    check_notes "$work/notes.md" "${FILES[@]}"
    sums "${FILES[@]}" >"$work/SHA256SUMS.txt"
    if state="$(gh release view "$TAG" --json isDraft --jq .isDraft 2>/dev/null)"; then
      if [ "$state" != true ]; then
        echo "release: $TAG is published already; a published release is changed by hand." >&2
        exit 1
      fi
      dist_step "updating the draft $TAG"
      gh release edit "$TAG" --notes-file "$work/notes.md"
      gh release upload "$TAG" "${FILES[@]}" "$work/SHA256SUMS.txt" --clobber
    else
      dist_step "creating the draft $TAG"
      args=(--draft --verify-tag --title "PianoMachine $VERSION" --notes-file "$work/notes.md")
      case "$VERSION" in *-*) args+=(--prerelease) ;; esac
      gh release create "$TAG" "${args[@]}" "${FILES[@]}" "$work/SHA256SUMS.txt"
    fi
    printf '   %s\n' "${FILES[@]##*/}" SHA256SUMS.txt
    echo "release: the draft is ready; publish it from its page, or: gh release edit $TAG --draft=false"
    ;;
  add)
    collect
    gh release view "$TAG" >/dev/null 2>&1 || {
      echo "release: there is no release $TAG yet; the release workflow makes it." >&2
      exit 1
    }
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    gh release download "$TAG" --pattern SHA256SUMS.txt --dir "$work" 2>/dev/null || : >"$work/SHA256SUMS.txt"
    for file in "${FILES[@]}"; do
      grep -v "  $(basename "$file")\$" "$work/SHA256SUMS.txt" >"$work/kept" || true
      mv "$work/kept" "$work/SHA256SUMS.txt"
    done
    sums "${FILES[@]}" >>"$work/SHA256SUMS.txt"
    dist_step "adding to $TAG"
    gh release upload "$TAG" "${FILES[@]}" "$work/SHA256SUMS.txt" --clobber
    printf '   %s\n' "${FILES[@]##*/}"
    ;;
esac
