# PianoMachine

Learn to play songs from MIDI and KAR files, on any instrument.

Notes fall toward an on-screen keyboard in time with the music. Pick the parts you play yourself;
the rest of the song plays along as your accompaniment.

**PianoMachine Pocket** comes with it: a simpler app for picking a song and playing along at once,
the whole song in one lane or your parts in one lane or two, made for a phone's screen.

![A song with two lanes, lyrics and the Parts panel](docs/images/song.png)

## Features

- **Falling notes**, each labeled with its name and colored by pitch, by part or by octave.
- **Parts you take over**: put parts on up to six side-by-side lanes, lettered A to F, such as a
  right and a left hand, and turn on I play on yours to carry it yourself while the rest sounds.
  Solo or hide a lane, solo or mute any part, and save a setup as a view.
- **Chords to play**: a lane can show the chords instead of the notes, from the song's chord chart
  or found in its parts, as little keyboard diagrams or as frets on a guitar's or ukulele's strings.
- **All parts at once**, as a grid: a box per kind of instrument, each with its own keyboard.
- **Practice aids**: slow down or speed up, loop a passage, transpose, metronome and count-in.
- **Lyrics**, karaoke style, with chords over them when the file has them.
- **Drums** in tracks of their own, with pads to mute or solo each drum.
- **MIDI out and in**: play through a synthesizer or keyboard, and see the keys you press.
- **Sound out of the box** with a bundled General MIDI bank; a better one downloads on first start.
- **Song packages** (`.pmpkg`), with parts chosen by a curator, and the **PM Package Builder** to
  make them. Any loose MIDI or KAR file plays too.
- **English and Brazilian Portuguese.**
- **PianoMachine Pocket**, the simpler app: the song list, the whole song in one lane, and up to
  three lanes of the parts you choose, with the same practice aids and MIDI, in a phone-sized window.

![All parts as a grid: keys, bass, strings, winds and drums, each in its own box, the drums' hits falling onto their pads](docs/images/all-parts-grid.png)

*Every part at once: a box per kind of instrument, each with its own keyboard.*

![A lane of chords: each chord falls as a little keyboard of its keys, beside the tune](docs/images/chords.png)

*A lane of chords: each chord falls as a little keyboard of its keys, beside the tune.*

![The same chords on a guitar: frets on the strings, falling onto a chord box](docs/images/guitar.png)

*The same chords on a guitar: frets on the strings, falling onto a chord box.*

![Practicing at 75% speed with a loop, the metronome and the row of drum pads](docs/images/practice.png)

*Practicing at 75% speed, with a loop, the metronome and the drum pads.*

![The song list](docs/images/song-list.png)

*The song list.*

![PianoMachine Pocket in a phone-sized window: the tune in one lane over the bass in another](docs/images/pocket.png)

*PianoMachine Pocket: the tune in one lane over the bass in another, on a phone's screen.*

## Installing

Download the file for your platform from the
[release page](https://github.com/rrgmc/pianomachine/releases). Each has PianoMachine,
PianoMachine Pocket, the PM Package Builder and `pm-pack`; the iPad's and the Android tablet's have
the app alone, and the iPhone's and the Android phone's PianoMachine Pocket alone.

| Platform | File |
|---|---|
| Windows | `pianomachine-setup-<version>-windows-x86_64.exe` (installer, no administrator needed) or `pianomachine-portable-<version>-windows-x86_64.zip` |
| macOS | `pianomachine-setup-<version>-macos-<arch>.pkg` |
| Debian, Ubuntu | `pianomachine_<version>-1_amd64.deb` (or `_arm64`): `sudo apt install ./pianomachine_<version>-1_amd64.deb` |
| Other Linux | `pianomachine-<version>-x86_64-unknown-linux-gnu.tar.gz` (run `./install.sh`) or `pianomachine-portable-<version>-linux-x86_64.tar.gz` (or `aarch64`) |
| iPad | `pianomachine-<version>-ios-unsigned.ipa`: sign it with your own Apple ID, using a sideloading tool on a computer, to install it |
| iPhone | `pianomachine-pocket-<version>-ios-unsigned.ipa`, PianoMachine Pocket ("PM Pocket" on the home screen): sign it with your own Apple ID, using a sideloading tool on a computer, to install it |
| Android tablet | `pianomachine-<version>-android.apk`, Android 10 or later: open it on the tablet, and allow installing apps from the browser or file manager when asked |
| Android phone | `pianomachine-pocket-<version>-android.apk`, PianoMachine Pocket ("PM Pocket" in the app drawer), the same way |

Double-click a `.pmpkg` package to add it to PianoMachine. The portable copies and the tarball
register no file types: run `pianomachine --register` and `pm-package-builder --register` for that.

PianoMachine Pocket is in every desktop file: a component of its own in the Windows and macOS
installers (ticked unless you leave it out), `pianomachine-pocket` in the `.deb`, the tarball and
the portable copies. On Linux, `pianomachine-pocket --register` puts a portable copy in your menus;
the tarball's `./install.sh` does it for you.

## Using it

Start PianoMachine and pick a song from the list, or drop a MIDI or KAR file on the window:

```sh
pianomachine song.kar
```

| Key | Does |
|---|---|
| **Space** | Play or pause |
| **Left** / **Right** | Back or forward five seconds |
| **Tab** | The Parts panel |
| **1**–**9** | Play a part yourself |
| **-** / **=** | Slower, faster |
| **A** / **B** | Loop start, loop end |
| **H** | Every key, on the screen |
| **Shift+Esc** | Back to the song list |
| **Esc** | Close the panel at the right |

`pianomachine --help` lists the command-line options. PianoMachine Pocket is
`pianomachine-pocket`, or **PianoMachine Pocket** in your menus. **The [user guide](docs/GUIDE.md) covers
everything**: parts, lanes and views, drums, practicing, lyrics and chords, MIDI, packages
and the Package Builder, PianoMachine Pocket, and every key.

## Related apps

- [KaraokeMachine](https://github.com/rrgmc/karaokemachine): a karaoke machine for the television,
  with any phone on the network as its remote.
- [TickTapDrum](https://github.com/rrgmc/ticktapdrum): make drum beats by tapping boxes in a grid,
  with no music knowledge needed.

## Documents

- [The website](https://rrgmc.github.io/pianomachine/), in English and Brazilian Portuguese.
- [`docs/GUIDE.md`](docs/GUIDE.md): the user guide.
- [`BUILDING.md`](BUILDING.md): building, running from source, and packaging.
- [`CHANGELOG.md`](CHANGELOG.md): what changed in each release.
- [`docs/decisions/`](docs/decisions/README.md), [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md),
  [`docs/plans/`](docs/plans/README.md): why it is the way it is, how it is built, and what comes
  next.

## Credits

Written in Rust with SDL3, following [KaraokeMachine](https://github.com/rrgmc/karaokemachine).
The bundled SoundFont is [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) 2.0.3 by
S. Christian Collins, under
[its own license](crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt). The iPad app carries
the [DejaVu Sans](https://dejavu-fonts.github.io/) font, under its own license. The Colombo GM GS2
SoundFont it downloads is not part of PianoMachine; its file claims CC-BY-SA 4.0. The screenshots
show public-domain songs. PianoMachine is MIT-licensed.
