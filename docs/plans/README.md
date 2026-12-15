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
| [`wait-mode.md`](wait-mode.md) | Wait mode: the song stops at each note of the wait lane until the player strikes it |
| [`native-remote.md`](native-remote.md) | The app as its own remote: another PianoMachine's screen with the app's widgets, no notes |
| [`phone.md`](phone.md) | The app on a phone, built: what is left to check on an iPhone, an Android phone and with a MIDI keyboard |
