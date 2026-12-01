# Packages

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## PianoMachine has its own package format

**Songs come in `.pmpkg` packages: KaraokeMachine's container with its own extension and its own
manifest schema** (2026-11-30). The container is copied, not shared, so the two products can change
apart. Like `.kmpkg` it is not a zip, so a file manager does not open a package as a folder and
invite renaming a song or deleting the manifest.

Each song carries its title, artist, language, suitability with its breakdown, and its parts with
their selectors. The schema version is recorded in every package, starting at 1. The app reads
every schema it supports and refuses a newer one ("needs a newer PianoMachine (schema N)"); new
optional fields do not raise it.

## A song can declare its lyrics' encoding

**A song's entry may name the encoding its lyrics are written in, `lyrics_encoding`, and it wins
over detection** (2026-11-30), as KaraokeMachine's `lyric_encoding` does: a curator fixes garbled
words once, for everyone who plays the package. The label is the WHATWG one (`windows-1251`,
`Shift_JIS`); a label that names nothing is a problem in the manifest, since playback falls back to
detection on it and the words would stay garbled with nobody told. It is an optional field, so the
schema stays 1. The Package Builder has a field for it in the song editor.

**Without one, detection only ever changes the script** (2026-11-30). Text that is not UTF-8 is
read by KaraokeMachine's detector, `chardetng`, and its guess is taken only when it decodes to
letters mostly outside the Latin alphabet: Cyrillic, Greek, Hebrew, Arabic, Thai, Japanese,
Chinese, Korean. Anything else is Windows-1252, as before. Over 20,000 files of a real corpus,
taking every guess read 223 Portuguese files as Central European (`você` as `vocę`) and broke
Spanish `¡`, against two Chinese files it read right; with the rule, those two are all that
changed. `chardetng`'s Latin guesses are therefore never taken for a file that names no language;
the next rule reads such a file's letters instead.

**A loose Central European, Turkish or Baltic file is read by its letters** (2026-12-01). A file
with no package, so no language and no declared encoding, whose text Windows-1252 reads as no
Western language writes it (Polish `ł` as `³`, `ż` as `¿`; Czech `ě` as `ì`; Turkish `ş` as `þ`),
is read in Windows-1250, -1254 or -1257 when that reads it as one language's letters, nearly
without fault, and Windows-1252 errs clearly more. One language, not a family: Portuguese in
Windows-1250 is a letter each of Romanian, Hungarian, Polish and Slovak, and so are Vietnamese in
its VNI font encoding and Russian read as Windows-1250, which a family-wide check took for Central
European in about 1,400 files of the corpus. The margin over Windows-1252 is what keeps Western
text out: Spanish without `ñ` reads as plausible Czech, but cleanly in Windows-1252 too. Over the
whole corpus, 620,829 files, 29 changed (12 songs, with duplicates): Polish 6, Czech 2, Turkish 2
and Lithuanian 2, as windows-1250, -1254 and -1257; every one reads right, and no Western file
changed. Hungarian is not found (its `ő` and `ű` are Windows-1252's `õ` and `û`, which Portuguese
and French write), nor Estonian, nor a file with fewer than 8 such letters; those still need the
song's `language` or `lyrics_encoding` in a package.

**A song's `language` lets its own legacy encoding be guessed** (2026-12-01), as KaraokeMachine
hints its detector with the language a file names. A package song whose language is Polish, Czech,
Slovak, Hungarian, Croatian, Slovene, Bosnian or Romanian (Central European), Turkish, or
Lithuanian, Latvian or Estonian (Baltic), and which declares no `lyrics_encoding`, is detected with
that country as the hint, and a guess in that language's encodings stands. A song in another
language keeps Windows-1252 for Latin text, and a loose file, which names none, is read by its
letters as above; the hint also reads short files and Hungarian, which the letters do not. The
language is a field the curator fills in anyway, so this costs
them nothing. Only the language's own encodings are taken, so a wrong tag can at worst misread a
Latin song's accents as that language's letters, which `lyrics_encoding` corrects.

**Korean files written a syllable to an event are read as EUC-KR** (2026-11-30). `chardetng`
takes their two-byte syllables between spaces for Windows-1251, so over 120,000 files Korean came
out as Cyrillic nonsense in 548 of them (KaraokeMachine reads them so too). A file whose high bytes
are, but for one in fifty, EUC-KR pairs, and which decodes to Hangul, is read as Korean; the same
holds for Shift-JIS decoding to kana. Over those 120,000 files, 576 Korean, 6 Chinese, 2 Japanese
and 2 Russian files now read in their own script, and no Latin-script file changed.

## A package holds many songs

**One package is a collection, such as a songbook; a single song is a package of one**
(2026-11-30), as in KaraokeMachine.

## A song's MIDI file ships unchanged

**The MIDI file in a package is the source file, byte for byte; corrections (a program, a volume, a
transposition) are metadata applied at play time**, as KaraokeMachine's fixes (2026-11-30). A song
can always be traced to its source by its content hash.

Schema 1 has `fixes` and `default_transpose`. **Fixes are applied when a song is loaded**
(milestone 4, 2026-11-30): KaraokeMachine's four kinds, in its JSON, with a kind this build does not
know kept in the manifest and skipped. **`default_transpose` moves every melodic note when the
song loads**, after its parts are worked out, so selectors keep naming the file's own keys.

## The catalog is held in memory

**At startup the app reads every package's manifest into memory and searches there; there is no
database** (2026-11-30). Curated collections are hundreds of songs, not KaraokeMachine's hundreds of
thousands. Packages are read in place, and a song's MIDI file is read from its package when it is
played. SQLite can come later if catalogs grow.

## Where packages are found

**Packages are read from the `packages` folder of the app's data folder, from folders given with
`--packages`, and from the `PM_PACKAGES` path list** (2026-11-30). The data folder is
`%APPDATA%\PianoMachine` on Windows, `~/Library/Application Support/PianoMachine` on macOS and
`~/.local/share/pianomachine` on Linux; its `packages` folder is created on first start. The default
works out of the box; the overrides make test packages easy to point at.

## pm-pack is the command line over specs

**A `pm-pack` command builds packages from a JSON spec: each song's MIDI file, its metadata and its
parts** (2026-11-30). `pm-pack spec` writes one with the Builder's suggested parts, a person edits
the parts, and `pm-pack build` builds it, scoring each song's suitability. Real packages can be made
from the corpus before the Package Builder existed, and the Builder reuses the same writer.
**`pm-pack` stays once the Builder exists** (2026-11-30), as the command line for scripts and
batch builds over the same specs.

**The spec lives in `pm-pkg`, with `pm-pack` a thin command line over it** (2026-11-30), so the
Builder app reads, writes, scores and builds the same specs. A curator's rating is given in the
spec as the song's `suitability.rating` and kept when the song is scored; `pm-pack score` prints
each song's score with its breakdown and warnings before a build.
