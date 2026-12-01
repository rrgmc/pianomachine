- Releases now carry every program (the app, the PM Package Builder, the PM Spec Editor and
  `pm-pack`) in KaraokeMachine's kinds of carriers: a Windows setup program that installs for the
  current user with no administrator, a Windows portable zip, a notarized macOS `.pkg` with an
  `.app` per program, and for Linux on x86_64 and arm64 a `.deb`, a tarball with `install.sh` for the
  menus, and a portable archive. Each program has its icon in the Start menu, the Linux menus and
  Applications. A release is published as a draft first.
- Double-clicking a `.pmpkg` song package opens it with PianoMachine, and a folder's `.pmbuild`
  opens in the Package Builder, on Windows, macOS and Linux; the Windows setup program asks, ticked
  by default. MIDI and KAR files are not associated. `pianomachine --register` and
  `pm-package-builder --register` (and `--unregister`) set this up for a portable copy.
- A `.pmpkg` given to PianoMachine on its command line, dropped on its window or double-clicked is
  added to the packages folder and its songs listed, instead of failing as a song.
- On macOS a `.pmbuild` double-clicked while the Package Builder is open opens its folder.
- `task dist:windows`, `task dist:linux` and `task dist:macos` build the release carriers locally.
