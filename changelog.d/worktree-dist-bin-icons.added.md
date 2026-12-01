- `task dist:bin` stages every program into one folder, `dist/bin/<platform>`, and their console
  forms into `dist/bin-console/<platform>`; `ZIP=1` adds a versioned archive of each.
- On Windows the app, the Package Builder and the Spec Editor open no console beside their window;
  `pianomachine-console`, `pm-package-builder-console` and `pm-spec-editor-console` print to the
  terminal instead.
- The app and `pm-pack` have their own (temporary) icons, and the app's window shows its icon.
