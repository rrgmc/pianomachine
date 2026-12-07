# shellcheck shell=bash
#
# The font both mobile apps carry: DejaVu Sans, pinned and checked, fetched once a machine into a
# cache. Shared by tools/port/machine/ios/assets.sh and tools/port/machine/android/assets.sh, so the
# pin and its digests are in one place.
#
#   . tools/port/font.sh         # from the repository root, which every caller cd's to first
#   font_fetch                   # then this, which sets FONT_FILE and FONT_LICENSE_FILE
#
# Sourced, never executed: no shebang and no `set -euo pipefail`, as tools/port/ndk.sh.
#
# **Why a font at all**: the General MIDI bank is compiled into the apps (`pm-bank`), so they need
# no SoundFont, but they do need a font: the desktops' are found by path, and iOS and Android keep
# their own at paths they do not promise. DejaVu Sans is the face KaraokeMachine's iOS app and Linux
# tarball carry, and its license goes beside it.
#
# The download is cached in ${XDG_CACHE_HOME:-~/.cache}/pianomachine/fonts.

FONT_CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/pianomachine/fonts"

# KaraokeMachine's pin (tools/setup/fetch-assets.sh): the archive and each member are checked apart,
# so the second check says `tar` took the file this pin means.
FONT_VER="2.37"
FONT_ARCHIVE="dejavu-fonts-ttf-$FONT_VER.tar.bz2"
FONT_URL="https://github.com/dejavu-fonts/dejavu-fonts/releases/download/version_2_37/$FONT_ARCHIVE"
FONT_ARCHIVE_DIGEST="fa9ca4d13871dd122f61258a80d01751d603b4d3ee14095d65453b4e846e17d7"
FONT_MEMBER="dejavu-fonts-ttf-$FONT_VER/ttf/DejaVuSans.ttf"
FONT_DIGEST="7da195a74c55bef988d0d48f9508bd5d849425c1770dba5d7bfc6ce9ed848954"
FONT_LIC_MEMBER="dejavu-fonts-ttf-$FONT_VER/LICENSE"
FONT_LIC_DIGEST="7a083b136e64d064794c3419751e5c7dd10d2f64c108fe5ba161eae5e5958a93"

# The SHA-256 of a file: `shasum` on macOS, `sha256sum` where that is what there is.
font_digest() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# Returns 1, saying so, unless `file` has `want` as its SHA-256.
font_check() {
  local file="$1" want="$2" got
  got="$(font_digest "$file")"
  if [ "$got" != "$want" ]; then
    echo "font: $file has SHA-256 $got, not $want" >&2
    return 1
  fi
}

# Fetches the font into the cache unless it is there and checked, then sets FONT_FILE and
# FONT_LICENSE_FILE to the cached copies. Returns 1 on any failure.
font_fetch() {
  FONT_FILE="$FONT_CACHE/DejaVuSans-$FONT_VER.ttf"
  FONT_LICENSE_FILE="$FONT_CACHE/DejaVuSans-$FONT_VER-LICENSE.txt"
  if [ -f "$FONT_FILE" ] && [ "$(font_digest "$FONT_FILE")" = "$FONT_DIGEST" ] \
    && [ -f "$FONT_LICENSE_FILE" ] && [ "$(font_digest "$FONT_LICENSE_FILE")" = "$FONT_LIC_DIGEST" ]; then
    return 0
  fi
  echo "== fetching DejaVu Sans $FONT_VER"
  mkdir -p "$FONT_CACHE" || return 1
  local work status=0
  work="$(mktemp -d)" || return 1
  {
    curl -fsSL -o "$work/$FONT_ARCHIVE" "$FONT_URL" &&
      font_check "$work/$FONT_ARCHIVE" "$FONT_ARCHIVE_DIGEST" &&
      tar -xjf "$work/$FONT_ARCHIVE" -C "$work" "$FONT_MEMBER" "$FONT_LIC_MEMBER" &&
      font_check "$work/$FONT_MEMBER" "$FONT_DIGEST" &&
      font_check "$work/$FONT_LIC_MEMBER" "$FONT_LIC_DIGEST" &&
      cp "$work/$FONT_MEMBER" "$FONT_FILE" &&
      cp "$work/$FONT_LIC_MEMBER" "$FONT_LICENSE_FILE"
  } || status=1
  rm -rf "$work"
  return "$status"
}
