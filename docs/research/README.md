# Research notes

Investigations into things the project might or might not do: a file format, a library, an
approach. **They are findings, not commitments.** Nothing in one is decided until it appears in
[`docs/decisions/`](../decisions/).

Each states what was *verified* against what was *inferred*, so a later reader knows how much to
trust it. Add one when an investigation produces knowledge worth not repeating.

| Note | Subject | Bearing on the project |
|---|---|---|
| [`similar-apps.md`](similar-apps.md) | Synthesia and the open-source falling-notes apps | The model PianoMachine follows. **Not yet studied**: links only. |
| [`yamaha-keyboards.md`](yamaha-keyboards.md) | What a Yamaha arranger sends and expects over MIDI | The input's channels, General MIDI mode, Active Sensing, the USB driver |
| [`keyboard-voice.md`](keyboard-voice.md) | Switching the keyboard's own voice to the part being learned, on a PSR-SX720 | A channel routed to Right 1, the voice's bank and program, what to measure first |
| [`bluetooth-midi-adapters.md`](bluetooth-midi-adapters.md) | Bluetooth MIDI adapters for a keyboard, and why busy songs drag | `--midi-thin`, and which adapter to suggest |
| [`mobile-port.md`](mobile-port.md) | Tablets (iPad, Android) and phones, from KaraokeMachine's ports | What ports as is, the touch and layout work, a playing-only mode, MIDI on a tablet |
| [`phone.md`](phone.md) | A phone after the layout redesign: what fits on its screen, and what it is for | Height, not width, runs out; one or two lanes; a compact layout by height; song views as the setup a phone plays. [Decided](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along) as a second app, Pocket |
| [`chord-detection.md`](chord-detection.md) | Naming a song's chords from its notes, scored against the charts some files carry | Chord symbols to show, a chord-complexity score, keeping the files' own charts |
| [`view-modes.md`](view-modes.md) | What other apps draw besides falling notes: fretboards, tab, chord boxes, pitch lanes, fingering charts, sheet music | A fretboard, a pitch track and chord boxes, [decided](../decisions/display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes) for after v1 |
| [`muskey.md`](muskey.md) | Muskey, a music player that turns recordings into chords, tab and sheet music: what its display could teach ours | A capo for the chords first (done); a start for choosing strings and frets; a still page that turns by halves. Ideas only: its code is AGPL-3.0 |
| [`fingering.md`](fingering.md) | Choosing a string and a fret for each guitar and bass note: four ways measured | For the fretboard: choose over the whole part at once. Measured on a stand-in for real fingerings; the large corpus is still to run |
| [`staff-view.md`](staff-view.md) | A staff view: notes placed by time on a grand staff, versus full sheet music | Reading pitch on a staff without transcribing; the open questions, and what notation would add |
| [`staff-libraries.md`](staff-libraries.md) | Libraries that draw staff notation, in Rust, C++ and JavaScript, against `pm-staff`; and `staveloom-core`'s calculation of note values run against ours | None replaces `pm-staff` for the scrolling staff; `cecilia-engrave` is the first to try for a page of sheet music. Our own calculation did better on played music, and should learn triplets |
| [`staff-notation-algorithms.md`](staff-notation-algorithms.md) | The voice, spelling, tie, rest and beam algorithms of `partitura`, `music21` and the Rust libraries, measured against ours on known scores; a crate to hold them | Port none of them: five small changes to our own rules gain as much or more. A crate only to share our rules, once something else needs them |
| [`ipad-power.md`](ipad-power.md) | Where the iPad app's power goes while a song plays, measured with Instruments | What was changed for it, how to measure, and what is left to try |
| [`desktop-share-links.md`](desktop-share-links.md) | Receiving the QR share links on Windows and macOS: paste, the URL scheme, a webcam scanner, the systems' own readers | A scanner in the app, with SDL's camera and `rxing`: measured reading codes on a webcam; `rqrr` too unreliable |
| [`pocket-or-one-app.md`](pocket-or-one-app.md) | Whether Pocket still brings something of its own once its lanes are the full app's | Every difference is a limit or a layout; the cost is input wired twice; one app with a compact mode, published as Pocket too, would cover it. [Decided](../decisions/foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode): one app, Pocket its compact mode |
| [`ui-libraries.md`](ui-libraries.md) | Reusable Rust UI and layout-only libraries beside `sm-ui` | Full frameworks clash with SDL3 2D, `sm-text`, redraw-on-change, and TV D-pad focus; a pure-Rust layout engine (`taffy`) inside `sm-ui` is the one clean win if manual rect math becomes the bottleneck |
