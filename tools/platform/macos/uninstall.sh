#!/bin/sh
#
# Removes what the PianoMachine setup package installed, as KaraokeMachine's uninstall.sh does: the
# bundles in /Applications, the commands in /usr/local/bin that point at them, /usr/local/pianomachine,
# and the package receipts. Installed by the package at /usr/local/pianomachine/uninstall.sh; run it
# with sudo, or open "Uninstall PianoMachine.command" beside it.
#
# Your packages and settings, under ~/Library/Application Support/PianoMachine, are left alone.

set -eu

if [ "$(id -u)" -ne 0 ]; then
  echo "uninstall: run this with sudo: sudo $0" >&2
  exit 1
fi

# **The library's login item goes before the library does**, and the library takes it away itself,
# as KaraokeMachine's: `--autostart off` is the one definition of what starting at sign-in wrote. A
# login item belongs to one user and this runs as root, so it is asked as the user who ran sudo.
# Best effort: with no sudo user behind the run, macOS drops a login item whose app has gone.
LIBRARY_EXE="/Applications/PM Library.app/Contents/MacOS/pm-library"
if [ -x "$LIBRARY_EXE" ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != root ]; then
  if sudo -u "$SUDO_USER" "$LIBRARY_EXE" --autostart off >/dev/null 2>&1; then
    echo "stopped PM Library starting at sign-in for $SUDO_USER"
  fi
fi

# The PM Spec Editor is retired, and "PianoMachine" is the app's bundle before it took two words:
# both listed for what an earlier version left.
for app in "Piano Machine" "PianoMachine" "PM Package Builder" "PM Library" "PM Spec Editor"; do
  bundle="/Applications/$app.app"
  [ -d "$bundle" ] || continue
  # Only a bundle this package put there: one whose identifier is PianoMachine's.
  id=$(plutil -extract CFBundleIdentifier raw -o - "$bundle/Contents/Info.plist" 2>/dev/null || true)
  case "$id" in
    com.rrgmc.pianomachine*)
      rm -rf "$bundle"
      echo "removed $bundle"
      ;;
  esac
done

for cmd in pianomachine pm-package-builder pm-library pm-spec-editor pm-pack; do
  link="/usr/local/bin/$cmd"
  [ -e "$link" ] || [ -L "$link" ] || continue
  # A symlink into /usr/local/pianomachine, or a shim naming a PianoMachine bundle.
  if [ -L "$link" ]; then
    case "$(readlink "$link")" in /usr/local/pianomachine/*) rm -f "$link" ;; esac
  elif grep -q "Piano Machine\|PianoMachine\|PM Package Builder\|PM Library\|PM Spec Editor" "$link" 2>/dev/null; then
    rm -f "$link"
  fi
done

for receipt in $(pkgutil --pkgs | grep '^com\.rrgmc\.pianomachine\.' || true); do
  pkgutil --forget "$receipt" >/dev/null
done

rm -rf /usr/local/pianomachine
echo "PianoMachine has been removed. Your packages and settings are in"
echo "~/Library/Application Support/PianoMachine, and the song library's in"
echo "~/Library/Application Support/PianoMachine Library; delete those folders to remove them too."
