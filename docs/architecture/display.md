# Display: the screen and the browser

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`pm-display` draws with SDL3's 2D renderer into a `WindowCanvas`. SDL3 is built from source and
linked statically (`build-from-source-static`); its CMake build needs
`CMAKE_POLICY_VERSION_MINIMUM=3.5`, which `Taskfile.yml` sets.

## The falling-notes screen

`Screen` draws one frame: octave guides, the notes of the parts played, the line notes reach, the
keyboard, the parts list and the text.

- `Screen::for_song(song, parts)` fits the keyboard to `Song::shown_key_range` (the melodic key range
  without stray keys; a key outside the range has no `span` and is not drawn) and makes a view
  per part. `with_text` sizes the title line to the font and the control strip to its small
  size.
- `Screen::draw(canvas, text, shown, now_us, overlay)` takes the song (`Shown`: song, parts, which
  are played) and the text (`Overlay`: title, status, messages, keys sheet, parts list).
- Notes from `now` to `now + lookahead` (3 s) are drawn. They are grouped by part and each group is
  drawn by its part's view. **With no part played, the part in focus is drawn** (below); notes
  in no part are drawn through the view for unassigned notes when they are drawn at all.
- **The part in focus** (`Shown::focus`) works as the hide switch applied for the
  frame: `Screen::focus_hidden` marks every part but the one in focus and those on the second roll,
  and the notes in no part (the slot past the parts), and `draw` and `pad_hit` draw with that in
  place of `Shown::hidden`, so watch mode, the keyboard fit, auto-fit and the drum strip all follow
  it without code of their own. `for_song` bins each part's notes into 96 stretches of the song
  (`activity`) for the parts list's timeline column, drawn when `Overlay::timeline` gives the
  moment; a click on the column or a name is `PanelHit::Name`, which brings the part into focus.
  Every layer of notes is drawn with `Look::Dim`: a part's notes fall in one color, played or not.
- Keys a note is sounding on are lit in its color (`Lit`).
- **Keys held on a MIDI instrument** (`Shown::held`, one bit per key, from the `midi` feature's
  input) are marked over whatever color the key has: a thick outline just inside the key and a
  bar across it above its name, near black on a light fill and near white on a dark one (`held_mark`), so
  the mark reads on white and black keys and over every pitch color, and a key both lit by a note
  and held shows the two. Keys outside the keyboard's range are not drawn. `Shown::held_drums`,
  the keys held on the drum channels (10, or as the instrument's own GS SysEx makes them), marks the drum strip's pads the same way, by
  `DrumLane::of_key`; with no strip shown they mark nothing.
- **The player's transpose** (`Shown::transpose`) moves melodic notes onto the keys they sound
  on before they reach the views, and `Screen::for_song(song, parts, transpose)` fits the keyboard
  to the transposed range; the app makes the screen again when the transpose changes.
- The loop's A and B (`Shown::loop_marks`) are lines across the falling area as they come.
- **The second piano roll** (`Shown::second`, by part number): `for_song` records each part's
  lowest and highest melodic key, transposed, within `Song::shown_key_range` so stray keys
  stretch neither roll (`part_keys`, the notes in no part last), so the
  layout costs nothing per frame. `roll_ranges` unites them for the parts drawn on each roll
  (those played on it; when it watches, `roll_watches`, those not hidden; failing both, all of
  its parts, so a second roll exists only by `Shown::second`): with
  a part on each, both are `KeyRange::fitting` (C to C, at least an octave); otherwise the one
  roll is `KeyRange::around` them. A frame without `Shown` keeps the whole song's range. The
  `roll_fit` example of `pm-song` (`task roll-fit`) measured this against resizing as the song
  plays: over 8,000 songs, fitting a single played part makes the keys about 1.8 times as wide,
  with no change while it plays, where the best resizing added only about 0.1 more.
  **Auto-fit** (`Shown::auto_fit`) takes each roll's keys at the frame's time from `Sections`
  (`sections.rs`): a dynamic programme over half-second steps, each needing the keys of the notes
  in view during it (`part_notes`, kept by `for_song` beside `part_keys`), that splits the song into
  sections of at least `MIN_SECTION_US` minimizing white keys shown over time plus a fixed cost per
  change; once a stretch needs the roll's whole range, every longer one does too, so a running
  minimum ends the inner loop. `roll_parts` names the parts each roll covers for both this and
  `roll_ranges`; `fitted_at` keeps the sections in a `RefCell` keyed by the parts played,
  hidden and on the second roll, so they are made once per choice. Between sections the keys
  glide: `Sections::glide_at` gives the two ranges and an eased progress over `GLIDE_US`, `draw`
  lays the rolls out at both ends and `Keyboard::blend` interpolates each roll's origin and
  white-key width over the union of the two ranges, cutting key spans at the interpolated edges
  (the only clip, since every note and key is drawn through `span`). `draw_fit_change` draws
  `Sections::change_within` the lookahead as a falling line. `drum_strip` still sizes the
  lanes from `roll_ranges`. `lay_out_rolls` gives both one white-key width, the second right
  of the first past `ROLL_GAP`, centered together when capped. Each roll has its own `Frame` and
  its own `Lit`, since the two keyboards share key numbers; `draw_notes` sends a part's notes to
  the second frame when it is on it, and the drum pads take lit lanes from both. A roll with no
  part played on it watches (`roll_watches`): `draw_notes` draws its parts' notes dimmed in their
  own views (the `watched` lists, under the played notes), and `shows_drums` shows the strip when
  a watching roll holds drums. Only with a second roll laid out (`on_second_roll`) does a 2nd box
  count, since otherwise every note falls on the first.
- **Lyrics** (`Shown::lyrics`, a `LyricsView`: the font) are drawn by the `lyrics` module in a row
  of their own between the control strip's row and the falling area. `Screen::with_lyrics` (and
  `set_lyrics`, when `L` toggles them) keeps the row, `lyrics::row_height` high, when the song has
  lyrics and a font is given; `Screen::top` counts it, so the notes, the parts list and every hit
  test move down with it.

