#!/usr/bin/env bash
#
# Fills the GitHub release of the current version with the carriers the staging scripts left in
# dist/, as KaraokeMachine's tools/dist/release.sh does: the release workflow runs it on the files its
# platform jobs built, and a Mac runs it to add the macOS package.
#
#   tools/dist/release.sh --check-tag                     # HEAD is tagged v<version>, or fail
#   tools/dist/release.sh --list --platforms windows,linux  # the files a release would take
#   tools/dist/release.sh --notes [--elsewhere macos]     # print the release notes
#   tools/dist/release.sh --manifest --platforms windows,macos  # print the update.json it would hold
#   tools/dist/release.sh --upload --platforms windows,linux,linux-arm64 [--elsewhere macos]
#                                                         # create the draft and upload every carrier
#   tools/dist/release.sh --add --platforms macos         # add carriers to the existing release
#
# **Every release holds an `update.json`**, which the app reads to tell their people a newer
# version is out (`pm-machine-core`'s `updates`; the schema is personal-ai-rules' update-manifest,
# read by personal-ai-shared's `update-check`). It names this version, the changelog section as its
# notes, the release page, and one download per system that has one file for everybody: the setup
# program on Windows, the package on macOS, the unsigned .ipa on iOS and the .apk on Android. Linux
# (a .deb, a tarball or a portable copy) has none, so it is sent to the release page. --add adds the
# macOS package to the update.json already there. It needs `jq`.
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
#   linux         pianomachine_<v>-1_amd64.deb, pianomachine-library_<v>-1_amd64.deb,
#                 pianomachine-<v>-x86_64-unknown-linux-gnu.tar.gz,
#                 pianomachine-portable-<v>-linux-x86_64.tar.gz
#   linux-arm64   the same four for arm64 / aarch64
#   macos         pianomachine-setup-<v>-macos-<arch>.pkg, notarized (never an -unsigned one)
#   ios           pianomachine-<v>-ios-unsigned.ipa (the iPhone and the iPad),
#                 unsigned on purpose: no signature this repository can make installs on a
#                 stranger's device, so the person installing signs it with their own Apple ID
#   android       pianomachine-<v>-android.apk (phones and tablets) and pianomachine-<v>-android.aab
#                 (the same app as an App Bundle, which only Google Play takes), both signed with the
#                 project's release key; a debug-signed one is refused (see check_apks)

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/dist/common.sh
DIST_SCRIPT=release

MODE=""
PLATFORMS=""
ELSEWHERE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --check-tag | --list | --notes | --manifest | --upload | --add) MODE="${1#--}" ;;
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
  echo "release: say what to do: --check-tag, --list, --notes, --manifest, --upload or --add" >&2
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
        "dist/deb/linux/pianomachine-library_$VERSION-1_$deb.deb"
        "dist/tarball/linux/pianomachine-$VERSION-$arch-unknown-linux-gnu.tar.gz"
        "dist/portable/linux/pianomachine-portable-$VERSION-linux-$arch.tar.gz")
      ;;
    macos)
      patterns=("dist/setup/macos/pianomachine-setup-$VERSION-macos-*[0-9a-z].pkg")
      ;;
    ios)
      patterns=("dist/ipa/ios/pianomachine-$VERSION-ios-unsigned.ipa")
      ;;
    android)
      patterns=("dist/apk/android/pianomachine-$VERSION-android.apk"
        "dist/apk/android/pianomachine-$VERSION-android.aab")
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
# release cannot install over it. The App Bundle is checked too: Google Play refuses one the debug
# key signed. **A machine with no apksigner says so rather than passing**: it is in the Android SDK's
# build-tools, and silence would read as a check that ran. A bundle is read with the JDK's keytool.
check_apks() { # <file...>
  local file cn refused=0
  for file in "$@"; do
    case "$file" in *.apk | *.aab) ;; *) continue ;; esac
    if ! cn="$(bash tools/port/apk-signer.sh --cn "$file")"; then
      echo "release: no apksigner (keytool for an .aab), or none that named a certificate, so" >&2
      echo "         $(basename "$file") cannot be checked for the debug key. Install the Android" >&2
      echo "         SDK's build-tools and a JDK." >&2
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

