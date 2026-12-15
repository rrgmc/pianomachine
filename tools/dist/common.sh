# shellcheck shell=bash
#
# What every carrier script needs, as KaraokeMachine's `tools/dist/common.sh` gives it, cut down to
# what PianoMachine's carriers use.
#
#   . tools/dist/common.sh        # from the repository root
#
# Sourced, never run: no shebang and no `set -euo pipefail`, because a sourced file must not change
# the caller's shell. Set DIST_SCRIPT to the script's name, for the messages.
#
# **The carriers gather; they do not build.** Every one of them starts from what `tools/dist/bin.sh`
# staged in `dist/bin/<platform>` (and `dist/bin-console/<platform>`), so which programs exist, which
# features each is built with and what their licenses are is said once, there.

DIST_VERBOSE="${DIST_VERBOSE:-0}"

# The workspace version, read from `[workspace.package]` in Cargo.toml: no toolchain needed, so the
# release job and a Docker host can ask it. The same awk the release check uses.
dist_version() {
  awk '
    /^\[/ { section = $0 }
    /^version[[:space:]]*=/ && section == "[workspace.package]" {
      gsub(/^version[[:space:]]*=[[:space:]]*"|".*$/, ""); print; exit
    }
  ' Cargo.toml
}

# windows, macos or linux: the platform this shell runs on.
dist_platform() {
  case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN* | Windows_NT) printf 'windows' ;;
    Darwin) printf 'macos' ;;
    *) printf 'linux' ;;
  esac
}

# x86_64 or aarch64: the machine this shell runs on, in Rust's spelling (macOS says arm64).
dist_arch() {
  case "$(uname -m)" in
    x86_64 | amd64) printf 'x86_64' ;;
    arm64 | aarch64) printf 'aarch64' ;;
    *) uname -m ;;
  esac
}

# A path as the host's own programs want it: Windows' spelling under Git Bash, for Docker's bind
# mounts and for ISCC, and the path itself elsewhere.
host_path() { # <path>
  if command -v cygpath >/dev/null 2>&1; then cygpath -w "$1"; else printf '%s' "$1"; fi
}

dist_verbose() { [ "$DIST_VERBOSE" = "1" ]; }

# A phase, and a fact about it.
dist_step() { printf '== %s\n' "$*"; }
dist_detail() { printf '   %s\n' "$*"; }

# Runs a command quietly, keeping what it printed, and replays every line if it fails: a build log
# is not a report, but a failure without its log is useless. `-v` (DIST_VERBOSE=1) shows it all.
dist_run() { # <label> <command...>
  local label="$1" log status=0
  shift
  if dist_verbose; then
    "$@"
    return
  fi
  log="$(mktemp)"
  "$@" >"$log" 2>&1 || status=$?
  if [ "$status" -ne 0 ]; then
    echo "${DIST_SCRIPT:-dist}: $label failed (exit $status); its output:" >&2
    cat "$log" >&2
  fi
  rm -f "$log"
  return "$status"
}

# Seconds since <start>, as `1m 05s`.
dist_elapsed() { # <start, from $SECONDS>
  local s=$((SECONDS - $1))
  printf '%dm %02ds' $((s / 60)) $((s % 60))
}

# The programs every carrier holds, in the order their menus list them, and which of them have a
# window (and so a menu entry, an icon and, on macOS, a bundle). pm-pack is the command line.
DIST_PROGRAMS=(pianomachine pm-package-builder pm-pack)
DIST_GUI_PROGRAMS=(pianomachine pm-package-builder)
# The song library, which every carrier of the programs takes from here as well, apart from the
# app's .deb: on Windows and macOS with an icon in the bar and a window (a bundle on macOS, a
# component of each setup program), on Linux headless, in the tarball and the portable copy. On
# Debian it is a package of its own, pianomachine-library, with a systemd unit installed disabled
# (`tools/platform/linux/deb.sh --library`). See `On a desktop the library lives in the icon bar` in
# docs/decisions/library.md.
DIST_LIBRARY_PROGRAMS=(pm-library)

# A program's name in a menu, and where its 256-pixel icon is. It names the macOS bundle too, so the
# app's is two words: the Dock and Launchpad label a bundle by its folder's name (`Under its icon the
# app is "Piano Machine"` in docs/decisions/foundations.md).
dist_program_title() { # <program>
  case "$1" in
    pianomachine) printf 'Piano Machine' ;;
    pm-package-builder) printf 'PM Package Builder' ;;
    pm-library) printf 'PM Library' ;;
    pm-pack) printf 'pm-pack' ;;
  esac
}
dist_program_icon() { # <program>
  case "$1" in
    pianomachine) printf 'icon/pianomachine-256.png' ;;
    pm-package-builder) printf 'tools/cmd/pm-package-builder/icon/pm-package-builder-256.png' ;;
    pm-library) printf 'icon/pm-library-256.png' ;;
    pm-pack) printf 'icon/pm-pack-256.png' ;;
  esac
}

# -- iOS ---------------------------------------------------------------------------------------------

# An `.ipa` around an unsigned app bundle: a zip holding `Payload/<name>.app` and nothing else. Copied
# from KaraokeMachine's `dist_ipa`.
#
# **There is no `xcodebuild -exportArchive` path to this.** Every export method Apple defines signs,
# and each needs a certificate and a provisioning profile naming the devices allowed to run the
# result, so the file would install for its author and nobody else. What ships is unsigned, and the
# person installing it signs it with their own Apple ID.
#
# `ditto` rather than `zip`: a bundle carries symlinks, and a plain zip flattens them.
dist_ipa() { # <app bundle> <ipa path>
  local app="$1" ipa="$2" parent stage
  parent="$(dirname "$ipa")"
  stage="$parent/Payload"
  rm -rf "$stage"
  rm -f "$ipa"
  mkdir -p "$stage"
  ditto "$app" "$stage/$(basename "$app")"
  (cd "$parent" && ditto -c -k --sequesterRsrc --keepParent Payload "$(basename "$ipa")")
  rm -rf "$stage"
}
