# `icon/`

**Generated; do not edit these files.** `task icon` (`cargo run -p pm-display --example icons -- icon`)
draws them from `crates/playback/pm-display/src/icon.rs`, as KaraokeMachine's `icon/` comes from
`km-display`.

- `pianomachine.ico`, `pianomachine-256.png`: the app. `build.rs` puts the `.ico` in the Windows
  executable; the window draws the same picture at run time (`pm_display::set_window_icon`).
- `pianomachine-1024.png`: the iOS app's icon, copied into its asset catalog by
  `tools/port/machine/ios/build.sh`.
- `pianomachine-pocket.ico`, `pianomachine-pocket-256.png`, `pianomachine-pocket-1024.png`:
  PianoMachine Pocket, the same drawing as the app's on a teal plate with four keys; the `.ico` for
  its executable, the window's picture at run time (`pm_display::set_program_window_icon` with
  `Program::Pocket`), and the 1024 px picture for its iPhone app.
- `pm-pack.ico`, `pm-pack-256.png`: the command line over specs; the `.ico` is in its executable.

The same run draws the Android apps' launcher icons, the iOS apps' pictures at each density's size,
into `ports/machine/android/app/src/{machine,pocket}/res/mipmap-*/ic_launcher.png`.

**Temporary drawings**, until the programs have designed icons. The Package Builder and the Spec
Editor keep their own drawings and `.ico` files in their crates.

Not under any `assets/` folder: nothing here is read at run time.