# This version's section of CHANGELOG.md, without its heading; nothing when it has none.
changelog_section() {
  awk -v v="$VERSION" '
    /^## / { if (found) exit; if (index($0, "[" v "]")) { found = 1; next } }
    found { print }
  ' CHANGELOG.md | sed -e '/./,$!d'
}

notes() {
  local section dl="$REPO_URL/releases/download/$TAG"
  section="$(changelog_section)"
  cat <<NOTES
Learn to play songs from MIDI and KAR files, on any instrument, alone or in a band rehearsal. Notes
fall toward an on-screen keyboard in time with the music. Pick the parts you play yourself; the rest
of the song plays along as your accompaniment.

## Download

| File | For |
|---|---|
| [\`pianomachine-setup-$VERSION-windows-x86_64.exe\`]($dl/pianomachine-setup-$VERSION-windows-x86_64.exe) | Windows |
| [\`pianomachine-setup-$VERSION-macos-aarch64.pkg\`]($dl/pianomachine-setup-$VERSION-macos-aarch64.pkg) | macOS on Apple Silicon |
| [\`pianomachine_$VERSION-1_amd64.deb\`]($dl/pianomachine_$VERSION-1_amd64.deb) | Debian and Ubuntu |
| [\`pianomachine_$VERSION-1_arm64.deb\`]($dl/pianomachine_$VERSION-1_arm64.deb) | Raspberry Pi OS, and Debian on arm64 |
| [\`pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz\`]($dl/pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz) | Any other Linux |
| [\`pianomachine-$VERSION-ios-unsigned.ipa\`]($dl/pianomachine-$VERSION-ios-unsigned.ipa) | iPhone and iPad |
| [\`pianomachine-$VERSION-android.apk\`]($dl/pianomachine-$VERSION-android.apk) | Android phone and tablet |

Each of these has PianoMachine, the PM Package Builder and \`pm-pack\`, and all but the \`.deb\`
files have \`pm-library\`, the song library, too; the iPhone's, the iPad's and Android's have the
app alone. **Every file** below describes them, and has the portable copies and the song library's
own Debian package.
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
| \`pianomachine-library_$VERSION-1_amd64.deb\` | **The song library** on Debian or Ubuntu, amd64: one computer holding the home's packages for every PianoMachine, with no screen needed. Its service is installed switched off; \`sudo systemctl enable --now pm-library\` starts it now and at every boot. |
| \`pianomachine-library_$VERSION-1_arm64.deb\` | **The song library** on Raspberry Pi OS, or Debian or Ubuntu on arm64, the same way. |
| \`pianomachine-$VERSION-x86_64-unknown-linux-gnu.tar.gz\` | Any other 64-bit Linux. Unpack it anywhere, then run \`./install.sh\` for the menus and file types. |
| \`pianomachine-$VERSION-aarch64-unknown-linux-gnu.tar.gz\` | Any other 64-bit Linux on ARM, the same way. |
| \`pianomachine-portable-$VERSION-linux-x86_64.tar.gz\` | Any 64-bit Linux: **a portable copy**. Unpack it anywhere and run it; nothing is installed. |
| \`pianomachine-portable-$VERSION-linux-aarch64.tar.gz\` | Any 64-bit Linux on ARM: **a portable copy**, the same as the one above. |
| \`pianomachine-$VERSION-ios-unsigned.ipa\` | The app on an iPhone or an iPad. Sign it before installing it; see **Before you install** below. |
| \`pianomachine-$VERSION-android.apk\` | The app on an Android phone or tablet, Android 10 or later, 64-bit ARM. Open it on the device to install it; see **Before you install** below. |
| \`pianomachine-$VERSION-android.aab\` | The same Android app as an App Bundle, the form Google Play takes. No device can install it: use the \`.apk\`. |

\`SHA256SUMS.txt\` holds the checksum of each file. The portable copies and the tarballs register no
file types: run \`pianomachine --register\` and \`pm-package-builder --register\` for that.

## Before you install

- **Windows** shows *"Windows protected your PC"*, because the setup program is not code-signed yet.
  Click **More info**, then **Run anyway**.
- **The \`.ipa\` file is unsigned, and you sign them yourself** with your own
  Apple ID, using a sideloading tool on a computer. An app signed with a free Apple ID stops opening after seven days
  and is signed again the same way.
- **The Android \`.apk\`** is not from Google Play, so Android asks once to allow installing apps
  from the browser or file manager that opened it. Each release installs over the last and keeps
  your settings and songs.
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

sha_of() { # <file> -> its SHA-256, in hex
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

sums() { # <file...> -> SHA256SUMS lines, by file name
  local file
  for file in "$@"; do
    printf '%s  %s\n' "$(sha_of "$file")" "$(basename "$file")"
  done
}

# The key update.json gives <file> under `assets` (`update-check` looks up `<os>-<arch>`, then
# `<os>`), or nothing for a carrier it does not offer: only the one file a system's people all take.
manifest_key() { # <file>
  local name arch
  name="$(basename "$1")"
  case "$name" in
    pianomachine-setup-*-windows-x86_64.exe) echo windows-x86_64 ;;
    pianomachine-setup-*-macos-*.pkg)
      arch="${name##*-macos-}"
      echo "macos-${arch%.pkg}"
      ;;
    pianomachine-*-ios-unsigned.ipa) echo ios ;;
    pianomachine-*-android.apk) echo android ;;
  esac
}

# update.json for <file...>, printed: the assets of <base> (an update.json already uploaded, or an
# empty path) with those of the files added over them.
manifest() { # <base> <file...>
  command -v jq >/dev/null 2>&1 || {
    echo "release: update.json is written with jq, which is not installed." >&2
    return 1
  }
  local base="$1" file key name assets='{}' prerelease=false
  shift
  if [ -s "$base" ]; then
    assets="$(jq -c '.assets // {}' "$base")"
  fi
  for file in "$@"; do
    key="$(manifest_key "$file")"
    [ -n "$key" ] || continue
    name="$(basename "$file")"
    assets="$(jq -c --arg k "$key" --arg n "$name" \
      --arg url "$REPO_URL/releases/download/$TAG/$name" --arg sha "$(sha_of "$file")" \
      --argjson size "$(wc -c <"$file" | tr -d ' ')" \
      '. + {($k): {name: $n, url: $url, sha256: $sha, size: $size}}' <<<"$assets")"
  done
  case "$VERSION" in *-*) prerelease=true ;; esac
  changelog_section | jq -Rs --arg version "$VERSION" --arg tag "$TAG" \
    --argjson prerelease "$prerelease" --arg url "$REPO_URL/releases/tag/$TAG" \
    --argjson assets "$assets" \
    '{schema: 1, version: $version, tag: $tag, prerelease: $prerelease,
      notes: sub("\\s+$"; ""), url: $url,
      assets: ($assets | to_entries | sort_by(.key) | from_entries)}'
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
  manifest)
    collect >&2 # only the JSON goes to stdout
    manifest "" "${FILES[@]}"
    ;;
  upload)
    collect
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    notes >"$work/notes.md"
    check_notes "$work/notes.md" "${FILES[@]}"
    sums "${FILES[@]}" >"$work/SHA256SUMS.txt"
    manifest "" "${FILES[@]}" >"$work/update.json"
    if state="$(gh release view "$TAG" --json isDraft --jq .isDraft 2>/dev/null)"; then
      if [ "$state" != true ]; then
        echo "release: $TAG is published already; a published release is changed by hand." >&2
        exit 1
      fi
      dist_step "updating the draft $TAG"
      gh release edit "$TAG" --notes-file "$work/notes.md"
      gh release upload "$TAG" "${FILES[@]}" "$work/SHA256SUMS.txt" "$work/update.json" --clobber
    else
      dist_step "creating the draft $TAG"
      args=(--draft --verify-tag --title "PianoMachine $VERSION" --notes-file "$work/notes.md")
      case "$VERSION" in *-*) args+=(--prerelease) ;; esac
      gh release create "$TAG" "${args[@]}" "${FILES[@]}" "$work/SHA256SUMS.txt" "$work/update.json"
    fi
    printf '   %s\n' "${FILES[@]##*/}" SHA256SUMS.txt update.json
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
    mkdir "$work/kept-manifest"
    gh release download "$TAG" --pattern update.json --dir "$work/kept-manifest" 2>/dev/null || true
    manifest "$work/kept-manifest/update.json" "${FILES[@]}" >"$work/update.json"
    dist_step "adding to $TAG"
    gh release upload "$TAG" "${FILES[@]}" "$work/SHA256SUMS.txt" "$work/update.json" --clobber
    printf '   %s\n' "${FILES[@]##*/}" update.json
    ;;
esac
