#!/bin/sh
#
# Double-clicked in Finder, this opens Terminal and runs uninstall.sh, which asks for the
# administrator password through sudo: the package put files where only an administrator may
# remove them. As KaraokeMachine's uninstall.command.

here=$(cd "$(dirname "$0")" && pwd)
echo "This removes PianoMachine, PianoMachine Pocket, the PM Package Builder and pm-pack."
echo "Your packages and settings are left alone."
echo
printf 'Remove them? [y/N] '
read -r answer
case "$answer" in
  y | Y | yes) sudo sh "$here/uninstall.sh" ;;
  *) echo "Nothing was removed." ;;
esac
