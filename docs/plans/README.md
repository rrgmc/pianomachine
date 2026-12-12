# Plans

One file per feature or port being built: what will be built, and in which milestones. A plan is not
a decision, and it is deleted in the change that finishes the work, once what it found has moved to
[`docs/architecture/`](../architecture/) and [`docs/decisions/`](../decisions/). A folder holding
only this file means nothing is being built to a plan. The convention is
[`How the documents are organized`](../decisions/repository.md#how-the-documents-are-organized).

| Plan | What |
|---|---|
| [`v1.md`](v1.md) | The first version, in six milestones |
| [`package-builder.md`](package-builder.md) | The Package Builder, ported from KaraokeMachine's |
| [`song-views.md`](song-views.md) | Song views: a song's parts saved by the player, moved between devices as a folder |
| [`ipad.md`](ipad.md) | The whole app on an iPad: the shell (done), the device, settings, Bluetooth MIDI |
| [`android.md`](android.md) | The Android port: Pocket on phones first, then the full app on tablets, signed APKs in every release |
| [`one-app.md`](one-app.md) | One app: the full app's compact mode on small screens, every song opening as it was left, then Pocket removed |
| [`pocket.md`](pocket.md) | PianoMachine Pocket, built: what is left to check in the iOS simulator, on an iPhone and with a MIDI keyboard |
