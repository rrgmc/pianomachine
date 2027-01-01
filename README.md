<h1>
  <img src="icon/pianomachine-256.png" width="48" align="absmiddle"
       alt="The PianoMachine icon: an amber note falling onto an amber key of a small keyboard">
  PianoMachine
</h1>

Learn to play songs from MIDI and KAR files, on any instrument.

Notes fall toward an on-screen keyboard in time with the music. Pick the parts you play yourself;
the rest of the song plays along as your accompaniment.

Despite its name, it is not only for piano. Guitar and ukulele players get chord shapes on their
strings, melody and bass players a staff or falling notes, drummers a track for each drum, and
singers the lyrics.

It is made for two uses: practicing alone, and [rehearsing with a band](#with-a-band).

On a phone, or in a small window, it lays itself out for the small screen: the whole song in one
lane, or your parts in up to three, with a menu that folds away.

![A song with two lanes, lyrics and the Parts panel](docs/images/song.png)

## Features

- **Falling notes**, each labeled with its name and colored by pitch, by part or by octave.
- **Parts you take over**: put parts on up to six lanes, lettered A to F, arranged in boxes side by
  side or stacked, such as a right and a left hand, and turn on I play on yours to carry it yourself
  while the rest sounds. Solo or hide a lane, solo or mute any part, and save a setup as a view.
- **Notes on a staff**: any lane of notes can scroll across a musical staff instead of a keyboard,
  in treble, bass or grand clef, with note values, key signature and bar lines.
- **Chords to play**: a lane can show the chords instead of the notes, from the song's chord chart
  or found in its parts, as little keyboard diagrams or as frets on a guitar's or ukulele's strings.
- **All parts at once**, as a grid: a box per part, each with its own keyboard.
- **Practice aids**: slow down or speed up, loop a passage, transpose, metronome and count-in.
- **Lyrics**, karaoke style, with chords over them when the file has them.
- **Drums** in tracks of their own, with pads to mute or solo each drum.
- **MIDI out and in**: play through a synthesizer or keyboard, and see the keys you press.
- **Sound out of the box** with a bundled General MIDI bank; a better one is a download
  away.
- **Song packages** (`.pmpkg`), with parts chosen by a curator, and the **PM Package Builder** to
  make them. Any loose MIDI or KAR file plays too.
- **English and Brazilian Portuguese.**
- **On computers, tablets, phones and TVs**, laid out for each screen: on a phone it turns either
  way with up to three lanes, and on a television or the home network any browser can set up songs,
  lanes and practice options from its own page.

![All parts as a grid: the piano, the bass, the strings, the flute and the drums, each in a box of its own named after it, the drums' hits falling onto their pads](docs/images/all-parts-grid.png)

*Every part at once: a box per part, each with its own keyboard.*

![A lane of chords: each chord falls as a little keyboard of its keys, beside the tune](docs/images/chords.png)

*A lane of chords: each chord falls as a little keyboard of its keys, beside the tune.*

![The same chords on a guitar: frets on the strings, falling onto a chord box](docs/images/guitar.png)

*The same chords on a guitar: frets on the strings, falling onto a chord box.*

![The melody and strings on a grand staff, with note values and a play line, over the bass on falling keys](docs/images/staff.png)

*Notes on a grand staff with real note values, over the bass on falling keys.*

![Three lanes arranged in boxes — melody, strings and drums — with the Lanes panel open at the right](docs/images/lanes.png)

*Three lanes arranged in boxes — melody, strings and drums — with the Lanes panel.*

![Practicing at 75% speed with a loop, the metronome and the row of drum pads](docs/images/practice.png)

*Practicing at 75% speed, with a loop, the metronome and the drum pads.*

![The song list](docs/images/song-list.png)

*The song list.*

![PianoMachine in a phone-sized window: the tune in one lane over the bass in another](docs/images/pocket.png)

*On a phone's screen: the tune in one lane over the bass in another.*

## With a band

One screen can serve the whole band, and the song fills in for whoever is missing.

![A band's rehearsal on one screen: the lyrics for the singer, a staff for the keys, chord shapes for the guitar, falling notes for the bass, and the drums on their own tracks](docs/images/band.png)

*A lane for each player. The drummer is away, so PianoMachine plays the drums.*

![A chord sheet of Jingle Bells: the words on one page with the chords over them, the line being sung highlighted in the middle](docs/images/sheet.png)

*Or one chord sheet for everyone: it rolls up with the song, and marks the line and the chord.*

- **A lane for each player**, up to six at once: chord shapes for the guitar, a staff or falling
  notes for the bass, the keys and the winds, a track for each drum, and the lyrics for the singer.
- **A chord sheet**, like the paper one: the words with the chords over them, from the song's chart
  or found in its parts. It says how far to trust the chords it found.
- **The missing parts keep playing**: turn on **I play** for the parts the band plays, and
  PianoMachine plays the others. When the bass player is away, turn theirs off and the bass sounds.
- **Work on the hard passage together**: loop it, slow it down, and start together on a count-in.
- **Change the key** to suit the singer: the notes and the chord lanes follow.
- **Save each lineup as a view**, and run the song from a phone while the notes stay on the large
  screen.

The guide shows [how to set up a rehearsal](docs/GUIDE.md#rehearsing-with-a-band).

## Installing

Download the file for your platform from the
[release page](https://github.com/rrgmc/pianomachine/releases). Each computer's has PianoMachine,
the PM Package Builder and `pm-pack`; the iOS and Android files have the app alone, for tablets and
phones alike.

| Platform | File |
|---|---|
| Windows | `pianomachine-setup-<version>-windows-x86_64.exe` (installer, no administrator needed) or `pianomachine-portable-<version>-windows-x86_64.zip` |
| macOS | `pianomachine-setup-<version>-macos-<arch>.pkg` |
| Debian, Ubuntu | `pianomachine_<version>-1_amd64.deb` (or `_arm64`): `sudo apt install ./pianomachine_<version>-1_amd64.deb` |
| The song library, on Debian, Ubuntu | `pianomachine-library_<version>-1_amd64.deb` (or `_arm64`), for a computer that keeps the home's songs; its service starts with `sudo systemctl enable --now pm-library` |
| Other Linux | `pianomachine-<version>-x86_64-unknown-linux-gnu.tar.gz` (run `./install.sh`) or `pianomachine-portable-<version>-linux-x86_64.tar.gz` (or `aarch64`) |
| iPad, iPhone | `pianomachine-<version>-ios-unsigned.ipa`: sign it with your own Apple ID, using a sideloading tool on a computer, to install it |
| Android tablet, phone or TV | `pianomachine-<version>-android.apk`, Android 10 or later: open it on the device, and allow installing apps from the browser or file manager when asked |

Double-click a `.pmpkg` package to add it to PianoMachine. The portable copies and the tarball
register no file types: run `pianomachine --register` and `pm-package-builder --register` for that.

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

`pianomachine --help` lists the command-line options. **The [user guide](docs/GUIDE.md) covers
everything**: parts, lanes and views, drums, practicing, rehearsing with a band, lyrics and chords,
MIDI, packages and the Package Builder, phones and small windows, and every key.

## Related apps

- [KaraokeMachine](https://github.com/rrgmc/karaokemachine): a karaoke machine for the television,
  with any phone on the network as its remote.
- [TickTapDrum](https://github.com/rrgmc/ticktapdrum): make drum beats by tapping boxes in a grid,
  with no music knowledge needed.

### Sample music packs

- [karaokemachine.cc/pianomachine](https://karaokemachine.cc/pianomachine)

## Documents

- [The website](https://rrgmc.github.io/pianomachine/), in English and Brazilian Portuguese.
- [`docs/GUIDE.md`](docs/GUIDE.md): the user guide.
- [`BUILDING.md`](BUILDING.md): building, running from source, and packaging.
- [`CHANGELOG.md`](CHANGELOG.md): what changed in each release.
- [`docs/PRIVACY.md`](docs/PRIVACY.md): the privacy policy of the iPhone, iPad and Android app.
- [`docs/decisions/`](docs/decisions/README.md), [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md),
  [`docs/plans/`](docs/plans/README.md): why it is the way it is, how it is built, and what comes
  next.

[![PianoMachine - Listed on Claude AI Directory](https://www.claudeai.directory/badge/pianomachine)](https://www.claudeai.directory/launches/pianomachine)

## Credits

Written in Rust with SDL3, following [KaraokeMachine](https://github.com/rrgmc/karaokemachine).
The bundled SoundFont is [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) 2.0.3 by
S. Christian Collins, under
[its own license](crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt). The iPad app carries
the [DejaVu Sans](https://dejavu-fonts.github.io/) font, under its own license. The Colombo GM GS2
SoundFont it can download is not part of PianoMachine; its file claims CC-BY-SA 4.0. The screenshots
show public-domain songs. PianoMachine is MIT-licensed.

## Author

Rangel Reale <realerangel@gmail.com>
