# Architecture

How PianoMachine is built. This is the overview: the crates and how they layer, and the threads. The
detail is one file per area under [`docs/architecture/`](architecture/).

Two neighbors worth knowing before you start:

- **[`docs/decisions/`](decisions/) says *what was decided and why***: product-level choices, each an
  entry with its reasoning. This file and its children say *how the thing is built*. When the two
  seem to disagree, the decision is authoritative and the architecture note is out of date.
- **[`Taskfile.yml`](../Taskfile.yml) says how to build, check and run it**; `task` lists it.

## The detail, by area

| File | Covers |
|---|---|
| [`song.md`](architecture/song.md) | `pm-song`: a MIDI file into a timeline in microseconds, parts and how notes are assigned to them |
| [`audio.md`](architecture/audio.md) | `pm-audio`: the sequencer, mutes, the player in the audio callback, the real-time rule; `pm-bank`, the bundled bank |
| [`midi.md`](architecture/midi.md) | `pm-midi`: the optional MIDI out and in, their thread, ports coming and going, latency |
| [`display.md`](architecture/display.md) | `pm-display`: the falling-notes screen, part views, the keyboard, colors and note names, the song frame and side panels, the Parts panel, the song list; `pm-ui`, the widgets and text they are built from; `pm-staff`, staves, clefs, note clusters and vector drawing |
| [`suitability.md`](architecture/suitability.md) | `pm-suitability`: the 0–10 score of how well a song and its parts suit PianoMachine |
| [`packaging.md`](architecture/packaging.md) | `pm-pkg` and `pm-pack`: the container, the manifest, the catalog, specs, building packages |
| [`app.md`](architecture/app.md) | `pianomachine`: the window, the two screens, the data folder, the command line; `pm-machine-core`, what it shares with Pocket; `pm-pocket`, Pocket's screens and loop |
| [`api.md`](architecture/api.md) | `pm-api`: the app's loopback HTTP API, KaraokeMachine's `km-api` in shape; how the app and the Builder use it |
| [`package-builder.md`](architecture/package-builder.md) | `pm-package-builder`, `pm-curation`, `pm-locale`: the curation tool over a folder, its database, scan, pages, song editing and translations |
| [`ios.md`](architecture/ios.md) | The iPad app and Pocket on the iPhone: `pm-machine-ios`, `pm-pocket-ios`, the Xcode shell, the container's folders, the bundled font, the build and what the screen needed |
| [`android.md`](architecture/android.md) | The Android apps' native side: `pm-machine-android`, `pm-pocket-android`, SDL shared, the NDK build and its `readelf` checks, `androidctx` and the `ndk-context` pin, logcat, the folders SDL names |
| [`from-karaokemachine.md`](architecture/from-karaokemachine.md) | What was copied from KaraokeMachine, what changed since, and what could be shared |
| [`releases.md`](architecture/releases.md) | The release carriers (setup programs, `.pkg`, `.deb`, tarball, portable copies), their scripts and `release.yml`; `pm-register`, the file associations |

## The crates

