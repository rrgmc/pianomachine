# Display: the screen and the browser

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`pm-display` draws with SDL3's 2D renderer into a `WindowCanvas`. SDL3 is built from source and
linked statically (`build-from-source-static`); its CMake build needs
`CMAKE_POLICY_VERSION_MINIMUM=3.5`, which `Taskfile.yml` sets.

## Widgets and the scale

The widgets are **`pm-ui`**, a crate kept apart from the app
([the decision](../decisions/display.md#the-widgets-are-a-crate-of-their-own-kept-apart-as-a-library)):
it knows no song, part or language. `pm-display`'s `ui` module is the app's side of it: the app's
pictures, the `Layer`, `Kind` and `Widget` types with them, and the theme's colors of the app's own
meanings. The screens below name widgets through `crate::ui` as before.

`pm-ui`'s `widget` module holds the widgets the redesigned screens are built from
([the layout](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch)). **Sizes are in points**: `Scale` turns them into pixels from
the window's display scale (`Window::display_scale`, the same factor the font is sized by), and
`Scale::touch`, set on iOS and Android, makes every target at least 44 points
(`Scale::TOUCH_TARGET`; 30 with a mouse). The app keeps one `Scale` and hands it to every frame
(`Overlay::scale`, `BrowserView::scale`). A television's is a touch screen's at its own factor,
not the display's (`pm_machine_core::tv::scale`: the window as 1,280 × 720 points); `sm-ui`'s
`Scale::tv` and its larger targets are not used, as the screens ask `is_touch` for the tablet's
layout. **A television's highlight** is `pm_display::highlight`: `step` moves it with `sm-ui`'s
`Layer::move_focus` over a layer of the buttons the remote reaches, `rect_of` and `nearest` find
it again in each frame's layout, and `draw` rings it in the theme's `focus` color, heavier for a
seek bar taken (see [the Android notes](android.md#on-a-television)).

Widgets are laid out into a `Layer<H, P>` with no drawing: each a rectangle, a `Kind` (a
fill, an outline, a label, a picture, a button, a switch, a dot, bars or a color picker's field
and hue bar) and what a click on it means, `H` being the screen's own hit type and `P` its
pictures. The layer draws itself and answers `Layer::hit`, the topmost
widget there that takes clicks, so hits come from the layout that draws them, as everywhere in
the app. Helpers lay out the widgets made of pieces: `Layer::choice` (one of several on a
track, each as wide as its words, the rest shared out; one option can take the accent),
`Layer::stepper` (minus, value, plus), `Layer::switch`, and `SidePanel` (a panel at the
right of an area, beside it or `over` it with a shadow, with a header and a body;
`SidePanel::fit` ends one `over` the area under what it holds, a `card` with its bottom-left
corner rounded, so a panel lays out its rows first and its frame after). Button
`Style`s are the title row's plain buttons, chips, minis, the bottom bar's round buttons, the
accent's primary button and the choice's segments.

**Pictures are drawn as lines and fills on a 24-unit grid** (`pm_ui::Grid`), lines 2 units wide,
as the mockup's icons: no image files and no glyphs the font may lack. A picture is any type that
is a `Picture`: it draws itself into the `Shapes`, and holds `pm-ui`'s own `Glyph`s (`From<Glyph>`)
for the minus, plus and pin `pm-ui`'s own widgets put on buttons. `pm_ui::Glyph` names 32 shapes by
what they show (`ChevronLeft`, `Gear`, `Headphones`); `pm_display::ui::Glyph` names the app's 40
pictures by what they mean (`Back`, `Settings`, `Solo`), maps each to its shape (`Glyph::shape`)
and draws the seven that are only the app's (`Parts`, `Lanes`, `Stage`, `Timelines`, `Above`,
`Menu`, `Check`) itself.

`Shapes` gathers the triangles of rounded rectangles, outlines, lines and discs and draws them in
one `render_geometry` call. Labels are cut short with an ellipsis (`fit`). `pm_ui::theme` is the
one set of colors, constants: the stage, the panel, a raised fill, lines, ink, dim ink and the
amber accent; `pm_display::ui::theme` adds the app's (`SHOWN`, `ALONE`, `OFF`, `CONNECTED`).
`pm_display::ui::THEME` is `sm-ui`'s dark theme with a lighter `chosen`, since the dark one's sits
too close to the raised track under it. A button that is on or off (a panel's, a table's, the
favorite star) is `Style::PlainAccent`, amber ink and border while on: `Style::Plain`'s on is only the raised
fill, which hardly shows on the panel and is the same as its hover. The
list to pick from and the keys sheet are drawn in it too. `pm_ui::color` is the arithmetic on
colors (HSV, tint and shade, WCAG contrast, `behind_text`); `pm_display::color` adds the notes'
schemes and the parts' colors and re-exports it.

**Text** is `pm_ui::Text`, described under [Text](#text). The app's
`pm_display::text::system` passes `PM_FONT` as the preferred font and asks for the lyrics'
syllable divider to be drawn as a space where the font lacks it (`Text::stand_in`), and
`pm_display::text::said` words a `FontProblem`.

`cargo run -p pm-display --example widgets -- OUT.bmp [touch]` draws every widget into a picture,
at a desktop's sizes or a tablet's.

## The falling-notes screen

`Screen` draws one frame: octave guides, the notes of the parts played, the line notes reach, the
keyboard and the text.

- `Screen::for_song(song, parts)` fits the keyboard to `Song::shown_key_range` (the melodic key range
  without stray keys; a key outside the range has no `span` and is not drawn) and makes a view
  per part.
- `Screen::draw(canvas, text, shown, now_us, overlay, stage)` takes the song (`Shown`: song,
  parts, which are played) and what is drawn over it (`Overlay`: the keys sheet, the parts' pictures for the
  lanes, the lists to pick from), and draws into `stage`, the song frame's room between its bars,
  through an SDL viewport: everything the screen lays out, and every hit test it answers, is in
  the stage's own pixels, and the app subtracts the stage's origin first. `Screen::draw_over`
  draws the lists and the keys sheet after the frame, so they lie over it.
- Notes from `now` to `now + lookahead` (3 s) are drawn, and with the hit line (`Shown::hit_line`)
  those that have passed it and not yet reached the keys: `line_y` is `Screen::HIT_LINE_US`
  (250 ms) of fall above `hit_y`, the gap added below the lookahead so notes fall at the same
  speed. `Frame::y_of` maps now to `line_y` and the past below it, down to `hit_y`;
  `Frame::past_us` is the gap's time and `Frame::gone` a moment that has reached the keys. A key
  lights while its note sounds, from the line; without the line `line_y` is `hit_y` and all of
  this is what it was. A box of the all-parts grid (`Inside::Box`) keeps `line_y` at `hit_y`
  whatever the setting says, so the grid never spends its small height on the gap. They are grouped by part and each group is
  drawn by its part's view. **Only the parts played are drawn, and with none played nothing falls
  at all** (`sort_notes`): no lane shows a note, so the screen is its lanes' keyboards and
  nothing else. Notes in no part are drawn through the view for unassigned notes. A click on a part's row in the Parts
  panel, or on one of its notes (`lane_note_hit`), brings the part into focus (`Loaded::cursor`).
  Every layer of notes is drawn with `Look::Dim`: a part's notes fall in one color, played or not.
- Keys a note is sounding on are lit in its color (`Lit`).
- **A bent note** (`Note::bend`, with `Paint::bends` from the View panel's Show bends) keeps its
  box on the key struck. `bent_places` turns its `Bend::keys` into a `BentPlace` for each
  stretch on another key that lasts `BENT_KEY_LEAST_US` (40 ms) or more and falls in the frame:
  the box on that key (`span_rect`, as `note_rect` places a note's), and the arrow into it, from
  the middle of the key the pitch comes from (the key struck, or the stretch drawn before) to the
  middle of the box's lower edge, rising 0.6 of its width but from no lower than the note starts,
  left out where that moment is past the keys. After the notes of a pass, `draw_bent` draws each
  place whose key is in the pass as a note on that key (`note_colors`, its own color, lit while
  it sounds, darkened, named), then the arrow (`draw_arrow`: white on a line of the stage's color,
  mixed toward the stage as a faded part is); the boxes join the faded rectangles. While the note
  sounds, `light_bent_key` lights the key of the stretch it is in at `BENT_KEY_LIGHT` (0.55) from
  the key's own color (`WHITE_KEY`, `BLACK_KEY`) to its pitch color, unless another note lights
  it. With `Paint::bend_join` (Join bent notes), a place one key from the key struck is drawn
  instead by `joined_halves`: a box as tall as the place's and as wide as both keys' boxes, its
  struck half (wide at the bottom) in the struck note's fill and its bent half in the place's, a
  line along the cut and the place's edge around it, the name in the upper half of the bent key's
  column; it has no arrow. Where either key is black it is drawn in the black keys' pass
  (`joined_to`), so the narrower note's own box is not drawn over it. The other views (the staff, the chord lanes) draw notes as written.
- **Keys held on a MIDI instrument** (`Shown::held`, one bit per key, from the `midi` feature's
  input) are marked over whatever color the key has: a thick outline just inside the key and a
  bar across it above its name, near black on a light fill and near white on a dark one (`held_mark`), so
  the mark reads on white and black keys and over every pitch color, and a key both lit by a note
  and held shows the two. Keys outside the keyboard's range are not drawn. `Shown::held_drums`,
  the keys held on the drum channels (10, or as the instrument's own GS SysEx makes them), marks the drum pads the same way, by
  `DrumLane::of_key`; where no pads are drawn they mark nothing.
- **The keys wait mode waits for** (`Shown::awaited`, an `Awaited`: the wait lane by its letter's
  place, the keys awaited and those struck as `(melodic, drums)` bit sets, and a pulse from 0 to
  1) light the wait lane's keyboard and its drum pads, found among the boards drawn by the lane's
  own number (after the all-parts lane when it shows): a key awaited is its base color mixed toward
  the lane's `Letter::color` as far as the pulse goes (`Awaited::color`), a struck one the lane's
  color solid, over whatever the song lit there. `Awaited::also`, the keys a bent note awaited
  passes with besides its own, gets a thinner ring in half the mark's ink, unlit and steady
  (`Awaited::also_marked` leaves out keys awaited themselves); `Awaited::bent` keeps a held key
  bent to from glowing red as a wrong note. The app feeds it from one place
  (`App::awaited`); until the engine says which keys it waits at, it gives the lane alone, and
  nothing lights. With both hands, `Awaited::second` names the second wait lane and
  `Awaited::hands` each lane's keys; `Awaited::split` makes one `Awaited` a lane, each lit on its
  own board in its own color, with the other lane's keys in `others` so they are no wrong note.
- **The chords played** (`Shown::played_chords`, an `Option<PlayedChords>` with `left` and `right`
  names the app made) are drawn by the `played` module. When `Shown::input_keys` shows the input
  keyboard band across the foot of the screen, `draw_input_band` lights held keys in their
  pitch-class color (`input_lit`) and, when `played_chords` is `Some`, reserves flanking slots of
  `played::slot_width` on the left and right of the centered keyboard for `left` and `right`
  (`played::draw_in_slot`), suppressing the lane-level plates. Otherwise `played::draw` and
  `played::draw_right` draw them on plates above the left end of the first lane's keys and the
  right end of the last lane's keys. The app names both sides: `App::name_played_chord` splits
  `Midi::held` at `App::chord_split` (below for left, at-or-above for right) and gives each mask to
  `pm_song::name_held` each frame, keeping the strings so a frame allocates none. See
  [the decision](../decisions/display.md#the-chord-played-on-a-midi-instrument-can-be-named-above-the-keys).
- **The player's transpose** (`Shown::transpose`) moves melodic notes onto the keys they sound
  on before they reach the views, and `Screen::for_song(song, parts, transpose)` fits the keyboard
  to the transposed range; the app makes the screen again when the transpose changes.
- The loop's A and B (`Shown::loop_marks`) are lines across the falling area as they come.
- **The lanes** (`Shown::lanes` of them, and `Shown::lane`, each part's, from 0; read
  through `Place`, which clamps a lane past the last to the last and puts a part past the list,
  such as the notes in no part, on the first): `for_song` records each part's
  lowest and highest melodic key, transposed, within `Song::shown_key_range` so stray keys
  stretch no lane (`part_keys`, the notes in no part last), so the
  layout costs nothing per frame. `lane_parts` lists the parts drawn on each lane (its melodic
  parts played, and none at all while no part is played), and `lane_ranges` unites their keys: with one lane, `KeyRange::around` them; with more,
  each `KeyRange::fitting` (C to C, at least an octave), and `Screen::EMPTY_LANE` (middle C's
  octave) for a lane with no melodic part played, which `draw` shades and `draw_lane_number` labels with
  the rest. Every lane, even alone, gets a `LaneLabel` from `draw_lane_number`, with its name
  (`Overlay::lane_names`) or the name being typed (`Overlay::lane_naming`, drawn with a caret): a
  lettered lane's letter on its badge (`Chip::Letter`, `draw_badge`: a rounded square in
  `Letter::color`, the letter in `Letter::INK`, never bare text), or a numbered lane's number on a
  chip (`Chip::Words`), in its `Screen::lane_color` (the letter's for lanes 0 to 5, `LANE_COLORS`
  past them, for numbered lanes and the old cells), then its name in that color, cut short with an
  ellipsis by `fit_name` when the lane is too narrow, then `lane_icons`' kind pictures of the melodic parts played on it (by `PartLine::lane`, the overlay's lines being the parts by number), on a dark band, as many as the
  lane's width holds. Each label's rectangle is kept in `Screen::lane_labels` as it is drawn, as a
  lane's place depends on auto-fit's glide at that moment, for `lane_label_hit`. A player's lane
  (not All parts, and not while arranging) has a "⋯" button at its top right (`more_button`,
  `draw_more_button`: a translucent dark square with `Glyph::More`'s dots, as tall as the chip),
  the label stopping short of it; its spot, a little larger than drawn for a finger, is kept in
  `Screen::lane_more` for `lane_more_hit`, which the app checks before the label and opens the
  lane's menu from. While wait mode is on, a lettered lane that can wait has an hourglass right
  after its chip (`Overlay::lane_wait`, by lane number; `Glyph::Hourglass` on the same dark square,
  as tall as the chip, the label going on after it): in the lane's color on the wait lane, dim
  (`WAIT_DIM`) on the others, whose spots, a finger's margin larger, are kept in
  `Screen::lane_wait` for `lane_wait_hit`, a click there making that lane the wait lane. With
  wait mode off nothing is drawn and the label stands where it did. A lane too narrow for it beside the chip has none. The last chord named in
  the corner (`roll_chords::draw_last`) ends short of it: `draw_stage` gives each lane's `Frame` a
  `corner_clear`, the button's room (`more_button_room`) where it shows (`shows_more`), else 0. Likewise
  `draw_notes` keeps every melodic note box of a part in `Screen::note_spots`, with the part, pass
  by pass (`view::pass_boxes`) in the order drawn, so `lane_note_hit` takes the last one under the
  point, the note on top. `lane_note_hit_near` is the same with a slop in pixels for a finger:
  a note under the point first, else the nearest box within the slop, the later drawn breaking a
  tie. The app reads it when the finger comes down (`App::pressed_note`), since a tap lands only
  when the finger lifts, by which time the notes have fallen on. Which lanes there are is the app's to say
  (`Shown::lanes_on`, by `Letter::index` for the full app's lettered lanes; `Shown::lanes` is then
  `Letter::COUNT` and every per-lane list is by letter): `lanes_kept` keeps exactly those that
  exist and are not hidden, in letter order, a lane of chords or of the lyrics with no part on it
  included. With `lanes_on` `None`, as All parts passes it for a part family shown alone in one lane, it infers them as before
  (`lanes_occupied`: a part played on it, the lyrics alone, or a chart's lane while the song has a
  chart). With no lane at all one lane stands empty, and is not labeled. `lanes_kept` renumbers
  the parts' lanes over the ones kept, and everything after works on that `Shown`, while the labels and the Parts panel
  keep the lanes' own numbers. A row of lanes draws the ones it holds instead
  (`Shown::of_row`), empty ones included, the other rows' parts having been moved onto it. A frame without `Shown` keeps the whole song's range. The window's width never limits
  the lanes: their keys narrow to share it, and a lane whose white keys fall under `NARROW_WHITE`
  (12 pixels) draws a warning band under its number (`too_narrow`, `draw_too_narrow`). The
  `roll_fit` example of `pm-song` (`task roll-fit`) measured this against resizing as the song
  plays: over 8,000 songs, fitting a single played part makes the keys about 1.8 times as wide,
  with no change while it plays, where the best resizing added only about 0.1 more.
  **Auto-fit** (`Shown::auto_fit`) takes each lane's keys at the frame's time from `Sections`
  (`sections.rs`): a dynamic programme over half-second steps, each needing the keys of the notes
  in view during it (`part_notes`, kept by `for_song` beside `part_keys`), that splits the song into
  sections of at least `MIN_SECTION_US` minimizing white keys shown over time plus a fixed cost per
  change; once a stretch needs the lane's whole range, every longer one does too, so a running
  minimum ends the inner loop (only once the stretch has a note, as a step with none takes the
  `idle` keys: `EMPTY_LANE` beside other lanes, the lane's whole range alone). `lane_parts` names the parts each lane covers for both this and
  `lane_ranges`; `fitted_at` keeps the sections in a `RefCell` keyed by the parts played and
  hidden, their lanes and the number of lanes, so they are made once per choice. Between sections the keys
  glide: `Sections::glide_at` gives the two ranges and an eased progress over `GLIDE_US`, `draw`
  lays the lanes out at both ends and `Keyboard::blend` interpolates each lane's origin and
  white-key width over the union of the two ranges, cutting key spans at the interpolated edges
  (the only clip, since every note and key is drawn through `span`). `draw_fit_change` draws
  `Sections::change_within` the lookahead as a falling line. `lay_out_lanes` gives every lane
  of keys one white-key width,
  left to right `LANE_GAP` apart, centered together when capped. Each lane has its own `Frame`
  and its own `Lit`, since the keyboards share key numbers; `draw_notes` sends a part's notes to its
  lane's frame, and a lane of drums takes the lit tracks of its own pads (`Stage::strips`). Only parts played fall, on any lane: a part's lane only says where it
  falls once played. Until 2026-12-01 a lane with no part played on it watched, drawing its
  parts' notes dimmed (a `watched` list in `sort_notes`); until 2026-12-03 no part played anywhere
  put the whole screen in watch mode (`watches`, with `Shown::focus` and `Screen::focus_hidden`
  standing in for a hide switch, and `Shown::hidden` for the app to fill). All of that is gone: a
  part not played is never drawn, and nothing but the keyboards is left when none is played.
  `lanes_kept` drops the parts' own lanes, every one of them, while the every lane shows and
  no part is played, so it takes the whole width; `Place::count` is 0 then.
- **Lyrics** (`Shown::lyrics`, a `LyricsView`: the font, and whether chords are drawn) are drawn
  by the `lyrics` module in a row of their own at the top of the stage, over the falling area. `Screen::with_lyrics(font, chords)` (and `set_lyrics`, when `L` or the chords setting
  toggles them) keeps the row, `lyrics::row_height` high, when the song has lyrics and a font is
  given, with a line for chords on top when the app gives `Screen::set_lyrics` chords (it decides,
  from the source chosen and whether it has any marks); `Screen::top` counts it, so the notes and every hit
  test move down with it.
- **Chords on the lanes** (`Shown::roll_chords`, a `RollChords`: off, the chart, the chord part, detected, struck) are
  drawn by `Screen::draw_roll_chords` once the frames are laid out and after `draw_notes`, so they
  lie over the notes; never on a lane of drums. See [Chords on the lanes](#chords-on-the-lanes).
  **Beat lines** (`Shown::beat_lines`) are drawn before `draw_notes`, under the notes, by
  `roll_chords::draw_beats`, and across every lane of drums by
  `roll_chords::draw_beats_across`. **The last chord** (`Shown::last_chord`) is drawn by
  `roll_chords::draw` with the chords, in the lane's top-right corner (`last_passed` picks the
  last mark started at or before `now_us`, `draw_last` draws it on a plate); on a lane of
  chords, whose marks are cleared, `Screen::draw_chord_lanes` draws it from the lane's own
  `Voicing::last_passed`.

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

With chords, `lyrics::chords_over(song, marks, line, width)` places a line's marks, with no
SDL. The marks are the `LyricsView::chords` the app passes (`LyricChords`: the song's
`chord_marks`, or `Screen::part_chord_marks` of the chord part), so lyrics drawing never decides
where chords come from. Each mark from the line's start to its end goes over the letter sung when
it starts: inside its syllable, as far into the syllable's letters (leading spaces skipped) as its
start is into the syllable's time, measured in the font; a mark in the gap after a syllable goes
over the next; the mark still sounding at the line's
start at 0, unless a mark falls on the first syllable; and each pushed past the one before, a
space after. `draw_lyrics` draws them in the lyrics font's `small()` above the words, blue, dimmer
over the line waiting.

On a lane of their own, `draw_lyrics_lane` draws the same `visible` lines KaraokeMachine's way:
two rows one above the other, side `Left` on the first and `Right` on the second, a little above
the middle of the lane; each line centered and, when wider than the lane less its margins,
drawn smaller with `Text::draw_scaled` (`lyrics::fit`, with no SDL), its wipe and chords scaled
with it.

Drawn as a sheet (`LaneInstrument::Sheet`, which only a lane of lyrics offers;
`LyricsView::sheet`), the lane is `sheet.rs`'s. `sheet::arrange` lays the whole song out, with no
SDL: rows of words with their chords (`chords_over`, then up to `TAIL_MOST` chords after the last
word) and rows of chords alone, put one under the other by `flow`. A verse is a page of the file's
own when its pages hold three lines or more on average, else what follows a five-second rest. A
last syllable counts as sung for 1.5 s at most (`HELD_US`): files hold one through a turnaround,
whose chords would be crammed over it. The scale keeps `ROWS_IN_SIGHT` rows in the height, fewer or
more by `SheetSize::share` (`Chord sheet letters`, `DisplaySettings::sheet_size`), and 95
lines in 100 whole in the width; the rest are shrunk alone.

`Sheet::offset(now, height)` is a function of the song's time alone, so a seek needs no state:
`place` runs evenly from halfway between a row and the one before, as it starts, to halfway to the
next, so a row is at its middle halfway through its time, and `offset` puts that in the middle of
the lane, taking its mean over two seconds either side, weighted to now, so that the pace does not
jump from line to line.

The font is `text::even`'s, a monospace one of the system's, loaded at 2.8 times the text, times
the size's share, when a sheet is first drawn at that size (`App::sheet_text`), and drawn smaller to
fit.

`Screen::sheet_chords` makes the chords once for a look (`SheetLook`: source, capo and triads only) and a
chord part, and the layout is kept until its size, font or chords change. The screen is made for
one song and one transposition, so neither is in the key.

## Chords on the lanes

**The chord part** is one part whose detected chords stand for the song's where a lane's own do
not: `Screen::chord_part(chosen)` gives the part chosen (`Shown::chord_part`, kept per song by the
app and saved in its views as `PartSetting::chord_part`) or, with none, the part with the longest
`part_chords_us`, the first on a tie; `Screen::chord_parts` lists those that name any. It is
chosen from the Parts panel's Chord part list (`PartsList::ChordPart`); the View panel only offers
its chords over the lyrics while `PanelState::has_chord_part`. For each
part `Screen::for_song` keeps its spans as `ChordMark`s (`part_chord_marks`), the shape the chart
has, so the lyrics and `roll_chord_marks`' `RollChords::Part` take them as they take the chart's,
and `LaneType::ChordPart` voices them with `parts_voicing` of the one part.

`roll_chords::draw_beats` draws, over one lane's `Frame`, a line one pixel high at each of the
`TempoMap::beats` between now and the lookahead (`beats_in_view`, with no SDL) that
`TempoMap::is_counted`: every beat, but in a compound meter (`TimeSignature::is_compound`: 6/8,
9/8, 12/8) only every third, the dotted beats. Faint gray, amber at a `Beat::is_downbeat`. Drawn
before the notes, so the notes cover them.

`roll_chords::draw` draws, over one lane's `Frame`, a line one pixel high across the keyboard's
`edges` at `Frame::y_of` each mark's start, blended faint, and the mark's name in the main `Text`
above it at `NAME_SCALE`, at the lane's left on a `NAME_PLATE`, the half-clear plate that lifts
it off the notes. `roll_chords::name_boxes` places the names, and `roll_chords::placed` decides
with no SDL which marks between now and the lookahead keep theirs: a mark whose name would rise
past the falling area's top, or overlap the name of the mark below it, keeps only its line.
Nothing is reserved for the names, so a name and a note's own letter can meet; the note gives way,
except at the play line: no name stands lower than `view::note_letter_reach` above `Frame::line_y`,
the most a note's letter rises above its box's bottom, so `placed` holds a name there while its
line falls on. Only the last mark to reach that floor keeps its name there, until the name of the
next one falling onto it would overlap it.
`Screen::draw_stage` calls `name_boxes` for each lane before the notes are drawn and hands the
plates to that lane's `Frame::chord_labels`, and `PianoRoll` leaves a note's letter off where
`view::label_box` says it would fall under one (`under_chord_label`).

**A lane of chords** (`LaneKind::Chords`, for a lane whose `Shown::lane_types` entry is
`LaneType::Chart`, `ChordPart`, `Detected` (every melodic part's notes together, so a lane of it
needs no part on it) or `Parts` (which neither app makes now: the full app's old views read one
as detected chords); `Shown::lane_own` maps a kept lane back to its own number)
is drawn by `Screen::draw_chord_lanes`. The `chord_lane` module voices a list of `ChordSpan`s
(`chord_lane::voice`: nearest inversion from the octave at C3, a slash chord's bass under it, a
chord repeated straight after held as one) into a `Voicing`. Each chord in view is a card,
`draw_chord_card`: the lane's `Keyboard` drawn again in a strip over `chord_lane::card_keys` (the
chord's keys and one more each side, out to an E|F or B|C gap), the chord's keys in `CHORD_KEY`,
its lower edge at `Frame::y_unclamped` the chord's start (past the hit line, so it slides behind
the keys, cut at `Frame::hit_y`) and its height from `chord_lane::card_heights` (no SDL), with the
name over it and, with note names on, each lit key's letter (`queue_label_up_to`, at the one
scale `card_letter_scale` finds the card's keys have room for: up to `CARD_LETTERS_LARGEST`, a
white key's letter under the black keys, never under 2, a falling note's least); `draw_chord_length`
draws a bar up from each of its keys, from the card's top to `CHORD_GAP` under its end at
`Frame::y_unclamped`; the chord sounding lights its keys. The keys are `CHORD_KEY`, or with
`Shown::chord_note_colors` the lane's `Coloring::of` each key. A `Voiced` keeps a slash chord's
bass apart (`Voiced::bass`) and `Voiced::played` adds it or not, as `Screen::lane_bass` reads the
lane's `LaneBass` (`Shown::lane_bass`) over the View panel's `Shown::chord_bass`.
A lane's settings are read by its own number (`lane` less one while the every lane shows).

**A lane of chords on a musical staff**: `LaneInstrument::Staff` draws each chord as a falling
mini-staff card (`Screen::draw_staff_cards`) onto a stationary foot staff (`draw_staff_foot`,
carried back as `ChordFoot::Staff` alongside `ChordFoot::Neck`). The staff primitives live in
`pm-staff`, a separate library crate over `pm-ui` with no dependency on `pm-song` or `pm-display`,
so the same pitch model (`Clef`, `SpelledPitch`), pure-math layout (`StaffMetrics`,
`ClusterLayout` with second-interval offsets, accidental staggering and ledger lines), and vector
rendering (`draw_staff_lines`, `draw_clef`, `draw_cluster`, `draw_cluster_labels`) can serve other
staff views later. For the staff that scrolls sideways it also has keys and the grand staff:
`KeySignature` (−7..=7) spells a MIDI key in a key (`spell`: the scale's letters, other notes as
sharps in sharp keys and flats in flat keys, in C as C♯ E♭ F♯ G♯ B♭) and says which accidental a
spelled note needs against it (`accidental_for`, each note by itself); `draw_key_signature` writes
its sharps or flats after the clef in the standard order and places (`glyphs`), in
`StaffMetrics::key_signature_width`; `GrandStaffMetrics` lays a treble and a bass staff out
together, a staff or more apart, with `draw_brace`, and `clef_for_key` puts middle C and above on
the treble. `StaffMetrics::fit` and `GrandStaffMetrics::fit` are `from_rect` with the line gap
held to a range of the caller's, and `ClusterLayout::layout_in_key` writes each head's accidental
against a key (naturals included) where `layout` writes the pitch's own. `pm-display`'s
`staff_lane.rs` bridges `pm-song` to `pm-staff`: `LaneClef`
(`Auto`, `Treble`, `Bass`, and `Grand`, offered on a lane of notes alone (`LaneClef::CHORDS` is
the three a lane of chords offers) and resolved to `Auto` on one; `Auto` picks bass when the lane's melodic parts' median pitch is below
middle C, else treble; on a lane of chords with no part on it, `Screen::auto_clef` takes the parts
from the chords' own source: the chord part for `LaneType::ChordPart`, every melodic part for
`LaneType::Detected`, none, so treble, for the chart), octave shifting (`+12` semitones for treble so chords voiced around `C3`
sit inside the treble staff, and `-12` on bass when a chord's top note exceeds middle C so it stays
inside the five bass lines), and scale-degree chord spelling (`spell_chord_keys`) so triads and
sevenths stack cleanly in thirds. `Shown::staff_note_colors` (`--staff-note-colors`) colors staff
noteheads in the notes' colors independently of `chord_note_colors`, and `Shown::staff_names`
(`--staff-names`) adds note letters beside the noteheads independently of `note_names` and
`neck_names`.

**The light on what is struck** (`view::struck_light`, `view::with_light`): how far toward white a
note or chord is taken is worked out from its start and the song's time alone, with no state kept, and
put on the fill by each lane's own drawing: `PianoRoll`, the staff's `tone`, and the chord lanes'
`key_color` and name cards. It is 0 under any `Darken` but `Never`.

**Guitars and basses an octave up** (`staff_roll::octave_clef`): on an Auto clef, a lane whose parts all
play General MIDI's guitars (programs 24 to 31, counted from 0) or all its basses (32 to 39) gets that
instrument's clef, and `Reach::octave_up` is the reach of its notes twelve semitones up. The screen
then moves each `RollNote::key` and the `held` bits up the same twelve, after the note's color is
picked; the lay-out knows nothing of it. `Roll::octave` only draws the 8 (`pm_staff::draw_octave_down`),
which `Geometry::fit` leaves room for.

**A lane of notes on a staff that scrolls sideways** (`staff_roll.rs`): `Screen::lane_kinds` makes
a lane `LaneKind::Staff` when its `Shown::lane_instruments` is `Staff` for notes
(`LaneInstrument::for_notes`: a lane of notes keeps a guitar, ukulele or names from when it showed
chords, and draws keys with it) and a melodic part is played on it; a lane of only drums stays
`LaneKind::Drums`. It is not `keyed()`, so it has no keyboard, takes an even share of the row as
a lane of lyrics does, is left out of auto-fit's glide, the octave guides, the hit line, the
played-chord plates and the *Too narrow* warning, and `sort_notes` drops its parts' notes as it does
a lane of chords'. `Screen::draw_staff_lanes` draws it after the keyboards, over the falling lanes' loop marks
(whose horizontal lines mean nothing on a staff; it draws its own), from the stage's top to its foot:
`Screen::staff_reach` works out once per set of parts (`staff_reaches`, a few kept) a `Reach` from
`part_notes` (transposed, stray keys left out): `auto_staves` (treble when nine notes in ten are F3
and up, bass when G4 and down, the one whose middle line the median is nearer when both, else
`Staves::Grand`), the keys' span over all and on each side of middle C, which `Geometry::fit` turns
into one staff or a grand staff (its line gap between 0.45 and 1.1 of the small text's line,
under the lane's label), and `unwritten_key`, the key where the song sets none: `pm_song::estimate_key` over the lane's notes
(each weighted by its length), the signature's fifths taken, C when it names none. It is worked out
from the lane's parts, not the whole song, and only once per set of parts, as the rest of the
reach is; the notes are transposed, so the estimate follows the transposition. `staff_roll::key_at` reads `Song::key_at` at a time, moved by
`Shown::transpose` (`pm_song::KeySignature::transposed`), bridged to `pm_staff::KeySignature` by its
fifths; the names collide, a timed event in `pm-song` and the key alone in `pm-staff`. Where
`staff_roll::key_written` is false (no signature, or every one C major and not flagged minor, a
sequencer's default by [the decision](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways))
it takes `unwritten` instead. A `Roll` is the moment: `px_per_us` is the stage's falling speed (`(line_y - top) /
lookahead`, so the grid's box lookahead and the hit line move it as they move the falling notes),
`play_x` at `Shown::staff_line`'s share of the lane (`StaffLine`, the View panel's *Staff play
line*, `--staff-line`, `DisplaySettings::staff_line`), pushed right of the fixed start
(`Geometry::start_width`: brace, clef, signature) by four line gaps, room for the held keys and
their accidentals before it. The visible notes come from
`Song::notes_between` over `Roll::in_view`, as `sort_notes` finds the falling ones, filtered to the
lane's parts and colored `CHORD_KEY` or, with `staff_note_colors`, by `Coloring`, each with its
part. `staff_roll::lay_out`
is pure (tested without a window): the bars (`Beat::is_downbeat`, and the counted beats with
`Shown::beat_lines`), a double bar at each key change in view, a tail per note
(half a line gap high, the head's color at 0.55) unless `Roll::durations` (`Shown::staff_durations`),
and the heads in clusters of one staff starting
within `CLUSTER_US` (40 ms) of the first, a key twice one head, each cluster spelled in the key at
its start, `ClusterLayout::layout_in_key`, darkened once started with `dim_sounding`, lettered with
`staff_names`. With `durations` a cluster is written instead (`staff_roll::written`): each note's
written end (`written_end`: the next start on its staff past the cluster window when the note
sounds from ¾ of that gap to a quarter of it, or of a beat, past it, `LEGATO_SHARE`; else its own
end), as `pm_staff::Duration::nearest` of its beats at `TempoMap::tempo_at` its start; one stack a
value, `ClusterLayout::layout_in_key_with_duration`, its stem forced up for the stack reaching
highest and down for the others when there are several, left to engraving's rule for one; a key
twice keeps its longer value. In a triplet beat the value is a third or two of the beat instead
(`staff_triplets::Triplets::value`, a `Value`: the symbol and whether it is in a triplet).
`Triplets::of` finds those beats once a layout, on each staff, over the quarter notes of the map's
beats (a half-note beat cut in two, an eighth-note beat left out): the starts from 0.12 to 0.88 of
the beat, those within `CLUSTER_US` as one, must average under 0.06 of a beat from its thirds and
under 0.6 of their distance from its quarters. One such start alone counts only when `agreed`: three
even notes over two beats, or two thirds of the beats within four that say anything in thirds, at
least two. A beat none of whose notes would be written in thirds is none. A note that lasts past its
beat makes the next, if nothing starts in it, a triplet too, and one group of both
(`TripletBeat::into_next`). `Roll::notes_wanted` gives enough either side for a beat in view to come
out the same in every frame. Each group is marked by `pm_staff::Tuplet::place`
(`RollLayout::tuplets`), which leaves the bracket out when beams join its every note; what is in a
group is told by its time, not its x, whose rounding moved a note on the edge in and out. Beams are
worked out once every cluster is written (`staff_roll::Written::finish`), as whether eighths go by
the half bar depends on the notes after them. What starts together on a staff is a `Moment`; the one
of its clusters with a flag joins the run when it is in the same `RunBeat` as the moment before: the
group of `eighths_group` (two beats of 4/4, the bar of 3/4, the half note of 2/2) when no moment of
that group has anything flagged but plain eighths; else the beat (`staff_roll::beat_of`: the index
of the last counted beat at or before its start plus 20 ms, `TempoMap::is_counted`; with no beats,
the quarter by the tempo), a quarter of it in 2/2, or the quarter a triplet is in. A moment with no
flag, or two values with one, ends the run, and so does a gap of `SHORTEST_REST_BEATS` between two
beats. A run of two or more is beamed by `pm_staff::beam`: every stem turned one way
(`ClusterLayout::point_stem`: away from the middle from the note farthest from it, or, where longer
notes start with some of the run, the way most of the short ones beside them already point, the
longer ones' stems then turned the other), one line across the natural tips leaning as the first and
last do, by a line gap at most, moved out until no stem is shorter, each stem brought to it and its
flags dropped; a beam per shared flag level between neighbors, a stub (1.1 gaps, at most half the
way) on a note with more than both neighbors, right from the first note and left otherwise. The
beams (`RollLayout::beams`) are drawn after the clusters (`pm_staff::draw_beams`, filled
parallelograms in the left note's color). With durations the notes past both edges are laid out too,
as far as the screen fetches them, so a run reaching past one leans in view as it does when whole;
what is wholly left of the lane is dropped once beamed, and only the notes in the lane get spots.
The screen fetches the notes over `Roll::notes_wanted`: with durations as far again past the right
edge (two whole notes at least), so a note near the edge finds the next one, and from the bar a
whole note before the left edge, so a rest in view knows where its silence began. With durations the
staff's silences are rests (`staff_roll::rests`, `RollLayout::rests`): on each staff, each note's
span is its start to the end of its written value (`value_of` of its `written_end`, in microseconds
at the tempo there); the silences between the spans, from the first wanted bar (or the first beat)
to the last beat and no further than the notes fetched, are cut at every downbeat (`split_at_bars`),
and each piece of `SHORTEST_REST_BEATS` (3/16 of a beat) or more is rounded to the sixteenths of its
bar and written by `Meter::rests`: from its start, the longest of `REST_VALUES` no longer than the
step of the meter there (`Meter::step`: half a bar of four beats, a beat, or a part of one), again
and again, each rest at its share of the piece. With no beats, the longest that fit. A piece is cut
again at the edges of a triplet beat (`Triplets::cut`), and what is in one is rounded to thirds of
the beat (`THIRD_RESTS`) and laid out past the lane's edges too, so its mark keeps its width. A rest
across a beam on its staff is moved a line gap at a time, up from a beam under the middle line and
down from one over it, until it clears it by 0.3 gaps (`clear_of_beams`; `Written` keeps each beam's
staff for it). `pm_staff::draw_rest` draws one from `rest_parts`, in line gaps from its middle step
(blocks, stroked lines and blobs: the whole rest hung from the fourth line, the half on the middle
one, the quarter a zigzag, an eighth and shorter a slanted stem with a hook per flag, a dot in the
space over the middle line); `rest_extent` and `rest_height` give its room, in `RollStyle::rest`, a
gray quieter than the notes. `Duration::from_beats`, coarse (quarter to whole, eighth below), stays
the chord cards'; the loop marks in the lane (`Roll::loop_marks`, from `Shown::loop_marks`, by
`Roll::x_of`); the keys held (`Roll::held`, `Shown::held`), hollow `NoteHead`s in `held_mark(back)`,
the held-key color, spelled in the key at the moment, one `ClusterLayout::layout_in_key` per staff
`Geometry::staff_for_key` gives, `HELD_SHIFT` (2.4) head radii left of `play_x`: a cluster's heads
are placed by step alone, so a held key on the line would cover the note to play on its step; and
each note's spot, its head and tail (its head alone with durations) with its part, which the screen
adds to `note_spots` so a click picks its part as on a falling note. `staff_roll::draw` clips to the
lane and draws them back to front (ledger lines under the heads, as `draw_cluster` draws them), the
loop marks (2 px, `LOOP_MARK`, lettered right of the line, left of it at the lane's right edge), the
letters, then the fixed start on the stage color over whatever slid under it: the staff lines, the
brace and a system line on the grand staff, the clefs, and the key signature at the play line's
moment, so a key change reaches the start as its double bar reaches the line, then the time
signature there (`staff_roll::meter_at`, `TempoMap::time_signature_at`;
`pm_staff::draw_time_signature`, bold digits stroked as polylines two line gaps tall, the upper
number between the top and middle lines, the lower under it, so they scale with the staff as the
clef does, with no font), which `Geometry::start_width` makes room for; the held keys last, over the
start, which their accidentals reach in a narrow lane. Bar lines are always drawn, beat lines only
with *Beat lines on the lanes*, so the staff is not crowded by default. A bar, beat or key-change
line is moved off the notes once they are laid out (`staff_roll::clear_of`, over each cluster's
`room_of` and each rest's extent): the notes before it are the clusters whose lowest head, or the
rests whose middle, stands more than `BEAT_EARLY_US` (20 ms) of pixels left of it, the others after;
the line is clamped between the last right edge before and the first left edge after (ledger lines
included), half a line gap (`LINE_CLEARANCE_GAPS`) and half its width clear of each, and stands in
the middle of the gap where that does not fit. The notes never move, so the timing read off them
holds. The play line is drawn last by the screen, the hit line's color and dashes down the lane.

**A lane of chord names**: `LaneInstrument::Names` has no keys, strings or staff. The
`names_lane` module lays the cards out with no SDL (`place`: each span's name box and hold bar from
the lane's `y_of`, a name left out where it would overlap the one below; `name_scale`: up to 1.3 of
the main size, less where the lane is narrow) and draws them (`draw_cards`: a faint line across the
lane at the start, a bar `BAR_W` wide up its middle as long as the chord lasts, the name centered
on it). The color is `CHORD_KEY`, or the root's pitch color softened when
`Shown::chord_name_colors`. `Screen::draw_chord_lanes` gives back a `ChordFoot::Names`
(`NameFoot`: the chord sounding and the next), which `names_lane::draw_foot` draws where the keys
would be.

**A lane of chords on strings**: `Shown::lane_instruments` gives each lane a `LaneInstrument`
(`fretted.rs`: keys, guitar, ukulele, staff, names; guitar and ukulele with a `Tuning`). On a fretted one
`Screen::draw_chord_lanes` hands the lane to `Screen::draw_fret_cards` and lights no keys: the
strings are `string_xs` across the lane (at most `STRING_GAP_MOST` apart, around its middle),
each chord a dark row (`FRET_CARD`) of its strings' frets, sized and placed as the key cards
are (`chord_lane::card_heights`), with a bar up each string sounded, in `key_color` of the
note it sounds, an open string's hollow (`hollow_bar`: `hollow_edges`, `HOLLOW_EDGE` thick, or
filled when too narrow for a hollow to show). It gives back a `Neck` per lane (the chord sounding's name, shape and string
colors), which `draw_neck` draws where `draw_keyboard` would: `NECK_FRETS` frets from
`Fingering::first_fret`, dots, `x` and rings over the nut. With `Shown::neck_names` (a
switch of its own, not `note_names`) each dot and ring takes its note's letter, set by
`dot_label` in the square inside the circle and moved to its middle, since `queue_label` sets
letters at a box's foot; `neck_marks_h` then grows the row over the nut so a ring of
`OPEN_RING` of a dot holds one, capped at `NECK_MARKS_MOST` of the neck. `Voiced::chord` keeps the chord
itself; `Screen::fingering` finds its shape once per chord and instrument (`Fingerings`).
`fretted::finger` finds a shape with no table: it tries every fret within `REACH` of each
base fret up to `TOP_FRET` on each string (open, left out, or a chord tone), and keeps the
lowest `cost`: fingers (a barre across the lowest fret counts as one, never over an open
string), height on the neck, stretch, strings left out (only at the edges, more at the
high end), a missing fifth, and a held bass with an open string after it; an open string
only with no fret past `OPEN_REACH`; on a guitar (`Tuning::bass_first`) the lowest note is
the chord's bass. Its tests hold it to the shapes chord charts print.

**A capo** is a `LaneCapo` (`fretted.rs`), by lane in `Shown::lane_capos`. Voicings are shared between
lanes, so they hold the chords that sound, and a lane's capo is applied as it is drawn:
`LaneCapo::shape` gives the chord held, which is what `Screen::fingering` is asked for and
`Voiced::held_name` names, while `Fingering::sounding` gives the notes heard, which the colors and
letters go by. `draw_chord_lanes` reads it only on strings and names. The lyrics' lane takes its own
from the app: `SheetLook::capo` for a sheet, and `LyricsView::capo` for the karaoke rows, whose marks
`Screen::lyrics_held` reads with `read_symbol` and names again. `LyricsView::written` tells it that
they are the chart's, which the transposition has not moved. `Screen::key` is the song's key as it
sounds, the file's or `estimate_key`'s (kept as `guessed_key`), for the sheet and, as
`LanesView::key`, for the words of each fret.

`Screen::for_song` voices the chart (`chord_lane::chart_spans`); `Screen::lane_voicing` picks a
lane's: with melodic parts played on it, the chords of their notes; with none, by its `LaneType`,
the chart's, the chord part's or every melodic part's; each, from `Screen::parts_voicing`, the
chords of the parts' notes together
(`Detector::ARRANGEMENT` for two parts or more, `Detector::PART` for one), detected and voiced
once per set of parts and kept in `Screen::lane_voicings`. A lane of chords with none draws
`draw_lane_notice` with `NO_CHORDS`. `Screen::stage` gives the lane the voicing's keys whatever
its parts or auto-fit say. `sort_notes` drops the notes of parts on a lane of chords, and the lane
draws no chord lines whatever `Shown::roll_chords` says.

The marks each lane shows come from `Screen::roll_chord_marks`, once per frame drawn, narrowed
to the view; `draw_roll_chords` then draws a layer of them over each lane, and a lane whose
parts name no chord draws nothing.

A chord held long is named again: `roll_chords::with_repeats` adds, to the marks `in_view` gives
(with the one before the view, the chord sounding now), the first `Beat::is_downbeat` at least half
the lookahead after the chord's start, then half the lookahead after that, while the chord lasts
(each mark carries its end: a detected span's, or the chart's next mark). A repeat is placed like a
mark but draws no line. Counted from the chord's start, the repeats keep their bars as the lane
falls.

The marks come from `RollChords`. **The chart**: `Song::chord_marks` in view, as written, the same
on every lane. **Detected**: `Screen::for_song` runs `pm_song::detect_parts` (the `Detector::PART`
gate, a few milliseconds a song) and keeps, per part, each chord's start, end and name transposed by
the screen's transposition (`part_chords`), and how long the part names chords (`part_chords_us`).
`RollChords::Struck` draws the same chords at `pm_song::struck_parts`' times instead
(`part_chords_struck`, also kept by `for_song`): `Detector::struck` moves each span's start to the
first note of the part, from half the beat before to the end of the span's first beat, of one of
the chord's tones the chord before lacks, or keeps it; the times stay in order. Each lane draws the
chords of the part among its `lane_parts` that names them longest, none when no part on it names any: a melody's lane shows nothing. As `for_song` runs again when the song is
transposed, the names follow.

## Part views

`PartView` draws one part's notes for a `Frame` (keyboard, top, `hit_y` where the keys start,
`line_y` where a note sounds, now, lookahead) in a
`Look` (bright or dim), and lights keys. An instrument view implements the trait and is chosen per
part by `Screen::for_song`:

- `PianoRoll`: notes fall in the key's lane. It skips drum notes (`Note::drums`).
- `DrumTracks`, for a part with any drum note (and for notes in no part): drum notes
  fall in the track of their `DrumTrack` (`DrumTrack::of_key` groups the General MIDI drum keys:
  hi-hat, snare, kick, toms, cymbals, other), in `DrumTrack::color` whatever the scheme, each
  hit lighter or darker by its `HitLevel` (`HitLevel::fill`), with a white line at its top or
  bottom (`level_line`) when the hit is tall enough for one; its melodic notes, if any, go to the lane.
  `HitSwitch` says what the switches make of a hit: one of a silent part keeps its color and lights
  nothing, and only one of a drum switched off on its pad is drawn dark.

**Lanes have a kind** (`LaneKind`): `Keys`, `Drums` for a lane where the only parts
falling are drum parts (`Screen::lane_kinds`; the every lane has every part, so it is keys in
any song with a melody), or `Lyrics` for the Lyrics line's lane (`Shown::lyrics_lane`) while
the lyrics are shown and no part played falls on it (`Screen::lyrics_alone`). `Screen::stage` lays the stage out once into a `Stage` (the kinds, a
`Keyboard` per lane and auto-fit's glide), which `draw` and `pad_hit`
both use, so a click finds the pad drawn. Every lane gets a `Keyboard`; for a lane that is
not of keys it is laid across the lane only for its edges, so the gaps, labels, cursor frame and
`Frame` work for any kind, and `draw` skips its keys, octave lines, beat lines, chords and fit
changes. `lay_out_lanes` gives a lane of drums an even share of the width (`width / lanes`)
and the lanes of keys the rest, one white-key width; with no drum lane it is as before.
`lanes_kept` keeps a lane where only drums are played wherever it stands, a row of the grid
included; every lane there is, is drawn beside it, with the drums alone on the screen or not.
It keeps the lyrics' own lane too, and `Screen::kept_shown` renumbers
`lyrics_lane` among the lanes kept, as it does each part's lane. A lane of lyrics is drawn
by `lyrics::draw_lyrics_lane` from its top to the foot of the stage, over where its keys would
be. While the lyrics have a lane (`Screen::lyrics_have_lane`, false while `Shown::every` is on),
`draw` sets `Screen::lyrics_apart`, so `Screen::top` gives the row above the notes back
to them for that frame and its hit tests. A new kind is a new `LaneKind` arm, its test in `lane_kinds`, and its drawing
where `draw` matches on the kind.

**The row of drum pads** (`DrumStrip`, from `Screen::pads_strip`) is the drums' place on every
screen but a lane of drums. `Screen::pads_band` gives the screen's own band: across the foot of
the whole stage, `Screen::pads_h` tall (a line of the small font plus `PADS_ROOM`), with
`Shown::drums_always`, or with the every lane where no grid is drawn (`Screen::grid_shows`); never
while the grid shows with the drums in a box of their own (`Screen::grid_drums_boxed`), whose pads
already show them.
`draw` takes that band off the stage before anything else is laid out, draws the rest above it,
and ends with `Screen::draw_band`; `pad_hit` answers the band first and then hits what is left.
Where only the grid asks for pads, `Screen::grid_pads_row` puts them across the foot of the grid
instead (`Screen::grid_pads_placed` centers them under it by `GridLayout::left`), and returns `None` once `drums_always` asks for the screen's own, or
once the drums have a box of the grid with pads of its own (`Screen::grid_drums_boxed`), so the
pads are drawn once. `Screen::pads_lit` lights a pad from every drum note of the song sounding now, whatever
part it is in and whether or not it is played; a silenced part's hits and a muted track's light
nothing. The pads are one per `DrumTrack` (6), never `detailed`, however wide the row. `draw_pads_band` draws them: a dark shade of each
drum's color until a hit lights it, its name across it at `PAD_NAME` of its size or better and
its picture where that does not fit.

**Tracks are drawn only on a lane of drums** (`Stage::drums`, `LaneKind::Drums`): `detailed`,
a track per `DrumSound` across the lane, with `draw_pads` under the hit line giving each pad a
name, a stripe of its color and a picture of its drum (`pictures`, shapes from TickTapDrum's drum
pictures drawn as triangles with `render_geometry`, no image files). `Stage::strips` lists those
tracks with the lane whose `Lit` lights their pads. `sort_notes` lists a drum note only where
such a lane shows it, so a drum part played on a lane of keys falls nowhere and is seen on
the pads alone. Tracks are numbered by slot (`slot_of_key`, `slot_track`, `slot_x`), and
`Lit::tracks` is by slot; muting stays by `DrumTrack`, so a finer pad mutes its whole drum. `Lit`
holds the lit keys and the lit pads (`Lit::tracks`); indexing it by key number reaches the keys.
Notes are fetched from 150 ms before `now` (`DrumTracks::FLASH_US`), so a drum hit shorter than a
frame still lights its pad; the lane skips notes that have ended.

## The keyboard, colors and names

- `keyboard`: `KeyRange` (the piano's 88 keys, or a range around a song's keys) and `Keyboard`,
  which lays white and black keys across a width with no drawing, so it is tested on its own.
  `note_name` names a key's pitch class.
- `color`: a fixed color per pitch class, and `text_on` to pick a readable label color on it.
  `Scheme` is the color scheme (`PitchClass`, `Part`, `Octave`);
  `Coloring { scheme, part, soft }` gives a note's color from its key; the screen
  hands each part's view a `Paint` (the `Look` and the `Coloring`), and `Shown::scheme` says
  which scheme a frame uses.
- Softer colors (`Shown::soft_colors`) scale every note color by `color::SOFT` (0.45), through
  `color::soften`, which `Coloring` applies to the scheme's colors and to a drum hit's track
  color; the drum pads soften their stripes and pictures the same way (`Pads::soft`). The app
  softens the Parts panel's colors in `Loaded::part_lines`, so the panel and the notes keep
  matching.
- Keys and notes are labeled with `queue_label`, laid out by `label_fit` as the first that fits
  of: one line at text scale 2; for a sharp's name, its letter at 2 with the # at 1 raised beside
  it (`Layout::SharpBeside`) or centered over it (`Layout::SharpAbove`); one line at 1; its
  characters stacked at 2, then 1; else not at all. `label_box` is the box it takes, which the
  octave digits (`queue_octave`), the chord names' clearance and the neck's dots go by. A falling
  note's letter (`PianoRoll`, `draw_bent`) is laid out by `label_fit_up_to`, trying first the
  whole scales above 2 up to `view::note_letter_largest` of the lane's white key width (at most
  `NOTE_LETTERS_LARGEST`, 4, which `CARD_LETTERS_LARGEST` shares), and `under_chord_label` asks
  `label_box_up_to` with the same largest; the keys' own letters stay at 2. A sharp's # is at
  `sign_scale`, half its letter's scale rounded up: 1 by a 2, 2 by a 3 or a 4. `Frame::names` (from
  `Shown::note_names`) turns the falling notes' names off, and `Frame::repeated_names` (from
  `Shown::repeated_names`) off names only the first of a run of one key. Where runs start is
  found once per song, over all its notes, by `run_starts` (kept in `Screen::run_starts`, by note
  index): the falling notes alone cannot tell, as a run's first note leaves the list once it has
  passed. `sort_notes` hands each list's flags beside its notes (`Falling`), and the `PianoRoll`
  asks `first_of_runs`, giving it `label_fit` on the whole note's height, so a run's name moves to
  its first note with room and stays there as it passes the keys; a run started before the list is
  taken as named. A keyboard C gets its octave above its letter from `queue_octave`, which places the
  digit from the same `label_fit` the letter used and leaves the letter alone, in
  `color::octave_ink`: the octave's hue, dark or light against the key's fill. `view::WHITE_FOR_NAMES` is the white
  key's width at which a sharp fits across a black-key note on one line.

## The song frame and the side panels

`frame::SongFrame` lays out what is around the stage, with no drawing, from a `FrameView`: the
title row (Songs, the title and artist, the MIDI ports' tags, the All parts | Stage switch, and the Parts,
Lanes, Practice, View and Settings tabs, the open one lit; where the window is too narrow for the
tabs' words beside Songs, the tabs are pictures alone, as on a touch screen, and narrower still
Songs is its arrow alone, so nothing on the row lies over anything else) and the bottom bar (Restart, Play or Pause, the time, the seek
bar, Loop with its span, and the speed). The notices (`Notice`: words, buttons, and whether it is
a problem) are laid out at the top of the stage, centered on it, each with its buttons. A click is
a `FrameHit`; `SongFrame::seek_at(x)` gives the bar's position at any `x`, clamped to its ends,
for a drag that leaves it. **The bar's widgets are `frame::Bar::lay_out`**, into any
`Layer<FrameHit>` across a rectangle, from a `BarView` (the `Transport`, whether it starts with
Restart, whether Loop and the speed are at its end, the battery, the seek timeline); it returns a
`Bar`, whose `seek_at` is the frame's. The frame's bar is one call of it, and a compact screen's frame
another (no Restart, no Loop or speed) after its menu's button, below. The view switch, left of Parts, is
`Layer::segments` of All parts (`Glyph::Every`, `FrameHit::Every(true)`, filled in the accent
while `FrameView::every`) and Stage (`Glyph::Stage`, `FrameHit::Every(false)`, filled in
the accent otherwise too), 2 points taller than a button so each side is a whole target: with
words and pictures, then words alone, then pictures alone, the first that leaves the title 160
points; where even the pictures would crowd it, one `Glyph::Every` button in `Style::PlainAccent`
whose click turns the view over. While `FrameView::every` is on, the frame's layer also edges the
stage in the accent, 2 points on each side. The stage is the room between the bars, less a panel docked beside it
(`FrameView::side`: its width, and whether it lies over the stage instead).

**The parts band** (`parts_band`) is taken off the top of that stage, which then ends under it:
`FrameView::parts_band` is how many rows it has, and `SongFrame::parts_band` is its rectangle with
its `BandShape`. Every hit test of the screen still takes the stage's own pixels, and the stage
simply starts lower. `BandShape::of` lays the rows out under `SHARE` (a quarter) of the stage:
one column of rows at 1.35 lines of small text while they fit, then up to `MAX_COLUMNS`, each at
least 20 lines wide, then rows thinner down to a line, and only then a band that scrolls (the
wheel over it; a thin bar at its right says where it is). `PartsBand` is one song's band, kept
in the app's `Loaded`. It holds each part's lowest and highest key (a note's height in its row is
its pitch within them), the rows' places for `PartsBand::hit` in the window's pixels, and the
scroll. `PartsBand::draw` reads the notes sounding from `PAST_US` behind to `AHEAD_US` ahead with
`Song::notes_between`, once a frame for every row, and draws each row from the `PartLine`s
`Overlay` already has: the light, the kind picture, the name cut to fit, the lane box (the lane's
badge, or an empty outline for a part on none, its place kept for `PartsBand::box_hit`), and the
dashes, those already past and those of a part that is not heard
drawn darker. `PartsBand::for_song` leaves the drum parts out (a kit, or a program
`PartKind::of_program` calls drums): its rows are the parts with a pitched note, and
`PartsBand::count` is what `FrameView::parts_band` gets. The *now* line is the hit line's green,
dashed. The app shows it on the Stage (not All parts, not a compact screen) while its switch is on
(`App::parts_band`, remembered), or with no lane unless hidden for the song (`App::band_hidden`).
The title row's `FrameHit::Band` and `FrameView::band` are its button, beside All parts'
`FrameHit::Every`, two plain buttons since the two-sided switch went. A click on a lane box hangs
`pm_display::part_lane_items` (the Lanes panel's own part lane list) in a `ListPopup` under it. A click on a row
picks the part when it is let go. Held for `BAND_HOLD` (350 ms; for a finger, the long press),
`App::sync_mutes` sets the audio's mutes to that part alone without touching `Loaded::solo`, and
letting go syncs them back. A right-click, or a long press on a touch screen, is
`App::band_solo`: that part's own Solo on and every other's off, or its own off.

**A compact screen's frame** (`FrameView::compact`, the room to lay out in: the window less its
safe area) has no title row: `SongFrame::new` hands it to `SongFrame::compact`, which lays out
the bar at the room's foot, as Pocket's was, its background to the window's edges, `Bar::lay_out` without
Restart, Loop or speed after the folding menu's button (`SongFrame::menu_button`, which the menu
draws and hits). Its stage is the room over the bar, whatever `side` says: a compact screen's
panels are sheets over the notes. `SongFrame::least_width` is the title row's least room at a
scale (‹ Songs and the star as pictures, 96 points of the title, both sides of the switch and the
five tabs as pictures), which `pm_machine_core::compact` measures a window against.

**The folding menu is `menu`** (moved from Pocket's `pm_pocket::menu`, 2026-12-12, for the full
app's compact layout): `Item::ALL` (Songs, All parts, Stage, Lanes and the `Item::Sheet`s, each
`menu-…` in this crate's catalog) laid out as rows of a finger's size under the song's title, in
two columns where one does not fit, in a `Layer<MenuHit>` over a veil; folded, only its button.

`panels::SidePanelLayout` lays out Practice, View and Settings at the right of that room: 360
points wide docked beside the stage with a mouse, 400 over it on a touch screen, never more than
60% of the window. Each is a header (its name and Close) over groups of rows on a darker fill: a
row's words, a smaller line under them when they need explaining, and its control at the right
(a switch, a stepper, a choice of several, or buttons). A choice too wide to share the line goes
under the words. The View and Settings panels' groups are `PanelSection`s (`Rows::section`): a
heading on the group's own fill (a chevron, the section's name in the accent and what it holds
dimmed under it) that takes the click as `SideHit::Fold`, and the rows under it only while the
section is not in `PanelState::folded`. The header then has a button left of Close,
`SideHit::FoldAll`: Collapse folds every section of the panel while all are open, Expand opens
them all otherwise. The app keeps the folded ones in `settings.json` by `PanelSection::name`
(`display.folded_sections`), so a section stays folded from one run to the next. A row that only
means something with another on (the repeated names with the note names, the last chord with
chords on the lanes, the split with the chord played, the size with the player's keyboard) is
left out while that one is off. A panel taller than the window scrolls (`max_scroll`); its rows are drawn
clipped to the room under the header, and a click outside that room never reaches a row scrolled
away. What the panels show arrives as `PanelState`: the practice aids and switches (`Controls`),
the click volume, the lanes' names, the bank, the MIDI settings (`None` without the `midi`
feature), the language and the views folder, each already worded by the app. A click is a
`SideHit`; a practice aid or switch is `SideHit::Control(ControlHit)`, what its key does.
Practice's *Wait for me* (`ControlHit::Wait`, `Controls::wait`) is there only with the `midi`
feature (`Controls::midi`), and a switch only while a MIDI input is connected
(`Controls::wait_input`); otherwise it is `Control::Unavailable`, a greyed track and knob with no
click, its line under the words saying an input is needed, described as
`DescribedControl::Unavailable` (`unavailable` in the API).

**A panel can be described instead of drawn** (`described.rs`, 2026-12-13), for the API:
`SidePanelLayout::describe(locale, id, state)` runs the same row functions with `Rows.described`
set, so `row`, `section`, `begin` and `end` record each row (its words, and its `Control` with the
`SideHit` of each part) and draw nothing, every section open. The result, `PanelDescription`, is
what the API gives a client, with each control named by `SideHit::control_id` and each option by
`SideHit::option_id`; the app sets a control by pressing those hits. See
[the API notes](api.md#the-panels-described).

**And laid out again from its description** (2026-12-14), for a device controlling another app
([the decision](../decisions/interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes)):
`SidePanelLayout::from_description(text, scale, area, described, folded, scroll)` gives the same
`SidePanelLayout` as `new`, so it draws, scrolls (`max_scroll`) and answers a click (`hit`, a
`SideHit`) as the app's own panel does. It is not a second layout: `lay_out` takes the folded
sections rather than the whole `PanelState`, and `replay` (`described.rs`) puts each group back
through the calls that described it, a section through `Rows::headed` (`Rows::section` with its
heading's words given, which `section` itself now calls with the catalog's), an unnamed group
between `begin` and `end`, each row through `Rows::row` with `Control::from_described`, the way
back from `Control::described`. So the widgets, the hints, a choice too wide going under the
words, the rules between rows, the header's Collapse/Expand and Close are the same code. That is
why `Control::Unavailable` is described as its own `DescribedControl::Unavailable`, not `Info`:
the two are drawn differently. Its words are the description's, none looked up. The folding is
the drawer's own: a description has every section's rows, and the remote keeps which are folded,
as the app keeps its own; Close, `Fold` and `FoldAll` are panel hits it handles itself, every
other hit a row's, sent to the app by its names (`pm_api::described::control_request`).

A test lays Practice, View and Settings out both ways (`described.rs`'s
`a_panel_laid_out_from_its_description_is_the_panel`) for states with every row, none or all
sections folded, on a computer's window and a phone's, by mouse and by finger, scrolled or not,
and asks for the same panel, body, height and every widget (its rectangle, its kind and its hit)
and the same hit at points across the panel: the guarantee the remote relies on. The Lanes and
Parts panels are not rows, and are not described this way.

**A compact screen's sheet is picked out of its panel's description** (2026-12-14), since the API
describes whole panels and a remote laid out compact shows them a sheet at a time, as the app does:
`PanelDescription::sheet(sheet, title)` keeps what `Sheet::lay_out` lays out (Practice's groups by
the controls they hold, speed and loop less the transpose, the transpose alone, the metronome's
clicks; Settings' by their sections; View whole; `Sheet::panel` says which panel), and
`SidePanelLayout::sheet_from_description` lays it out as `SidePanelLayout::sheet` does (as wide as a
phone and no wider than `Sheet::MOST_PT`, over the notes, a finger's targets padded). The test
`a_sheet_picked_out_of_its_panels_description_is_the_sheet` holds each sheet picked out to the one
`describe_sheet` records from the same state, and its layout to the app's, so a row moved between a
sheet and its panel fails there rather than on the remote.

A description that came over the wire names its hits rather than holding them:
`SideHit::from_names(control, option)` reads one back (every hit a row has, its names unique to
it, as a test holds), and `SideHit::line(control, place)` a port list's line, which has no name.

`parts::PartsLayout` lays out the Parts panel, the song's configuration
([the decision](../decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)),
in the same place, from a `PartsView`: the parts (`PartLine`; a part is on lane
`Letter::from_index(lane)` while `played`, on none otherwise), the lanes there are (`LaneChoice`:
the letter, the name, what it shows and the label a list gives it), the letter a new lane takes
(`free`, `None` with six), the cursor, whether Reset is armed, the song's chord part (`ChordPartChoice`: its
button's label, the list's choices with Auto as `None`, the one chosen; `None` for a song with no
part naming chords), the list open (`PartsList`) and its scroll, the color picker open, the
timelines and the slim panel's state. Each row has a number square in the part's color
(`PartsHit::Number`; a right-click or a long press opens the color picker), its light, its kind
picture, its name with the sung note and the chord part's mark, the part's own Solo
(`Glyph::Solo`) and Mute (`Glyph::Off`, filled in `theme::OFF` while on), and a square lane chip:
the lane's letter badge (`list_popup::badge`; dimmed with `lay_badge` and struck with a cross
while the part is `off_lane`), or a dim "–" on a plain patch while the part is on no lane. The chip
(`PartsHit::Lane`) opens `PartsList::PartLane`, a `ListPopup` hung from it and built as the Lanes
panel's chip list is: *No lane* first, checked when the part is on none; each lane, led by its
badge and saying its label, checked when the part is on it, a dedicated lane left out
(`LaneChoice::takes_parts`, from `LaneLine::takes_parts`); *New lane*, led by the free letter's badge, disabled with six lanes or for a part alone on
its lane; each answering `PartsHit::PutPart { part, on: PutOn }`; and, while `PartsView::chord_part`
is there, a `ListItem::Separator` (a thin line taking no click) and *Set as chord part*
(`parts::chord_part_item`, which the Lanes panel's chip list ends in too, from
`LanesView::chord_part`, answering `LanesHit::ChordPart`; `None` on Pocket's sheet), checked when
`ChordPartChoice::chosen` is the part and then answering `PartsHit::ChordPart(None)`, otherwise
`ChordPart(Some(part))`, disabled for a part not among its `choices`. Under the rows are the **Chord
part** group, whose button says
`ChordPartChoice::label` and opens `PartsList::ChordPart` (a plain *Auto* unless the choices hold
a `None` of their own, then each choice, the chosen one checked, answering
`PartsHit::ChordPart(Option<usize>)`; moved here from the View panel's stepper), and Reset
("Sure?" while armed). The list stays in the panel's column of the whole area, so it may hang past
a short card over the notes (`covers` says so), is laid only while its button is in view, takes
every click while open (`PartsHit::ListClose` off it) and wins over the color picker;
`list_max_scroll` is how far it scrolls. The four roles (`parts::Role`) went with Pocket's Parts
dialog in phase 3; `lay_out_lane_grid` and `picker_pad` stay in `parts.rs` only for the old Lanes
panel.

**The Lanes panel** (`lanes::LanesLayout`, from a `LanesView`) is where a song is played
([the decision](../decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)):
a card per lane there is (`LaneLine`, by its `Letter`), then *New lane*, then the parts on no lane
under *Not on a lane*. A part is on lane `Letter::from_index(lane)` while its `PartLine::played`,
on none otherwise, so the panel reads `PartLine` as the app builds it. A card's fill and the stripe
down its left edge in `Letter::color` are laid out as tall as its header and stretched once its
parts are, since the layer draws in order. Its header is a chevron (a lane of notes only: a click
anywhere off its buttons is `LanesHit::ToggleOpen`), the letter's `badge` (with another lane, over a
target as tall as the header answering `LanesHit::Letter`, the anchor of `LanesList::Letter`: the
other lanes, `Lead::Badge` and `lane_label`, headed *Swap letters with*, each answering
`LanesHit::SwapLetters(this, that)`; ringed in the accent while it is open), a light (the `sounding`
of its parts combined: lit if any is `Some(true)`, none while the lights are off), on a dedicated
lane (`LaneLine::dedicated`) its mark, `shows_mark`'s picture on its square as the row under *Not on
a lane* has, the name (a dim *Lane* when unnamed, *Song chords* or *Lyrics* in ink on a dedicated
lane, `dedicated_word`; the typed text in the accent while naming), and at the right a `Style::Chip`
saying what it shows (`badge_words`: *Notes*, *Lyrics*, or `lanes-badge-chords`, "Chart ·
Guitar") that opens its settings, then, while `lanes::editing`, a + (`Glyph::Plus`,
`LanesHit::AddPart`, the anchor of `LanesList::AddPart`, headed *Add a part*; a dim picture with
no click with every part on it) on a lane that takes parts (`LaneLine::takes_parts`), then I play (`Glyph::Play`, in the
accent while on), Solo (`Glyph::Solo`) and Hide (`Glyph::View`, lit in `theme::SHOWN` while shown),
pictures alone, a finger's size on a touch screen. While wait mode is on (`LaneLine::wait`, `None`
otherwise and on a lane that cannot wait), the badge is followed by an hourglass
(`Glyph::Hourglass`): in the lane's color on the wait lane, dim with a `LanesHit::Wait` target on
the others; the compact layout's sheet draws the same header. A dedicated lane (lyrics, or chords with no
part) has Hide alone, no +, and does not unfold. An unfolded lane (`LanesView::opened`) lists its parts indented, as
the Parts screen's rows (number square in the part's color, `LanesHit::PartNumber`; light; kind
picture under a mouse and outside the slim panel; name with the sung line's note; the row itself
`LanesHit::PartSelect`) with a lane chip at the right (the lane's `badge`, or a dim dash on no
lane; `LanesHit::PartLane`).
*New lane* shows the badge of the letter it would take (`LanesView::free`), and is drawn disabled,
taking no click, with six lanes. With no lane, a line says to put a part on one. The Layout bar,
its row heights and Equal boxes, and the 4 × 4 picker are gone from the panel. Its header has
*Arrange* (`Glyph::Arrange`, `LanesHit::Arrange`), lit while `LanesView::arranging`, and dim,
taking no click, with fewer than two lanes unless arranging, where it is how to stop.

**Every choice of a named value is a `ListPopup<LanesHit>`** (`LanesView::list`, a `LanesList`),
hung from the button that opened it (the rows record each such button's rect as they are laid
out, scrolled with them; a list whose button is not laid out, such as a folded lane's *Add a
part*, does not open) and kept inside the panel's column over the whole area, so a panel ended
short over the notes still has room for it. While it is open, `hit` asks it first, as the old
pickers were asked: an item, nothing on a heading or a disabled item, `LanesHit::ListClose` off
it; nothing under it lights. `list_items` builds the rows: `Settings` a row per setting
(`settings_of`: what it shows, not on a dedicated lane (`LaneLine::dedicated`, `LaneShows::dedicated`:
chords with no part, or lyrics); for a lane of chords where they come from, what they are drawn as,
the bass on keys or a staff, the clef on a staff; for a lane of notes what it is drawn as, keys or
a staff (`LaneInstrument::NOTES`), the clef on a staff (`LaneClef::ALL`, with *Grand*), and the
drums' split with a drum part on it), each with its value as the detail and a "›",
then *Rename* and *Remove lane*; `Setting` that setting's values under a heading naming it, the
current one checked, *Shows* only *Notes* and *Chords* (no lane turns to lyrics), *Chart* only with
a chart;
`AddPart` the parts not on the lane (`Lead::Number` in the part's color, the lane it is on as the
detail), each `LanesHit::PutPart` onto it; `NewLane` the parts (a part alone on its lane disabled,
as `Lanes::put_on_new` refuses it), *Chords*, and *Lyrics* while the song has lyrics and no lane
has them, each `LanesHit::NewLaneWith`; `PartLane` *No lane* first, then every lane (`Lead::Badge`,
its name or what it shows, checked when the part is on it, a dedicated lane left out),
then *New lane* with the free letter's badge (disabled with six lanes, or for a part alone on its lane).

**The lettered lanes stand in a layout of boxes** ([the
decision](../decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two)).
`layout::Layout` (`layout.rs`, pure, no SDL) is a tree: a leaf is a lane's `Letter`, a split two
nodes `Across` (`|`, side by side) or `Down` (`/`, one over the other) at a ratio. `add` halves the
largest box along its longer side (ties to the box just before the new lane's place in reading
order, then the one just after, then the first), then `relabel`s the leaves in the old reading
order with the new letter inserted before the first later letter, so letter order stays letter
order and only lanes between the box halved and that place move, `remove` lets the sibling take the parent's place, `rects` lays it out over an area with
a box that shows no lane closed up (so a hidden lane, and a gone one the tree keeps, come back
where they were), `dividers` gives each split that shows a lane on both sides (ids in preorder,
stable while the tree keeps its shape), `drag` sets a ratio from the pointer snapped to `SNAPS`
(¼ ⅓ ½ ⅔ ¾) and kept off the edges, `dock` and `swap` move a lane, `drop_at` finds the box under
a pointer and its edge or middle (the inner 40%), `shapes` lists the shapes offered for some
letters and `same_shape` compares two whatever their ratios, and `to_text`/`parse` are the text
form views and `--layout` keep, `A:40|(B/(C|D))`. `Shown::layout` hands it to the screen: in
lettered mode (`lanes_on`) off All parts, `Screen::lane_boxes` lays the lanes shown out with
`rects` over `boxes_area` (the stage under the lyrics row, and under Arrange's bar),
`Screen::BOX_GAP` apart, and `draw_boxes` draws each box as a row of that one lane
(`box_shown`, a `row_shown` with no layout of its own), its keys stretched to fill the box
(`box_stretch`, capped at `STRETCH_WHITE_SHARE` of their height, never under `view::WHITE_FOR_LETTER`, and centered, as Pocket's were), one lyrics row across the
top. A lane is shown when `lanes_on` has it and it is not hidden, the app's `Lanes::shown`, so the
boxes are the ones the app arranges and fits the lookahead to; not `lanes_kept`'s lanes, which
with no lane shown keep lane A standing empty, drawn on its own in no box (it once got a box
when A had gone, its box kept for a comeback, and every other lane was hidden).
`Screen::layout_area` and `lane_boxes_drawn` keep what the last frame laid out, in the
stage's own pixels, for the app's hit tests; `Screen::DIVIDER_SLOP` is how far either side of a
divider's gap a press still grabs it, in points.

**Arrange** is `Shown::arrange`, a `screen::Arrange` (the lane dragged and the pointer, the
`layout::Drop` target): a bar across the top of the stage with a hint, *Shapes* and *Done*
(`arrange_bar_layout`), each box dimmed with its lane's badge and name large in its middle
(`draw_arrange`), the target's edge strip or whole box lit in the dragged lane's color, and the
badge following the pointer (`draw_ghost`). `Screen::arrange_hit` answers a press (`ArrangeHit`:
*Shapes*, *Done*, or a lane's box, the whole box being its handle) and `arrange_button` where one
was drawn, to hang the list of shapes from. That list is a `ListPopup` whose items lead with
`list_popup::Lead::Shape`, a small picture of the boxes in unit rects in their letters' colors.
The bar and the dimmed boxes are free functions the screen calls (`arrange_bar`,
`draw_arrange_boxes`, `draw_arrange_ghost`), so the app's remote draws Arrange the same way over
its empty boxes.

**A lane's box with no song in it** is `draw_lane_box`: the remote's Stage, which has the app's
lanes but none of its notes (the [remote](remote.md#the-stage-lanes-and-parts)). It fills the box
in `theme::STAGE` and labels it with `draw_lane_number`, the screen's own, from a `LaneBox` (the
letter or the every lane's "0", the name or the name being typed, what the lane shows, the parts
pictured, the hourglass, the "⋯") and returns a `LaneBoxSpots` of where it drew the label, the
pictures, the "⋯" and the hourglass. `draw_lane_number` takes the box's left and right edges, not
the keyboard, for that. `PartKind::name` and `from_name` are the kinds' names in `PartDto.kind`.

**A compact screen's Lanes sheet is the same panel laid out as a sheet** (`LanesLayout::sheet`, beside
`LanesLayout::new`; both are `LanesLayout::lay` over a private `Host`). The sheet is at the right
of the area, as wide as `Sheet::MOST_PT` or the area, always over the notes; its header is the
name and Close alone (`lay_out_header` returns early for it); `list_items` leaves out *Rename*
there; and a `LanesSheet` with a shape (`Layout::picture`, the layout's boxes in unit rects) puts a
*Shape* chip at the right of *New lane*'s row, its word and the shape drawn by `list_popup`'s
`lay_shape`, answering `LanesHit::Arrange`. `LanesLayout::shape_button` is where it lies, for
the app to hang its list of shapes from (`App::compact_shapes_list`): the app keeps that list,
and the panel adds no hit for it, so the app's `match` over `LanesHit` and its `LanesView` stay
as they were.

**Rows of lanes take shares of the height.** `Grid` holds a share a row in percent (all 0 while
even, which is how it starts and what it is saved as), kept to `MIN_SHARE` and summing to 100;
`Grid::step_share` moves one row and the others give or take in proportion, `Grid::with_divider`
moves the room between two rows and only those two. `Screen::row_rects` lays the rows out by
`Grid::fractions`, and `draw_lanes` keeps the rects it drew in `Screen::row_spots`, so
`Screen::row_divider_hit` finds the room between two of them and `Screen::row_divider_at` says
where a pointer lies down the pair. The app no longer drags them, nor keeps row heights: since it
keeps lanes by letter it gives the screen `Grid::default()`, its lanes standing side by side.

**Equal boxes.** `Grid::equal` says every lane is a box of one width; it rides along every change
of shape. `Screen::stage` then lays the lanes out with `lay_out_boxes` instead of
`lay_out_lanes`: `Grid::across` cells fill the width, each lane takes one with
`Keyboard::within`, and fewer lanes are centered. A row of lanes is handed a one-row grid as wide
as the widest row (`row_shown`), so a short row's boxes match a full row's. With auto-fit the
boards still blend between two layouts, which with boxes differ only in their keys.

The panel always fits the window, within limits. `PartsLayout::density` picks the roomiest
`Density` whose rows fit the body: `Full` (two lines a part: the name's, the lane chip at its
right, and Solo and Mute with their words under it) or `Compact` (one line, Solo, Mute and the lane
chip as pictures at its right). Both are as wide (360 points with a mouse, 400 on a touch screen,
never more than 60% of the window), so the panel keeps its width as parts come and go; past
`Compact` the rows scroll (`max_scroll`, `scroll_to` to keep a part in view). With
`PartsView::timelines` (G) each row lays its part's timeline (`Screen::timelines`, 96 stretches of
how busily it plays) under the name as a `Kind::Bars` widget, pushed before the name's label so the
layer draws the name over it: from where the name starts to the left of the row's buttons, the
part's color mixed toward `theme::STAGE`, dimmer for a part muted (`parts::timeline`, which the
Lanes panel's rows call too, from `LanesView::timelines`, from the name to the lane chip; `None` on
Pocket's sheet). The Views button is on the Lanes
panel, `lanes.rs`, as `LanesHit::Views` in the header left of Open every, its picture
(`Glyph::Views`) alone. Left of Views is Edit (`LanesHit::Edit`, `Glyph::Rename`, lit while
`LanesView::editing`; a dim picture with no lane, when `lanes::editing` holds anyway), and on
Pocket's sheet it is left of Close. Out of editing, `Rows` lays out no lane's +, no *New lane*
and no parts on no lane; the sheet's *Shape* gets a row of its own. After the parts on no lane,
`Rows::shows_row` lays a row for each of `lanes::unshown` (the chords while no lane shows them,
the lyrics while the song has them and no lane does): `shows_mark`'s square and picture
(`Glyph::Chords` on `CHORD_BLUE`, `Glyph::Lyrics` on `NOTE_INK`), the word, and a chip answering
`LanesHit::NewLaneWith`. *New lane*'s list leads the same two with `Lead::Glyph`. The Parts panel's header has the title, Color by
(`PartsHit::ColorsOpen`, `Glyph::Colors`), whose `PartsList::Colors` hangs from the header
(`list_popup` finds its anchor in the chrome, not the rows) and answers `PartsHit::Scheme`, and
Close. The part timelines are the View panel's switch (`ControlHit::PartTimelines`).
A width button (`PartsHit::Slim`, `Glyph::Narrower` or `Glyph::Wider`) sits beside Close.
`PartsView::slim` lays out the slim panel (270 or 340 points, never `Full`; `SLIM_AT_FIRST` makes
it the first run's panel on a tablet or a phone): rows of a number, light, name, the lane chip and
a "⋯" (`Glyph::More`) styled as what the part sounds like (`sound_face`: lit while soloed,
`Style::SegmentTint(theme::OFF)` while muted, plain otherwise) carrying `PartsHit::More(index)`,
which opens `PartsList::More(index)`, a `ListPopup` hung from it holding Solo and Mute
(`PartsHit::Solo`, `PartsHit::Mute`), each checked while on; every row is the same height. The
name is no button, so a click on it falls through to the row's own `PartsHit::Select`. Then the
Chord part group, Reset as its picture (`Glyph::Restart`), and the header's own four buttons. By
channel is the View panel's (`PanelState::by_channel`, the last row of its *Lanes and grid*,
answering `ControlHit::ByChannel`; `None` for a loose file). A right-click on the "⋯", or a long
press on it, is `App::toggle_solo` instead: `App::parts_right_click` takes `PartsHit::More`, and
`App::long_press` asks the panel for its hit before the screen under it, so a press on any other
row does nothing rather than reaching Show every part.
`SidePanelLayout::new`, `PartsLayout::new` and `LanesLayout::new` lay a panel beside the stage, never over it (`SidePanel::at_right` with `over` false); only Pocket's sheets lie over the notes. All parts is the app's `Loaded::play_all`, a boolean toggle between the whole-song view and the selected lanes; assigning the first played part (from 0 played parts) turns `play_all` off automatically. `Loaded::shown`
sets `Shown::every` and passes no played parts while `play_all` is on, and `Screen` draws All parts alone across the whole stage, on warm backgrounds (`Screen::draw` sets `every_tint`, read by `stage_color` and `gap_color` for `EVERY_STAGE` and `EVERY_GAP`, since a grid's boxes get `every: false` from `cell_shown`; `EVERY_BACK` behind its notes is warm too) (never beside player lanes or the lyrics lane): `lanes_kept` returns no player lanes, `Place::of` sets `count = 0`, `sort_notes` puts every melodic part on the every lane, and `draw_notes` paints it in `Scheme::Part` whatever `Shown::scheme` says (as `cell_shown` does for each box of the grid), so the scheme chosen colors only the parts' own lanes.

**The grid** (`Shown::every_grid`, the app's `App::every_grid`) replaces the single every lane
across the whole stage: `Screen::grid_groups` gives each part with melodic notes a box of its own,
in `GRID_ORDER` by `PartKind` (`Screen::part_kinds`, from each part's program, kept by `for_song`)
and within a kind by part number, which is the Parts panel's order; `Screen::grid_cells` places
them, and `grid_rects` lays the boxes out
in whole pixels. `Screen::grid_layout` settles the shape in the stage width and
then trims the width to what the boxes' keys need (`grid_box_width` against `max_white`), centering
the grid with `GridLayout::left`; `grid_area` is the room left under the lyrics row and over the grid's
own row of pads. A box's keys are shorter than a stage's (`grid_keys_h`, held in `keys_h_set`
while the box is drawn), and a white key is capped against them (`max_white`), so a short box
keeps its notes falling. `draw_grid` draws the lyrics row once, then each box as a stage of its own:
`draw_stage` in a viewport of the box with `cell_shown`, the box's parts played on one lane,
with no lyrics or held chord, so a box gets its own keys and auto-fit from the same code as a
lane. A box's label (`LaneLabel::chip`, from `Screen::grid_chip`) is its part's name as
`Chip::Over`, cut by `fit_name` to leave its picture room in the box's width (`LABEL_PAD`, as
`draw_lane_number` lays a label out), or for the drums' box its kind's name (`screen-grid-drums`)
on a chip, and is not named by a click. `Chip::Over` has no chip: `draw_outlined` draws the words
over a dark copy of them a pixel off each way, and the label's band is `FAINT_BAND` (100 of 255)
rather than a lane's 190, so the notes show through; `note_spots` are moved from the box's pixels to the
stage's, and `pad_hit` finds the box first; `box_spots` keeps each box's falling area and parts for `grid_box_hit`. The box holding `Overlay::parts_cursor` is framed by
`draw_inner_frame`.

**The drums' box** (`Shown::grid_drums`, the app's `App::grid_drums`, `DisplaySettings::grid_drums`):
`grid_groups` takes the `Shown` and, with it on, puts the parts with drum notes and no melodic note
in the `PartKind::Drums` group, last in `GRID_ORDER`, whatever kind they are named. Nothing else
is special: `cell_shown` plays only those parts, so `lane_kinds` makes the box a `LaneKind::Drums`
and `draw_stage` draws its thirteen tracks as on a lane of drums, and `pad_hit` reaches its pads
through the box like any other hit. Its width is the grid's `box_w`, as `grid_box_width` gives a
group with no melodic keys the empty lane's octave. Two things change inside a box, for any lane of
drums: its pads are drawn by `draw_pads_band` (name or picture, no stripe) rather than
`draw_pads`, as they are as short as a box's keys; and, in a box or a row of lanes, a lane of drums
is framed inside its edges after its pads (`draw_inner_frame`), as its tracks take the whole width
and a frame outside them fell off the box. `grid_shows` counts the drums' box, so one melodic part
and drums is a grid of two. A compact screen draws All parts with no grid (`every_grid` off), so
the drums are never a box of their own there.

**A family alone in the grid** (`Shown::grid_only`): `grid_groups` keeps only the parts it marks,
and `grid_pads_row` draws no row of pads under them. The app sets it to the family's parts when
`App::family_grid` says the family is drawn as a grid (see [the app's
note](app.md)); `Screen::grid_parts_of` counts a family's parts with melodic notes for it, since a
family of one would be a grid of one box, which the app draws as one lane instead.

**Rows of lanes** (`Shown::grid`, the app's `App::lanes_grid`, read through `App::shape`) are
the
same trick as the boxes, over the lanes rather than the kinds. `Screen::draw_lanes` stands
between `draw` and `draw_stage`: `lane_rows` chunks the lanes kept
and returns `None` while they fit one row, which
draws as before. A grid of one row (`Grid::default`, which the full app passes while its lettered
lanes stand in one row) is never wrapped: every lane kept, up to six, stands on it, each as wide
as its keys; only a grid of two rows or more puts lanes past it on rows as long as its last. Otherwise it fills the room between the rows in `GRID_GAP_COLOR`, draws the
lyrics row once across the top, and draws each row in a viewport of its own with `row_shown`.
`row_parts` plays only the parts on the row's lanes and moves every other part to the row's
first lane, and `row_shown` sets `Shown::of_row` to the row's own lanes, so `lanes_kept`
inside the row drops the other rows' lanes, keeps this row's empty ones and gives each of them
its own number, color and name; `row_rects` gives the rows an even share of the height
under the lyrics row, `ROW_GAP` apart. The lyrics go to the row holding the lane they have to
themselves (`lyrics_alone`), and otherwise to no row, since `draw_lanes` draws their row itself. `draw_stage`'s last argument is `Inside`: a whole stage
keeps the lyrics row and labels each lane, a `Box` has its kind's label, a `Row` neither. Spots
are moved from the row's pixels to the stage's, `draw_lane_labels` adds to the labels rather
than clearing them (`draw` clears them each frame), and `pad_hit` finds the row first.
`box_lookahead` shortens a row's lookahead as it does a box's.

A lane of drums takes a row like any other and falls in it. The lanes of a row, and of a box
of the grid, are framed by `draw_lane_frame` in `ROW_LANE_FRAME`, from the top of the stage to
its foot, keys included. The line notes reach and the hit line are drawn span by span, over the
keyboards drawn and the lanes of drums' tracks (`Stage::strips`) rather than across the whole
width.

In the Parts panel, `grid_bar` lays the bar out into `PartsLayout::head`, a layer of its own under
the header: the *Grid* label, and right of it a `Style::Plain` chip carrying `PartsHit::GridOpen`,
on which the shape is drawn small (`chip_cell`, `chip_gap`, `chip_side`; a lit cell is
`theme::ACCENT`, the rest `theme::LINE`). The bar is a line high (`lanes_h`), and the rows are
laid out under it and clipped to `PartsLayout::body`, which starts below it, so the bar stays where
it is while they scroll and `content_h` counts only the rows.

`PartsView::grid_open` opens the picker: `picker` lays `GRID_SIDE` cells a side
(`grid_cell`, `grid_gap`, `grid_side`; a cell is 32 points on a touch screen, where it is tapped,
and 16 under a mouse) on a `theme::RAISED` box hung under the chip and kept inside the panel, into
**The grid itself** is `pm_display::Grid` (`grid.rs`), with `GRID_SIDE = 4` (16 cells,
`Screen::MAX_LANES = 16`). `Grid::from_active(&[u8])` (and `Grid::from_mask(u16)`) builds the
compacted row counts directly from the active cell indices `0..15`, omitting empty rows so sparse
cells behave identically to packed cells in the same rows (`[0, 3]` → `[2]`, `[0, 12]` → `[1, 1]`).
`Grid::of(count, across)` stays for the screen's tests. The app's
Stage passes `Grid::default()` with `lanes = Letter::COUNT`, `lanes_on` and their layout, so the
screen stands the lanes in their boxes; with no layout (`None`) they would stand side by side on
one row, each as wide as its keys. It no longer keeps row heights or Equal boxes (their settings fields are
gone, and an old settings file that has them still loads). The app knows `Grid` as `LaneGrid`,
since `Grid` there is the song browser's.

Each picture in a lane's label is an `Icon` (the part's number, its kind, its ink, and its
corner mark, a `Corner`: `on_lane`, the lane's color for a part played, set only in All parts'
boxes and `every_icons`, with the lane's letter where the lanes are lettered; `corner_square`
places it, and the letter is drawn in it, in `Letter::INK` with the tiny font, only where the
square is `CORNER_LETTER_MIN` (9) pixels or more across (`corner_letter`));
`draw_lane_number` returns where it drew each, kept in `Screen::icon_spots` (moved to the stage's
pixels for a box) for `Screen::icon_hit`, which the app checks before `lane_label_hit` and
answers as a click on the part's notes (`App::show_part`). Auto-fit keeps the sections of up to `FITTED_KEPT`
choices of parts, as the boxes ask for theirs every frame. With `Shown::grid_speed`,
`box_lookahead` shortens a box's lookahead by its falling area against the stage's;
`draw_grid` sets it in `Screen::box_lookahead_us` around the box's `draw_stage`, and every reader
of the lookahead goes through `Screen::lookahead`, a row of lanes included. Auto-fit's sections
are kept by lookahead too. A click is a `PartsHit`, worked out from the same
layout that draws it.

## Words

`words.rs` holds the screen's own Fluent catalogs (`i18n/en.ftl`, `i18n/pt-BR.ftl`): the song
frame's and the side panels' and the Parts panel's words, the drums' names, the
color schemes, the keys sheet's footer, the browser's search hint and unplayable mark, and why no font
loaded (`FontProblem::said`). The crate holds no locale: `Overlay::locale`, `BrowserView::locale`
and `HelpSheet::locale` say which catalog a frame is drawn in, and everything else arrives already
worded by the app. A width measured for a layout is measured on the words drawn, so a longer
translation moves the layout with it. A compact screen's Lanes sheet is the Lanes panel's own code
(`LanesLayout::sheet`), so its words are this catalog's; its `lanes-shape` names the *Shape*
button. The tests that every catalog key is asked for read only quoted keys of lowercase letters
and dashes, so a key is spelled that way: the staff play line's values are
`panel-staff-line-quarter` and so on, not `-25`.

## The list to pick from

`Overlay::choices` (`ChoiceList`: a heading, the lines, the selected line, the current one and a
hint) draws a box over the middle of the falling area, on top of everything, for the MIDI ports
and the languages. `BrowserView::choices` draws one over the browser, and `browser_choice_hit`
finds a click on it there.
`ChoiceLayout` lays it out with no drawing: as wide as its longest line (at most 80% of the
window), each line at least the touch target high on a touch screen, as many lines as fit, scrolled to keep the selected line in view, so the app keeps only
which line is selected. `Screen::choice_hit` gives `ChoiceHit::Item(line)`, `Inside` (the heading
or the hint) or `Outside`.

Its `qr` puts a QR code under the heading, as large as the room the lines leave, and `picture` a
camera's picture there instead. `beside` (`QrBeside`, 2026-12-14) adds a second code and a caption
under each, for the address card's page and remote codes: `pair_layout` sets them side by side or
one over the other, whichever leaves them larger, in white squares of one side so the captions line
up, each code in whole-pixel modules centered in its square.

## The list under a button

`list_popup::ListPopup` is the list a button opens to pick one of several named values
([the decision](../decisions/interface.md#a-choice-of-more-than-two-values-opens-a-list)): a
lane's settings, a part's lane, the chord part. The panel that opens it hands it its rows
(`ListItem`: a `Heading`, dim and small, or an `Item` with its words, a dim `detail` at the right,
a `Lead` before the words, `checked`, `enabled`, `more` and its hit), the button it hangs from,
the room it must stay in, what a click off it means, and how far it is scrolled. It is laid out
with no drawing, as everything else, into two `Layer`s: the box (a soft shadow, the raised fill
and its edge) and the rows, scrolled and drawn clipped to the box's body, so a row scrolled out of
it neither shows nor takes a click.

- **Placed by its anchor**: under the button, its left edge on the button's; above it when it fits
  there and not under; else on the roomier side, cut to it, while that shows a few rows; else over
  the button. Always inside the room given, never taller than it.
- **Sized by its rows**: as wide as its widest row and at least as wide as the button, cut to the
  room (words then end in an ellipsis, a detail keeping at least half the room). An item is the
  touch target high on a touch screen or a television, compact with a mouse; a heading is compact.
- **Every row keeps the check mark's column** (`Glyph::Check`, in the accent), and the leads'
  column once any item has a lead, so the words line up whichever rows are checked or led. A
  lead is a lane's badge or a part's number on a square in its color; `more` puts a "›" at the
  right, for a row that opens another list.
- **Hits**: `ListPopup::hit` gives an item's hit inside the box, `None` on a heading, a disabled
  item (drawn faded toward the box's fill) or the padding, and the close hit anywhere off it;
  `covers` tells the panel under it to leave the pointer alone. `max_scroll` and the clamped
  `scroll` let the app keep only the offset.

`list_popup::badge` lays out **a lane's letter badge**, the one way a lane's letter is drawn
([the decision](../decisions/display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter)):
the largest square the rect holds, rounded, filled in `Letter::color`, the letter centered in
`Letter::INK`. The letter's size follows the square's (`badge_size`: large from 30 points, small
from 17, tiny under), so a chip a few points high still reads. The `widgets` example draws the
badges and an open list.

## The keys sheet

`Overlay::help` (`HelpSheet`: a title, `HelpSection`s of `(keys, words)`, and the page shown) is
drawn over the screen below the title, in the font's full size. The `help` module lays it out with
no drawing (`HelpLayout`), so a click is found from the layout that draws it: one column is as
wide as the widest keys plus the widest words, as many lanes as the width holds (at most four),
and as many rows as the height holds. Sections flow down the lanes; a section starts a new
column unless its heading and three of its keys fit, one carried on into the next column has
its heading repeated there, marked "(more)" in the sheet's language, and never carries one key on alone. What does not fit goes on further pages. Words too wide for
their column wrap onto the rows under their key, kept in one column, and the footer's hints wrap
between hints (`ui::wrap_hints`, as the song list's footer), so a narrow window cuts nothing. The panel
takes the most lanes and rows of any page, so it keeps its size as the pages turn.
`Screen::help_pages` says how many pages a frame size gives, for the app to turn them round, and
`Screen::help_hit` whether a click is on the sheet. The app fills the
sheet (`keys_sheet`), with
the MIDI section only with the `midi` feature, and `--keys PAGE` opens it at that page over the
song given, at the start and in a screenshot.

## The color guide

`Overlay::color_guide` (`ColorGuide`: the scheme in use, softer or not, and the language) is
drawn over the screen in the keys sheet's area (`Screen::help_area`) by the `color_guide` module:
`GuideLayout::new` sizes it from the text and the area with no drawing (twelve key swatches across,
at most `SWATCH_MOST` each), and `draw` draws the sections, pitch, part and octave, each headed by
its scheme's label and marked in the accent where it is the scheme in use, then the chords' blue
(`CHORD_BLUE`, the one `CHORD_KEY` and the Parts panel's chord mark use). Its colors come from
`color` as the notes' do, through `color::soften`, so it matches the screen. The app
opens it (Shift+H, the View panel's button), closes it on Esc, H or a click, and swallows other keys
while it is open; `--color-guide` opens it over the song given, at the start and in a screenshot.

## The Licenses page

`LicensesPage` (the `licenses` module) covers the whole window of either screen, and the app hands it
every key, click, wheel and finger while it is open (`licenses.rs` of the app). Its texts are
`assets/licenses.txt`, which `tools/licenses/licenses.py` writes
([the decision](../decisions/distribution.md#the-app-shows-the-licenses-of-what-it-carries)); the
credit of the recommended sound bank is in the Fluent catalogs.

One row is open at a time. The texts are some 300 KB, so only the open one is broken into lines, once
for a width, and a frame lays out only the rows and lines in sight. The line breaks that only fit a
text to a page are taken out first (`unwrapped`), so it fits a phone. The open row stays at the top
while its text scrolls. `--licenses` opens the page at the start and in a screenshot.

## Text

`Text`, in `pm-ui`, draws in a real font with SDL3_ttf, found by `Text::system`: the font the app
prefers (`PM_FONT`, through `pm_display::text::system`), then Segoe UI, Arial
or Tahoma on Windows, Helvetica or Arial on macOS, DejaVu Sans or Noto Sans on Linux. The font is
loaded twice, at the size asked and at 0.7 of it as `Text::small`, which the frame and the panels
use; with no font, the small size is the debug font at scale 1. A string the font
cannot render is drawn in the debug font instead, and with no font at all every string is.

**Kerning is off on every face.** SDL3_ttf 3.2.2 without HarfBuzz moves the second glyph of a
kerned pair but not the pen, so the glyph after the pair keeps its unkerned place: DejaVu Sans,
the iPad's font, drew "Type" as "Ty pe" (2026-12-02). Helvetica, the Mac's, kerns no pair that
showed it. HarfBuzz, which kerns correctly, stays off for the Windows link.

**Each size keeps the strings it has drawn as textures** (`Rendered`, KaraokeMachine's `TextCache`
cut down), keyed by the words and the color, up to four megapixels, the least recently wanted
dropped first. Rendering and uploading every string again on every frame made an iPad's screen
stutter, and KaraokeMachine measured the upload as two thirds of that cost. The textures outlive a
borrow of the renderer through sdl3's `unsafe_textures` feature, so they are freed by hand: on
eviction, while drawing, and by the renderer itself when the app ends.

**The stage draws its shapes first and its names after** (`pm_ui::DebugTexts`, `pm_ui::Shapes`). SDL's
OpenGL ES renderer joins draws in a row into one driver call only while they share a texture, a
blend mode, a viewport and a clip; lines are calls of their own. A note's name right after the note,
and outlines drawn as lines, broke every run. So `PianoRoll`, `DrumTracks` and the keyboard add
their boxes to one `Shapes` (a box and its edge as two rectangles, `Shapes::framed`), draw it in
one call, then draw the names they gathered with `queue_label` and `queue_octave`, one run per
scale, then a part's fade with one change of the blend mode. The screenshots stayed the same pixel
for pixel. `Shapes` and `DebugTexts` keep their buffers between frames.

**A layer of widgets draws its shapes first and its words after** (`pm_ui::Layer::draw`), for the
same reason: each button drew its fill and then its words, so every button broke the run. The
layer adds every widget's shapes to one `Shapes` (bars included) and gathers its words; a widget
with a shape that would lie over words already gathered draws what is gathered first, so a widget
laid over others still covers them. Every panel's screenshot stayed the same pixel for pixel
(2026-12-05). Each string is still its own texture, so the words remain one draw call each.

Behind each face stand up to four system fonts for other scripts (`FALLBACK_CANDIDATES`, from
KaraokeMachine's `km-display`): MS Gothic or Yu Gothic, Malgun Gothic, Microsoft YaHei and
Leelawadee UI on Windows; Hiragino, Arial Unicode or Apple SD Gothic Neo on macOS; Noto Sans CJK on
Linux. `pick_fallbacks` takes a file only for a script none taken before it draws. Each is opened at
the face's size and attached with SDL3_ttf's `TTF_AddFallbackFont` before the face draws anything
(its glyph cache would keep a missing-glyph box otherwise); SDL3_ttf then draws and measures each
character in the first face that has it. The call goes through `sdl3`'s safe
`Font::add_fallback_font` (raw FFI until `sdl3` 0.23); `Text::fallbacks` owns the faces, and
SDL3_ttf takes a face out of every fallback list when it is closed. A whole `--screenshot` run with
all four attached takes 0.3 s.

SDL3_ttf's vendored HarfBuzz and plutosvg are turned off (`sdl3-ttf-sys` features
`no-sdlttf-harfbuzz`, `no-sdlttf-plutosvg`), as in KaraokeMachine: on MSVC they compile against the
debug C runtime and break the link. Complex-script shaping and SVG glyphs are not needed.

## The song list

`browser` only lays out and draws; the app owns the state.

- `BrowserLayout::new(text, frame, back)` lays out, with no drawing, what does not change from
  frame to frame (`BrowserFrame`: the window, the scale, the packages' names): a title row as the
  song screen's is high, with "Back to the song" at the right while one is open, the search field,
  the filters (`SongFilter`: All, Recent, one per package, the folder of loose files when one is
  open (`BrowserFrame::folder` names it), then a thin rule and one per
  favorites folder with a star; `BrowserFrame::packages` and `folders` name them) as chips that wrap onto
  more lines when they do not fit. Past `CHIP_LINES` (2) lines the packages are one chip
  (`BrowserHit::Packages`), and then the folders too (`BrowserHit::FavoriteFolders`), when there
  is more than one of them; such a chip names what `BrowserFrame::filter` chose through it, and
  `pm-machine-core`'s `song_filter::FilterList` is the list it opens. Then the grid and table buttons (`BrowserHit::Table`, with
  `BrowserFrame::table` saying which shows) at the right of the filters' first line, and the songs.
  The title row also carries "Open a file" and "Folder" (`BrowserHit::OpenFile` and `Folders`,
  each shown when `BrowserFrame::open_file` / `open_folder` says so), and at its right end
  "Leave" (`BrowserHit::Leave`, `BrowserFrame::leave`), which only the remote's list of another
  app's songs offers ([remote.md](remote.md#the-song-list)).
  As a table they are one column of lines (`columns` gives the title, artist, play, sing, length
  and parts lanes), under a line naming the lanes. The songs lie in as many lanes as fit 340
  points each (`cols`) and as many whole lines as fit (`rows`); each row is at least the touch
  target high. `hit(count, x, y)` gives a `BrowserHit`: the search field, its clear cross, a
  filter, a song or its star by its place in view, or Back.
- **The songs scroll by the pixel** (2026-12-15). `BrowserFrame::scrolled` is the share of the
  first line in view scrolled out at the top (`pm-machine-core`'s `Browser::part`, beside
  `first`): the cells move up by it, a line more is laid out (`shown`, against `in_view`), and the
  songs are a layer of their own drawn clipped to the whole lines' room (`songs_clip`), so the top
  line is cut and the next one shows cut at the bottom; a press outside that room hits no song.
  At rest (`scrolled` 0) it draws exactly as before. The thumb follows the share
  (`thumb`), and `scroll_line_at` gives a share of a line, so dragging the bar moves the songs
  smoothly too. The app makes the song list's drag line a pixel, as a panel's, and divides by
  `row_height` (`App::drag_scroll`); the wheel's `y` goes in unrounded, a trackpad's share of a
  step included.
- `draw_browser(canvas, text, (layout, locale), view)`: `BrowserView` gives the query, whether its
  caret shows, the filter chosen (its chip lit), the songs in view (`BrowserRow`: title, artist,
  length, how many parts, whether starred, a `problem` when it was found unplayable, and its two
  scores, `play` and `sing`, each `None` until known), the
  selected one, the subtitle, what to say when no song shows, the footer and the messages, drawn
  over the bottom of the list. A row has a cover in a color from its title with its first letter
  or digit, the title over the artist, and at the right the scores over the length over the parts
  (`scores` words the line, which is left out while neither score is known), and the star. A
  song found unplayable is drawn dimmed and marked "Unplayable", with the reason when selected.