## Lyrics

`lyrics::visible(song, now)` decides, with no SDL, which lines are on the screen: the current line
(`Song::lyric_line_at`, unless it is more than 6 s away) and the next, each on side `index % 2`
(left or right), as KaraokeMachine's alternating rows; and how far the wipe has gone, as syllables
sung and the fraction of the next. `lyrics::arrange` places them in the row, also with no SDL: a
line that fits half the row is centered in its half, a longer one is centered alone and the line
waiting is left out. `draw_lyrics` fills the row, draws the waiting line dim, and the current line
twice: in the pending color, then in amber clipped (`set_clip_rect`) to the width of what is sung,
measured in the font syllable by syllable so the wipe stays on the words. The font is a second
`Text` the app loads at 1.6 times the size.

## Part views

`PartView` draws one part's notes for a `Frame` (keyboard, top, hit line, now, lookahead) in a
`Look` (bright or dim), and lights keys. An instrument view implements the trait and is chosen per
part by `Screen::for_song`:

- `PianoRoll`: notes fall in the key's column. It skips drum notes (`Note::drums`).
- `DrumLanes`, for a part with any drum note (and for notes in no part): drum notes
  fall in the lane of their `DrumLane` (`DrumLane::of_key` groups the General MIDI drum keys:
  hi-hat, snare, kick, toms, cymbals, other), in `DrumLane::color` whatever the scheme, each
  hit lighter or darker by its `HitLevel` (`HitLevel::fill`), with a white line at its top or
  bottom (`level_line`) when the hit is tall enough for one; its melodic notes, if any, go to the piano roll.

