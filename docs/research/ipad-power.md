# Power use on the iPad

> A research note: findings, not commitments. See [`README.md`](README.md).

The iPad app drains the battery quickly while a song plays. This note records what was measured,
what has been changed because of it, and what is left to try. Each point says whether it was
**measured** (Instruments on an iPad (6th generation, A10), iOS 17), **read in code** (ours or
SDL's), or **inferred**.

## How it was measured

- **Measured**: Instruments' Time Profiler records the iPad with `--all-processes`. Attaching to
  the app by name or process id fails. The recording stops after about one second ("Device got
  disconnected"), so each measurement is several one-second recordings of the same scene.
- **Measured**: Instruments sees the iPad only after a `devicectl` call made just before it, such
  as `xcrun devicectl device info processes --device <id>`.
- **Measured**: `xctrace symbolicate` finds no dSYM for the app. `atos -o <the built app's
  binary> -l <load address>` names the app's frames. The load address is in the trace's `binary`
  element for `PianoMachine`.
- **Measured**: one-second recordings of a playing song vary by about a fifth with what the song
  plays at that moment. Compare builds over five or six recordings each, on the same song, with the
  same panels open, from the start.
- **Measured**: `RUST_LOG=info,pianomachine::frames=debug` logs the frame rate and the longest
  frame every five seconds. `devicectl device process launch --console -e '{...}'` streams it.
- What follows counts **samples a second**. On one core, 1,000 samples a second is the core fully
  busy, so 200 is about 20% of a core.

## Where the time went, and what was done

All figures are from one song (a dense pop arrangement on the Colombo bank) with the Parts panel
open, while the song plays.

| Step | Main thread | `SDL_RenderPresent` | Change |
|---|---|---|---|
| Before | 219 | 115 | |
| Names after shapes on the stage | 185 | 78 | [#16](https://github.com/rrgmc/pianomachine/pull/16) |
| One triangle buffer, two rectangles a box | about 199 | about 85 | #16, within the noise |
| Shapes before words in every panel | about 165 | about 63 | [#18](https://github.com/rrgmc/pianomachine/pull/18), 2.3 s of recordings only |

- **Measured, before any change**: while paused and on the song list, the app cost as much as
  while playing (about 15% of a core). The loop drew sixty frames a second whatever happened.
  [#13](https://github.com/rrgmc/pianomachine/pull/13) draws only when the screen may have changed;
  idle cost fell to about 1% (see `pacing.rs` and [the app notes](../architecture/app.md)).
- **Measured**: about half the main thread was `SDL_RenderPresent`, the OpenGL ES driver running
  the frame's commands. **Read in SDL** (`SDL_render_gles2.c`, `GLES2_RunCommandQueue`): draws in a
  row join into one driver call only while they share a texture, a blend mode, a viewport and a
  clip; lines never join with triangles. Each note and its name, each key and its name, each
  button and its words broke the run. #16 and #18 put shapes first and words after; see
  [the display notes](../architecture/display.md).
- **Measured**: a new vertex buffer for each button and picture was about a tenth of the main
  thread (`RawVec<Vertex>::grow_one`). The buffers are kept now (`pm_ui::shapes::kept_vertices`).
- **Measured**: the audio thread (the synthesizer) costs 0.5–5% of a core, depending on the song.
  It is `rustysynth` itself, nothing around it.
- **Measured**: Metal, tried after #16 and before #18, cost about twice OpenGL ES in
  `SDL_RenderPresent` (170 against 80). It held sixty frames a second and the notes fell evenly,
  but the Parts list scrolled unevenly. See [the iOS notes](../architecture/ios.md).

## Not measured

- **The GPU and the display.** Every figure above is CPU time. A full-screen app that redraws
  sixty times a second also costs GPU work and display power. **Inferred**: these may outweigh the
  CPU now, which would change what is worth doing next.
- **The battery itself.** No drain per hour was taken before or after the changes.

## What is left to try

Ordered by what each tells or saves for its cost.

1. **Measure CPU, GPU and display energy apart.** Instruments' Power Profiler template splits a
   device's energy between them. It needs no code, and its answer decides whether 3 to 5 are
   worth their risk. **Not tried**: whether it records the iPad for longer than a second, as the
   Time Profiler does not.
2. **Try Metal again.** `SDL_RENDER_DRIVER=metal` in the launch environment overrides the app's
   choice of OpenGL ES, with no new build. **Read in SDL**: Metal's cost was a new buffer at each
   switch between shapes and textures. #18 removed most of the switches that remained, so Metal may
   now match OpenGL ES. Apple deprecates OpenGL ES.
3. **Stop redrawing the panels every frame.** While a song plays, only the stage and the seek bar
   move; the side panel usually stays as it is. It could be drawn into a texture and copied each
   frame, and drawn again only when it changes. **Measured**: the Parts panel's own drawing is
   about an eighth of the main thread, before the driver's share of it. **Risk**: a panel that
   does not update when something changes, so it needs a clear rule for when to draw it again.
4. **Draw the words from a glyph atlas.** Each string is its own texture (`pm_ui::text`'s cache),
   so each is a draw call of its own. **Read** (SDL3_ttf 3.2.2's `SDL_ttf.h`):
   `TTF_CreateRendererTextEngine` draws from glyph atlas textures, so words would join into
   few calls. It touches all text drawing in `pm-ui` and must keep the fallback fonts and the
   kerning workaround (see [the display notes](../architecture/display.md)).
5. **A battery saver at 30 frames a second while playing.** **Inferred**: it halves the CPU and
   GPU cost of playback, but the notes move less smoothly. It is a product decision, so it would
   need an entry in [`docs/decisions/`](../decisions/) first.
6. **Smaller items**, each about 1–2% of a core:
   - **Skip the synthesizer while paused and silent.** **Read in code**: `rustysynth`'s reverb and
     chorus run on every block, even with no voice sounding.
   - **Remove the allocations left in a frame.** Examples: each label's fitted `String`
     (`pm_ui::widget::fit`), and the vector of named notes in `PianoRoll::draw`.

## Checking a change

- **Screenshots, pixel for pixel**: `task screenshots` draws the song screen, the Parts and
  Practice panels, and the song list. The app's `--screenshot` with `--panel lanes`, `slim`, `view`
  and `settings` covers the other panels. A change to drawing order should leave every one
  identical to master's.
- **On the iPad**: the same song, the same panels, from the start, five or six one-second
  recordings for each build. Compare the main thread, `SDL_RenderPresent` and the function changed,
  per second.
