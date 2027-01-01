# `icon/`

**Generated; do not edit these files.** `task icon` (`cargo run -p pm-display --example icons -- icon
ports/machine/android/app/src docs`) draws them from `crates/playback/pm-display/src/icon.rs`, as KaraokeMachine's `icon/` comes from
`km-display`.

- `pianomachine.ico`, `pianomachine-256.png`: the app. `build.rs` puts the `.ico` in the Windows
  executable; the window draws the same picture at run time (`pm_display::set_window_icon`).
- `pianomachine-1024.png`: the iOS app's icon, for the iPhone and the iPad, copied into its asset
  catalog by `tools/port/machine/ios/build.sh`.
- `pm-pack.ico`, `pm-pack-256.png`: the command line over specs; the `.ico` is in its executable.
- `pm-library.ico`, `pm-library-256.png`: the song library. The `.ico` is in its executable, where
  its window and its icon in the Windows notification area read it; the PNG is the macOS menu bar's
  icon and its bundle's.

The same run draws the Android app's launcher icon, the iOS app's picture at each density's size,
into `ports/machine/android/app/src/main/res/mipmap-*/ic_launcher.png`, and the app's icon at 512
pixels into `docs/icon.png`, where tools that show a repository, such as rrapps, look for it.

**Temporary drawings**, until the programs have designed icons. The Package Builder and the Spec
Editor keep their own drawings and `.ico` files in their crates.

Not under any `assets/` folder: nothing here is read at run time.