**The drum strip** (`DrumStrip`, in `Frame::drums`) is laid out by the screen for each frame: left
of the keyboard, which `Keyboard::within` lays out in the rest of the width, and only when the frame
draws drums (a part with drums played, or watch mode or `Shown::drums_always` in a song with
drums; `Screen::shows_drums`). When no melodic note is drawn (`Screen::draws_melody`), the strip
is `detailed`: a lane per `DrumSound` (13) across the whole width, and `draw` lays out no keyboard
(a zero-width one keeps `Frame` whole) and skips auto-fit. The strip's lanes are numbered by slot
(`slot_of_key`, `slot_lane`, `slot_x`), and `Lit::lanes` is by slot; muting stays by `DrumLane`, so
a finer pad mutes its whole drum. With `drums_always` and parts played, `draw_notes` gathers the drum
notes of the parts not played into guide lists, drawn first with `Look::Dim` through `DrumLanes`
whatever the part's view. Its lanes are as wide
as the widest label needs in the small font, at most 35% of the window between them, and narrower,
down to `MIN_LANE`, when the white keys of both rolls would get less than `COMFORT_WHITE` each. Under the hit
line each lane has a pad with its name, a stripe of its color and a picture of its drum (`pictures`,
shapes from TickTapDrum's drum pictures drawn as triangles with `render_geometry`, no image files).
`Lit` holds the lit keys and the
lit pads (`Lit::lanes`); indexing it by key number reaches the keys. Notes are fetched from 150 ms
before `now` (`DrumLanes::FLASH_US`), so a drum hit shorter than a frame still lights its pad; the
piano roll skips notes that have ended.

## The keyboard, colors and names

- `keyboard`: `KeyRange` (the piano's 88 keys, or a range around a song's keys) and `Keyboard`,
  which lays white and black keys across a width with no drawing, so it is tested on its own.
  `note_name` names a key's pitch class.
- `color`: a fixed color per pitch class, and `text_on` to pick a readable label color on it.
  `Scheme` is the color scheme (`PitchClass`, `Part`);
  `Coloring { scheme, part }` gives a note's color from its key; the screen
  hands each part's view a `Paint` (the `Look` and the `Coloring`), and `Shown::scheme` says
  which scheme a frame uses.
- Keys and notes are labeled with `draw_label`: on one line at text scale 2 or 1 where it fits
  (`label_fit`), else its characters stacked, else not at all. `Frame::names` (from
  `Shown::note_names`) turns the falling notes' names off, and `Frame::repeated_names` (from
  `Shown::repeated_names`) off names only the first of a run of one key: the `PianoRoll` asks
  `first_of_runs`, chord by chord, giving it `label_fit` so a run's name moves to its first note
  with room. A keyboard C gets its octave above its letter from `draw_octave`, which places the
  digit from the same `label_fit` the letter used and leaves the letter alone. `view::WHITE_FOR_NAMES` is the white
  key's width at which a sharp fits across a black-key note on one line, which the drum strip
  leaves the keys while names are shown.

## The parts list

A column of its own at the right, under the control strip and the lyrics, in the font's small
size: `Screen::roll_room` gives the rolls and the drum strip the width left of it (all of it when
the list is hidden), and `pad_hit` lays the pads out in the same room. A heading, then a line per
part: its key, a Play box, a Mute box, a Solo box, a 2nd box (`pictures::check_box`, rounded,
checked in the switch's color when on, crossed for a hidden part's Mute), its light and its name.
With `Overlay::parts_names_only` the box columns are left out, so the list is narrower and the
rolls get the rest. The heading line holds only the boxes' labels and "Part": Reset and By channel
are in the control strip, so the name column is only as wide as the longest name. The timeline
column is 6% of the window, from 60 to 120 px (`Screen::timeline_w`). The light's column is there
only while `PartLine::sounding` is `Some` (the lights on); the light is a `pictures::disc`, lit in
`PartLine::color` or green, dimmed while the part is silent (muted, or another part soloed).
`PartLine::color` is set by the app in the colors by part (`color::part_color`), and the name is
drawn in it. The columns are measured in the font, so the
layout needs the `Text`; the list is at most 45% of the window wide, and longer names are cut at its
edge. **Hits are worked out from the same layout that draws it** (`Screen::panel_hit`, given the
`Text`), so a click on the key, the light, the name or the Play box is `PanelHit::Play`, one on the
Mute box `PanelHit::Mute`, one on the Solo box `PanelHit::Solo`, one on the 2nd box
`PanelHit::Second`, and one on the Play heading `PanelHit::PlayAll`. Mouse positions come in window points and the screen lays out in pixels; the app
converts.

The list ends above the keyboard: `Screen::part_rows(text, height, parts)` says how many parts fit,
and a longer list shows that many from `Overlay::parts_first` (clamped so the last page is full), with
"Part (3-12 of 20)" as its heading. The app owns the scroll and the cursor
(`Overlay::parts_cursor`, drawn as a highlighted line) and uses `part_rows` to keep the cursor in
view; `panel_hit` counts lines from the first part in view.

## The control strip

A row under the title, in the font's small size, given by `Overlay::controls` (`Controls`:
the speed, transpose, loop, metronome, count-in, lyrics, color scheme, position and length); `None`
hides it but keeps its row (`Screen::controls_row`), so `top`, the falling area's top, never moves.
The `controls` module lays it out with no drawing (`controls::layout`): groups of buttons from the
left (speed − value +, transpose − value +, A B "No loop", Metronome Count-in, Lyrics, then Pitch
Part, one per `Scheme::ALL`, then Reset and, for a packaged song (`Controls::by_channel`), By
channel), as many as leave 120 px for the seek bar, which takes the rest. Switches that are on, and the scheme in use, are drawn lit.
**Hits come from the same layout** (`Screen::control_hit`, a `ControlHit` per button, or
`ControlHit::Seek(us)` on the bar); `Screen::seek_at(x)` gives the bar's position at any `x`,
clamped to its ends, for a drag that leaves it.

