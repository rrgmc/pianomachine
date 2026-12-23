# Libraries that draw staff notation, or work it out from MIDI

> A research note: findings, not commitments. See [`README.md`](README.md).

Which libraries, in Rust or not, could draw a staff for PianoMachine, and whether one should
replace or join its own crate, `pm-staff`. Studied 2026-12-23 from each project's repository, source
and documentation. Only `staveloom-core`'s calculation was run ([the
trial](#the-calculation-alone-staveloom-core-against-ours)); **no library's drawing was**, so no
drawing quality was judged.

**Verified** means read in the project's own source or pages, or in this repository; **inferred** is
reasoning about what it would mean here. The tables are verified unless a cell says otherwise.

## What a library has to fit

PianoMachine already draws a staff with `pm-staff`: about 2,800 lines, over `sm-ui`'s shapes, with
no music font ([how it is built](../architecture/display.md)). A library is measured against:

1. **Drawing through SDL3.** It should hand over positioned shapes and glyphs (a *display list*) or
   let the app supply the drawing calls. SVG text needs a second library to turn it into pixels.
2. **Notes placed by time.** The staff scrolls at a constant speed, so a note stands where its
   moment is ([the decision](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)).
   Engraving instead gives short notes more room than their length and widens bars to fit.
3. **MIDI in.** The app opens MIDI files; most libraries want a written score (MusicXML, MEI).
4. **An MIT app on every platform**, iOS and Android included, with Rust code linked statically.

## Rust

All are recent; none is widely used. "First" is the first release on crates.io.

| Library | License | First, latest | Output | MIDI in | Notes |
|---|---|---|---|---|---|
| [`cecilia-engrave`](https://github.com/kjmcnamara1/cecilia) | MIT or Apache-2.0 | 2026-11-12, 0.51.0 | **Display list**: lines, rectangles, paths, glyphs, text, with hit areas per beat; also SVG, PNG, PDF | Yes, in `cecilia-formats`: one voice, 32nd and triplet grid | Bravura bundled; one endless horizontal system as a mode; one track per call; calls itself alpha |
| [`dolce-layout-staff`](https://github.com/lodebar2026/dolce) | MIT (`dolce-model`: MIT and Apache-2.0) | 2026-11-26, 0.9.1 | **Scene tree**: paths, lines, text, music glyphs; also SVG | Yes, in `dolce-model`: sixteenths or triplets chosen per beat, voices per bar | Most starred of the Rust ones (144); made for numbered notation (jianpu) as well; code comments and docs in Chinese |
| [`acorde`](https://github.com/kent-tokyo/acorde) | MIT or Apache-2.0 | 2026-07-26, 3.4.0 | Logical layout without coordinates (`acorde-layout`), or SVG (`acorde-render-svg`) | Yes: sixteenth or 32nd grid, up to four voices, ties, rests | Releases very often (over 80 versions in five months) |
| [`staveloom-core`](https://github.com/amoriya/staveloom) | MIT or Apache-2.0 | 2026-09-10, 0.1.4 | SVG | Yes, **the most complete**: finds the grid, detects a human performance, up to six voices, splits the hands, estimates the key | Its *Elastic* spacing follows duration to the power 0.6, not time |
| [`stand-engraver`](https://github.com/splch/stand) | Apache-2.0 | 2026-12-21, 0.6.1 | SVG, and each bar's rectangle | No, MusicXML only | Two small dependencies, its own font; two days old |
| [`rastrum-core`](https://github.com/fenneltheloon/rastrum) | Apache-2.0 | 2026-12-18, 0.1.0 | SVG per system | No, its own text language | Built for Typst documents |
| [`verovio-rust`](https://github.com/larsbrubaker/verovio-rust) | LGPL-3.0 | not on crates.io | Draws through the author's `agg-gui` | No, a MusicXML subset | A port of Verovio in progress |
| [`lilytub`](https://github.com/ad-si/LilyTub) | GPL-3.0 | 2026-11-28, 0.1.17 | PDF, PostScript, SVG, MIDI | No, LilyPond files | A port of LilyPond; says its SVG is byte-identical on LilyPond's own tests |
| [`verovio`](https://github.com/ro-ag/verovio-rs), [`verovioxide`](https://github.com/music-comp/verovioxide) | LGPL-3.0; Apache-2.0 over LGPL-3.0 | 2026-06-01, 0.3.6; 2026-01-31, 0.3.0 | SVG, PNG (and PDF in `verovio`) | No | Two bindings to Verovio; both compile its C++. `verovioxide` last released 2026-02 |

Pieces rather than engravers: [`smufl`](https://github.com/peterstuart/smufl) (MIT) reads the
metadata of a music font, such as where a stem meets a head;
[`musicxml`](https://github.com/hedgetechllc/musicxml) (MIT) reads and writes MusicXML.

## C and C++

| Library | License | Latest | Drawing | MIDI in | Notes |
|---|---|---|---|---|---|
| [Verovio](https://github.com/rism-digital/verovio) | LGPL-3.0 | 6.5.0, 2026-12 | SVG; inside, an abstract `DeviceContext` whose drawing calls a subclass supplies | No (MIDI is an output) | The most mature that can be embedded. Reads MEI, MusicXML, Humdrum, ABC. The Rust bindings give SVG, not `DeviceContext`. Its spacing is a power of the duration, which the option `--spacing-non-linear 1` makes proportional before notes are moved apart |
| [Guido engine](https://github.com/grame-cncm/guidolib) | MPL-2.0 | 1.7.7, 2023-11; last commit 2025-12 | **An abstract `VGDevice`** the app supplies, a documented interface | Not stated | Linux, macOS, Windows, iOS, Android; its own text format |
| [Lomse](https://github.com/lenmus/lomse) | MIT | last commit 2024-10 | **An abstract `Drawer`**, or a bitmap, or SVG | Not stated | Made to follow playback with a cursor; reads MusicXML; no change in two years |
| [LilyPond](https://lilypond.org) | GPL-3.0 | 2.26.0, 2026-04 | PDF, SVG and others, as a program | Through `midi2ly`, which its manual does not recommend for played-in files | The one with real [proportional notation](https://lilypond.org/doc/v2.24/Documentation/notation/proportional-notation) |
| [MuseScore](https://github.com/musescore/MuseScore) | GPL-3.0 | 4.7.8, 2026-12 | An application, not a library | Yes; [version 3's import panel](https://musescore.org/en/handbook/3/midi-import) is the best list of what such an import needs | Version 4's manual says the panel is not implemented |

## JavaScript, and its ports

These need a JavaScript engine in the app, except alphaTab's ports. None reads MIDI, by what its
README lists.

| Library | License | Latest | Output | Notes |
|---|---|---|---|---|
| [VexFlow](https://github.com/vexflow/vexflow) | MIT | 5.12.0, 2026-12 | SVG, canvas, or an abstract `RenderContext` | A drawing API without file formats; good code to read for layout rules |
| [OpenSheetMusicDisplay](https://github.com/opensheetmusicdisplay/opensheetmusicdisplay) | BSD-3-Clause | 3.0.0, 2026-11 | SVG, PNG | MusicXML over VexFlow; can draw one horizontal line |
| [alphaTab](https://github.com/CoderLine/alphaTab) | MPL-2.0 | 1.9.0, 2026-10 | SVG, canvas, Skia | Also .NET and Android; Guitar Pro and MusicXML; a horizontal layout. Its README requires a visible "alphaTab.net" mark on longer scores |
| [abcjs](https://github.com/paulrosen/abcjs) | MIT | 6.7.3, 2026-11 | SVG | ABC notation |

## What it means here

1. **Keep `pm-staff` for the staff that scrolls** (inferred). Only LilyPond documents placing notes
   by time, and Verovio's options come near it. What a library is good at, spacing, is what this
   staff must override; what would be left is drawing symbols, which `pm-staff` already does.
2. **To improve its symbols, take a music font rather than an engraver** (inferred): Bravura (SIL
   Open Font License) with its metadata read through `smufl`. `cecilia-engrave` shows a way that
   avoids SDL3_ttf: it reads the glyphs' outlines with `ttf-parser` and draws them as paths.
3. **For a page of real sheet music, try `cecilia-engrave` first** (inferred): it is Rust, its
   license fits, and its display list maps onto SDL3. Its risks are its age (six weeks), one author,
   an unstable interface, and a simple MIDI import. `dolce-layout-staff` is the second to try.
4. **Verovio is the safe choice for quality, at a higher price** (inferred): a C++ build on every
   platform, a wrapper of our own for `DeviceContext` or an SVG renderer, MusicXML to be written
   first, and the LGPL's terms for static linking to be settled, above all on the App Store.
5. **LilyPond, LilyTub and MuseScore are out as linked code** (inferred): their GPL would extend to
   the whole app.
6. **Drawing is still not the hard part.** Turning a played-in file into a written score is
   ([why](staff-view.md#why-full-sheet-music-is-hard)), and the trial below shows it.
7. **Keep our own calculation, and give it triplets** (inferred from the trial below).

## The calculation alone: `staveloom-core` against ours

A library could work out the notation (note values, ties, rests, voices, beams) and leave the drawing
to `pm-staff`. `staveloom-core` 0.1.4 allows it: `midi_parser::builder::build` takes notes, tempos
and time signatures and returns a score as data. Tried 2026-12-23 against the rules of
[`staff_roll.rs`](../../crates/playback/pm-display/src/staff_roll.rs) (`written_end`, `rests`),
copied into a program outside the repository.

**The test**: ten short phrases, and the melodic tracks of the 18 public-domain demo songs, whose
written values are known. Each was tried as written, with every note let go a 24th of a beat early,
and as if played: starts off by 8 ms (light) or 18 ms (loose) in standard deviation, lengths varied
at random, five times each, at 100 beats a minute.

Notes given the right value, ties added up:

| Music | Timing | Ours | `staveloom-core` | Ours, with triplets |
|---|---|---|---|---|
| 18 demo songs | as written | 100% | 100% | 100% |
| | let go early | 100% | 72% | not run |
| | played, light | 96% | 81% | 96% |
| | played, loose | 89% | 64% | 89% |
| Triplets | as written | 25% | 100% | 100% |
| | let go early | 25% | 25% | not run |
| | played, light | 25% | 23% | 100% |
| | played, loose | 22% | 14% | 89% |
| Two voices | played, light | 99% | 91% | 99% |
| Piano, both hands, a held bass note | as written | 80% | 100% | 80% |
| | played, light | 78% | 74% | 78% |

- **It writes what was played, not what was meant** (verified). A note let go early becomes a shorter
  note and a rest: the demo songs, which have no silences, got 1,828 rests for 2,151 notes. With our
  rule for legato and early releases applied to the notes first, it reached 97% of them, and 98%
  and 85% played light and loose: about as good as ours.
- **It finds triplets only in exact files** (verified). It takes one grid for the whole part from the
  greatest common divisor of the times, and falls back to sixteenths when they are uneven.
- **It loses notes** (verified). In a file of several tracks it takes the first for a tempo track and
  drops its notes. One of the real songs tried lost 398 of its 769 notes so.
- **The published crate does not compile** with the current `zip` 2.x, which its version range
  allows. The trial used a copy changed to `zip` 9.10.1; pinning `zip` 2.2.3 gave the same results.
- **On 80 real songs** (no known values, so no score) it wrote 1.3 symbols a note and 89 to 123
  rests for each 100 notes, where ours wrote 37 to 42 rests. The two agreed on about 55% of the values.
- **Speed is no obstacle**: about 17 ms a song, the file read included.

**What it does better**: ties over bar lines, voices that overlap, and triplets in exact files. The
trial also shows two faults of ours:

1. **No triplets**, a gap already [decided](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)
   on the ground that they are rare. The last column adds a check of each beat, as `dolce-model`'s
   importer does: when the starts inside it fit thirds clearly better than quarters, its notes take
   triplet values. It cost 2 points on loosely played dotted rhythms, and nothing elsewhere.
2. **A held note is cut to the next start** when it sounds up to twice as long as the gap: a whole
   note in the bass under a note on beat four is written as a dotted half.

**So** (inferred): the library is not worth depending on for this. The per-beat triplet check is
worth adding to our own calculation, and the rule for held notes worth narrowing, both measured on
real songs first. `dolce-model`, `acorde-io` and `cecilia-formats` were read, not run. For files
played without a click, only [PM2S](https://github.com/cheriell/PM2S) (Python, MIT) finds the beat,
with a neural network; [`partitura`](https://github.com/CPJKU/partitura) (Python, Apache-2.0) and
[music21](https://github.com/cuthbertLab/music21) (Python, BSD-3-Clause) are references for voices,
spelling, ties and beams, since [measured](staff-notation-algorithms.md): none is worth porting.

## Not checked

- Drawing quality, memory and build size of any of them.
- Whether any builds for iOS or Android, except where its own pages say so.
- Whether Guido or Lomse can place notes by time, or read MIDI: the pages read do not say.
- The LGPL question for an App Store build.
- Commercial engines.