```text
crates/song/pm-song             MIDI into a timeline; parts
crates/song/pm-suitability      the suitability score                    -> pm-song
crates/song/pm-pkg              .pmpkg packages, the catalog, specs      -> pm-song, pm-suitability
crates/song/pm-curation         the Builder's database, scan, words      -> pm-pkg, pm-locale
crates/platform/pm-locale       locales, Fluent catalogs, askama |t
crates/platform/pm-register     per-user file associations (--register)
crates/platform/pm-osopen       a file or URL handed to the system's opener (km-osopen)
crates/platform/pm-androidlog   tracing to logcat, for the Android apps (km-androidlog)
crates/playback/pm-audio        sequencer, player, cpal output           -> pm-song
crates/playback/pm-ui           widgets, pictures, text, with SDL3
crates/playback/pm-staff        musical staves, clefs, note clusters     -> pm-ui
crates/playback/pm-display      the screen and the browser, with SDL3    -> pm-song, pm-staff, pm-ui
crates/playback/pm-midi         MIDI out and in, with midir (`midi`)     -> pm-audio
crates/playback/pm-bank         the bundled GM bank, GeneralUser GS
crates/machine/pm-api           the app's HTTP API (axum)                 -> pm-pkg
crates/machine/pm-machine-core  what the two apps share: settings, bank,  -> pm-audio, pm-display, pm-pkg,
                                audio, MIDI, the song list, words, the      pm-bank, pm-locale, pm-midi
                                window, the device run
crates/machine/pianomachine     the app                                  -> pm-machine-core, all of the above
crates/machine/pm-pocket        PianoMachine Pocket                      -> pm-machine-core, pm-display
crates/machine/pm-pack          the command line over specs              -> pm-pkg
crates/machine/pm-machine-ios   the iOS app's static library            -> pianomachine, pm-machine-core
crates/machine/pm-pocket-ios    Pocket's iPhone static library          -> pm-pocket, pm-machine-core
crates/machine/pm-machine-android  the Android app's library (cdylib)    -> pianomachine, pm-machine-core
crates/machine/pm-pocket-android   Pocket's Android library (cdylib)      -> pm-pocket, pm-machine-core
tools/cmd/pm-package-builder    the Package Builder                      -> pm-curation, pm-audio, pm-bank, pm-api
```

**Song crates know nothing of sound or screens**, so parsing, parts and packages are tested without
a device. **Playback crates know nothing of packages**: they take a `Song` and its `Parts`, from a
package or a loose file alike. Only the machine crates join them: `pm-machine-core` holds what
any app over them needs (settings, the bank, audio, MIDI, opening songs, the song list, the
words, the window, the run on a device), `pianomachine` adds the full app's screens and loop, and
`pm-pocket` PianoMachine Pocket's.

The layout follows KaraokeMachine's (`crates/song`, `crates/playback`, `crates/machine`), and code
taken from it is copied into the `pm-*` crates, not shared; see
[Code from KaraokeMachine is copied](decisions/foundations.md#code-from-karaokemachine-is-copied-not-shared).
New pieces with a KaraokeMachine counterpart go further and take its crate split, folders and
names, so they can later be shared; see
[The code mirrors KaraokeMachine's](decisions/repository.md#the-code-mirrors-karaokemachines).

## Threads

- **The UI thread** owns the window, reads events, loads songs and packages, and draws. It never
  waits on the audio thread.
- **The audio thread** is `cpal`'s callback. It runs the player, which sequences the song into the
  synthesizer and fills buffers. **Nothing it reaches allocates, locks or does I/O**: songs and
  synthesizers are built on the UI thread and handed over through a lock-free queue, and the ones
  replaced come back on another queue to be dropped on the UI thread. See
  [`audio.md`](architecture/audio.md).

They share a few atomics: the position, whether it is playing, which song the position belongs to,
and the mutes.

- **The MIDI thread** (`midi` feature) owns the MIDI ports. It drains a lock-free queue the audio
  thread fills while the song goes to MIDI and sends each message when it falls due, and looks at
  the port lists every second. An input's callback runs on `midir`'s own thread. See
  [`midi.md`](architecture/midi.md).
- **The API threads** (`pm-api`) serve HTTP on the loopback address. A song sent there is prepared
  on one of them and handed to the UI thread on a channel it reads once a frame; nothing there
  waits on the UI thread. See [`api.md`](architecture/api.md).

## Context

PianoMachine is the second app in KaraokeMachine's shape, and much of its design is borrowed from it:
the container, the SoundFont synthesizer and its fork of `rustysynth`, SDL3 built from source, the
workspace layout. Where it differs, it is because a practice screen is not a karaoke screen: the
player sits at the window with a keyboard and a mouse, and needs to take over parts of the song.
