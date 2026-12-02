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
| [`layout.md`](layout.md) | One layout for the mouse and for touch: panels, part roles, a new song list ([mockup](layout-mockup.html)) |