## The list to pick from

`Overlay::choices` (`ChoiceList`: a heading, the lines, the selected line, the current one and a
hint) draws a box over the middle of the falling area, on top of everything, for the MIDI ports.
`ChoiceLayout` lays it out with no drawing: as wide as its longest line (at most 80% of the
window), as many lines as fit, scrolled to keep the selected line in view, so the app keeps only
which line is selected. `Screen::choice_hit` gives `ChoiceHit::Item(line)`, `Inside` (the heading
or the hint) or `Outside`.

**Spots in the status line**: `Overlay::status_spots` are byte ranges of the status a click picks
out; `Screen::status_hit` measures them in the font where the right-aligned status is drawn and
says which was clicked.

## The keys sheet

`Overlay::help` (`HelpSheet`: a title, `HelpSection`s of `(keys, words)`, and the page shown) is
drawn over the screen below the title, in the font's full size. The `help` module lays it out with
no drawing (`HelpLayout`), so a click is found from the layout that draws it: one column is as
wide as the widest keys plus the widest words, as many columns as the width holds (at most four),
and as many rows as the height holds. Sections flow down the columns; a section starts a new
column unless its heading and three of its keys fit, and one carried on into the next column has
its heading repeated there, marked "(more)". What does not fit goes on further pages. The panel
takes the most columns and rows of any page, so it keeps its size as the pages turn.
`Screen::help_pages` says how many pages a frame size gives, for the app to turn them round, and
`Screen::help_hit` whether a click is on the sheet. While the strip is hidden, a song's screen
draws `KEYS_HINT` ("H: keys") in its empty row, so the key is always on the screen. The app fills the sheet (`keys_sheet`), with
the MIDI section only with the `midi` feature, and `--keys PAGE` draws it in a screenshot.

## Text

`Text` draws in a real font with SDL3_ttf, found by `Text::system`: `PM_FONT`, then Segoe UI, Arial
or Tahoma on Windows, Helvetica or Arial on macOS, DejaVu Sans or Noto Sans on Linux. The font is
loaded twice, at the size asked and at 0.7 of it as `Text::small`, which the control strip and
the parts list use; with no font, the small size is the debug font at scale 1. Each string is
rendered to a texture when drawn; nothing is cached yet. A string the font cannot render is drawn in
the debug font instead, and with no font at all every string is.

Behind each face stand up to four system fonts for other scripts (`FALLBACK_CANDIDATES`, from
KaraokeMachine's `km-display`): MS Gothic or Yu Gothic, Malgun Gothic, Microsoft YaHei and
Leelawadee UI on Windows; Hiragino, Arial Unicode or Apple SD Gothic Neo on macOS; Noto Sans CJK on
Linux. `pick_fallbacks` takes a file only for a script none taken before it draws. Each is opened at
the face's size and attached with SDL3_ttf's `TTF_AddFallbackFont` before the face draws anything
(its glyph cache would keep a missing-glyph box otherwise); SDL3_ttf then draws and measures each
character in the first face that has it. The call has no safe wrapper in `sdl3` 0.18.4, so it is
the crate's one `unsafe` block, under `#[expect(unsafe_code)]`; `Text::fallbacks` owns the faces,
and SDL3_ttf takes a face out of every fallback list when it is closed. A whole `--screenshot` run
with all four attached takes 0.3 s.

SDL3_ttf's vendored HarfBuzz and plutosvg are turned off (`sdl3-ttf-sys` features
`no-sdlttf-harfbuzz`, `no-sdlttf-plutosvg`), as in KaraokeMachine: on MSVC they compile against the
debug C runtime and break the link. Complex-script shaping and SVG glyphs are not needed.

## The song browser

`browser` only lays out and draws; the app owns the state.

- `BrowserLayout::new(width, height, line_h)`: the title, the search line, the list rows and the
  footer, as arithmetic, so `row_at(y)` maps a click to a row and is tested without a window.
- `draw_browser(canvas, text, layout, view)`: `BrowserView` gives the query, the rows in view
  (`BrowserRow`: title, and artist and package dimmed), the selected row, the footer and any
  messages, drawn over the bottom of the list. A row with a `problem` (a song found unplayable) is
  drawn dimmed and marked "Unplayable", followed by the reason when it is selected.
