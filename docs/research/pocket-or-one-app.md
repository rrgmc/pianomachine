# Pocket or one app: what Pocket still does that the full app does not

> A research note: findings, not commitments. See [`README.md`](README.md).

> **Decided** (2026-12-12): [one app, laid out for the screen it is on](../decisions/foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode),
> one listing on each store, and [every song opening as it was
> left](../decisions/parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name) with views kept for
> setups by name. A plan built it, by 2026-12-12: see [the compact layout](../architecture/app.md#the-compact-layout).

Whether [PianoMachine Pocket](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along)
still brings something of its own now that [its lanes follow the full
app's](../decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape),
or whether the full app, with fewer lanes on a small screen, would cover the same ground. It was
asked once the three phases of the lanes work were merged (2026-12-12).

Each point says whether it was **read** in this repository's code or notes, or **inferred**.
Nothing was built for this note. Pocket and the full app were drawn headless (`--screenshot`) while
the lanes were built, at phone and desktop sizes; neither was used by touch on a phone for it.

## The answer, short

- **Pocket no longer has a feature of its own.** Since the lanes work, what it does differently is
  a smaller setting of the same pieces: a phone's shape of screen, a cap of three lanes, shapes
  without dragging, a song's lanes remembered without naming them. *(Read, below.)*
- **What two apps cost is the wiring, done twice.** Every change to how the lanes are played had to
  be wired into both apps' input handling, and phase 3 of the lanes was mostly that. *(Read.)*
- **One app with a compact mode, chosen by the screen, would cover Pocket**, and could still be
  published under Pocket's name on the phones' stores. It reverses [a second app, not a mode of
  the full one](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along),
  whose reason (one interface) no longer separates the two. *(Inferred.)*
- **What decides it is a product question**: whether a beginner should meet a different, smaller
  app, rather than the same app made smaller. The code argues for one app; only that question
  argues for two.

## What the two apps share now

*(Read, in the code as of the lanes work's phase 3.)*

- **The lanes**: Pocket's are `pm_machine_core::lanes::Lanes`, the full app's own model, built
  with `Lanes::with_max(parts, 3)` (`pm-pocket/src/lanes.rs`, `MAX_LANES`). Parts on lanes A to C
  or none, I play, Solo and Hide, lanes of notes, chords or lyrics.
- **The Lanes panel**: Pocket's Lanes dialog is `pm-display`'s Lanes panel laid out as a sheet,
  `LanesLayout::sheet` beside the panel's `LanesLayout::new`, both over one private `Host`
  (`pm-display/src/lanes.rs`). Its lists are the same `ListPopup`.
- **The Stage**: both draw lettered lanes in a layout's boxes (`Shown::layout`); Pocket draws its
  layout `turned()` in portrait.
- **Everything under the screens**: the song list, playback, the bank, MIDI, the words, the
  settings code, Recent and Favorites, all in `pm-machine-core` and `pm-display`, as [the first
  decision](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along)
  asked.

## What Pocket still does differently

*(Read.)*

| | Pocket | The full app |
|---|---|---|
| Screens | the song list, All parts, the Stage | the same, with side panels |
| Controls | a folding menu at the left; dialogs lie over the notes | a title row of five panels (Lanes, Parts, Practice, View, Settings) beside the Stage |
| Orientation | portrait and landscape | landscape only on Android; on iOS the iPad only |
| Lanes | up to three, A to C | up to six, A to F |
| Where they stand | a shape from a list, turned with the phone | a layout dragged, docked and swapped (Arrange), dividers, shapes |
| All parts | one lane, the pads under it | one lane, or a grid of a box per kind of instrument |
| A song's setup | remembered on the device, unnamed (`pocket-lanes/<song id>.json`) | named views, exported and shared |
| The Parts screen | none (a part's own Solo and Mute through the keys) | a panel of its own |
| Settings | `pocket-settings.json` | `settings.json` |
| On the stores | "PM Pocket", its own app on the iPhone and Android phones | the iPad, and Android tablets |

Every row is a **limit or a layout** of something the full app has, not a thing it lacks. The one
that is more than a setting is orientation: the full app does not turn to portrait. *(Inferred from
the table.)*

## What two apps cost

*(Read, counted on master after the lanes work.)*

- **Code**: `pm-pocket` is 5,681 lines of Rust, the full app's crate (`pianomachine`) 12,602, the
  shared `pm-machine-core` 14,670. Each has its own iOS and Android library (`pm-pocket-ios`,
  `pm-pocket-android` beside `pm-machine-ios`, `pm-machine-android`), small shells of about 110 to
  140 lines each.
- **Input wired twice**: the same `LanesHit` is answered by the full app's `lanes_click` (126
  lines) and by Pocket's `lanes_hit` (93 lines), which mirrors it. A new lane control means adding
  it to both, and keeping both in step; phase 3 of the lanes work was mostly this rewiring, and
  phases 1 and 2 had to keep Pocket compiling on an old lane model meanwhile (`LaneType::Parts`,
  `Role`, an inferred-lanes path in the screen) until it caught up.
- **Words**: 17 catalog keys in `pm-machine-core` are Pocket's alone (`pocket-*`), in every locale.
- **Documents**: the guide's Pocket section (with its keys, command line, iPhone and Android), a
  dozen decisions in `interface.md`, `display.md` and `foundations.md` about Pocket alone, and
  Pocket's architecture notes.
- **Shipping**: two applications on each phone platform, two store listings, two icons, two
  settings files that both apps on one computer keep apart.

## What one app would need

*(Inferred: nothing of this was built.)*

- **A compact mode chosen by the screen**, not by the person: a window or a device short or narrow
  enough (a phone, or a phone-sized window) lays the app out as Pocket does today: the folding menu
  instead of the title row, every panel as a sheet over the notes (the `Host::Sheet` that Pocket's
  Lanes dialog already uses, extended to the other panels), three lanes, shapes without Arrange or
  dividers, and the grid of All parts off. A wider screen shows everything, as now.
- **Portrait in the full app**, on phones at least; the layout already turns in Pocket.
- **One way to keep a song's setup.** Views and `pocket-lanes/` would become one: either views
  saved without a name by default (the last setup of each song, as Pocket's file is), or Pocket's
  per-song file kept as the compact mode's own. This is the one real design question of a merge.
- **One settings file.** Two existed because two apps can be open at once on one computer and each
  writes its whole file; one app removes that reason. The compact mode's choices (lyrics position,
  window) would be keys of the one file.
- **The name**: one app can still ship as "PM Pocket" on the phone stores, as a build flavor of the
  same code with the compact mode always on, if the store presence is worth keeping.

## Against one app

*(Inferred.)*

- **A beginner meets the full app's words and settings**, even if laid out small: the Parts panel,
  views, the View panel's many switches. Pocket's promise is that the rest is left out, not hidden.
- **Its reason in 2026-12-06 was one interface**: [one layout for the mouse and for
  touch](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch) turned down a simple
  mode inside the full app. A compact mode is a second layout of the full app, which that decision
  refused; Pocket is a second layout too, in a second app. The two choices now differ in where the
  second layout lives, not in whether there is one.
- **The move is large**: the full app's input handling would gain the compact layout's paths, and
  Pocket's settings and remembered lanes would need a migration.

## If it goes ahead

A decision in `foundations.md` replacing the one above, then a plan: the compact mode first in the
full app beside Pocket (checked on a phone-sized window, as Pocket was), then the phone builds
switched to it, then `pm-pocket` removed with its settings and remembered lanes read once into the
full app's. Until then, nothing here is decided.
