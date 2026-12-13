# Reusable UI libraries beside `sm-ui`

> A research note: findings, not commitments. See [`README.md`](README.md).

Whether any existing Rust UI library can take over the solved parts of a native interface —
layout, hit-testing, scrolling, text editing, sliders, popups, and focus — while PianoMachine and
KaraokeMachine keep their own SDL3 drawing, `sm-text` font ladder, dark scrimmed visual design,
and Mouse / Touch / TV D-pad support. Studied 2026-12-13 from crate documentation and repository
pages, alongside `sm-ui` `v0.8.1` in `songmachine-lib`; no candidate crate was prototyped or
compiled into the app.

**Verified** means stated in the crate's own documentation or observed in this workspace's
`sm-ui` / SDL3 setup; **inferred** is what it would cost or change inside PianoMachine and
KaraokeMachine.

## What `sm-ui` already owns, and what is still manual

Both apps draw onto SDL3's 2D renderer (`Shapes` / `render_geometry` plus `SDL3_ttf` via
`sm-text`, with HarfBuzz disabled by build decision), redraw only when state changes, and run on
desktops, tablets, phones, and televisions (including Android TV, Tizen, and webOS).

- **Already shared in `sm-ui` (`v0.8.1`)** (verified): `Layer`, `Theme`, `Scale` (`Mouse`,
  `Touch`, `Tv`), `Shapes` vector glyphs, D-pad focus (`Layer::move_focus`), `TextInput`,
  `ScrollView`, `Slider`, `Tooltip`, and `PopupPicker`.
- **Still written by hand** (verified):
  1. **Geometry and responsive layout math** — computing `FRect` coordinates (`x + pad`,
     `card.w - 2.0 * pad - ...`, clamping, centering) across Mouse, Touch, and TV scales and safe
     areas.
  2. **Interaction plumbing** — drag capture, scroll physics, hover/tooltip timers, click-outside
     dismissal for popups, and keeping focused rows scrolled into view.

## 1. Layout-only ("pure theory") engines

These compute `(x, y, w, h)` boxes from a tree of constraints and never touch a renderer, font,
or window. They leave 100% of SDL3 drawing, `sm-text`, `Theme`, and headless layout tests intact.

| Crate | Model | Language / deps | Fit for `sm-ui` |
|---|---|---|---|
| **`taffy`** | CSS Flexbox, CSS Grid, and Block layout (verified) | Pure Rust, zero C deps, `no_std`-capable (verified) | **Strongest fit (inferred).** Build a `TaffyTree` using `Scale` for spacing and minimum targets, run `compute_layout`, and feed the resulting rects straight into `sm_ui::Layer`. Eliminates manual rect math across all scales and platforms with no C cross-compilation cost. |
| **`clay`** (`clay-layout` / `cobogo`) | Immediate-mode flexbox layout emitting a flat list of generic render commands — rects, borders, text, scissor clips, floating popups, scroll containers (verified) | C single-header via FFI (`clay-layout`), or pure-Rust community port (`cobogo`) (verified) | **Conceptually close (inferred)** to `sm_ui::Layer`'s flat draw list, including clip/scroll/floating-layer primitives. `clay-layout` adds a C build across Android, iOS, Tizen, and webOS; `cobogo` is much smaller and less mature than `taffy`. |
| **`morphorm`** | One-pass depth-first layout for rows, columns, and grids (verified) | Pure Rust (verified) | **Lighter model than CSS (inferred)**, but far less widely adopted than `taffy`, which already powers Servo, Bevy, Slint, Floem, and Zed. |

## 2. Renderer-agnostic UI frameworks (layout + widgets + state)

| Crate | What it does | Why it is a rough fit here |
|---|---|---|
| **`egui`** (over `SDL_RenderGeometry`) | Immediate-mode widgets, layout, and input; outputs tessellated triangles and texture deltas, themeable via `Visuals` and `Style` (verified). | Owns its own text layout and font atlas (`epaint` / `ab_glyph`) rather than `SDL3_ttf` / `sm-text` (verified). D-pad / TV spatial focus is second-class and needs add-ons or synthetic key events (verified). Immediate-mode framing fights redraw-only-on-change and pure headless layout tests, and reproducing PianoMachine's exact look means fighting default widget drawing (inferred). |
| **`RAUI`** | Explicitly renderer-agnostic: virtual widget tree, state, layout, and navigation separated from a custom renderer backend (verified). | Matches the "theory only" idea on paper, but brings a large macro/component and state-management architecture for roughly half a dozen widget types, plus a custom SDL3 bridge and TV focus rules to maintain (inferred). |
| **`Slint`, `iced`, `Masonry`** | Full retained-mode toolkits; Slint also ships a CPU software renderer that can blit into an SDL3 texture (verified). | Own the entire widget, text, styling, and event stack (verified). Sensible only if replacing the SDL3 UI wholesale; heavy when compositing lightweight panels over live falling notes, video, or lyrics across embedded TV and mobile targets (inferred). |

## 3. Targeted headless crates for specific widgets

- **Text editing (`cosmic-text`, `parley`, `ropey`)**: `cosmic-text` provides an all-in-one
  multi-line text buffer and shaper; `parley` (Linebender) provides modular rich-text layout with
  an editing helper; `ropey` is a rope buffer for large documents (verified). All three are
  **overkill for a single-line search or name field** (inferred): `cosmic-text` and `parley` pull
  in full text shaping (HarfBuzz / `harfrust`, font discovery), whereas this workspace deliberately
  keeps HarfBuzz off and already has `unicode-segmentation` and `unicode-width`. A small
  single-line `TextInput` inside `sm-ui` is cheaper and cleaner.

  State of text input in this stack (verified from `pm-machine-core` and `sm-ui` `v0.8.1`):
  - **PianoMachine today (`songmachine-lib` `v0.7.3`)**: plain `String` + `pm_machine_core::typing`
    (append at end, Backspace pops one character, Ctrl/Alt/Cmd+Backspace clears all; no cursor,
    click-to-place, selection, or clipboard).
  - **`sm-ui::TextInput` (`songmachine-lib` `v0.8.1`)**: already has a real UTF-8 cursor,
    click-in-the-middle placement (`set_cursor_at_x`), Backspace / Delete / Ctrl+Backspace (delete
    word backward), Left / Right / Ctrl+Left / Ctrl+Right, Home / End, `max_chars`, caret blink
    timing (`next_blink_in()` for on-demand rendering), and `SDL_StartTextInput` / OS keyboard
    lifecycle (`TextInputHost`).
  - **Still missing from `sm-ui::TextInput`**: text selection (`Shift+arrows`, `Ctrl/Cmd+A`, mouse
    drag-to-select, double-click word select, replacing the selection on edit), Copy / Cut / Paste
    (`Ctrl/Cmd+C/X/V` — SDL3 already provides cross-platform clipboard access via
    `video.clipboard()`), horizontal scrolling when text exceeds the field width, macOS `Command`
    modifiers (`handle_key` currently checks only `Ctrl`), and IME pre-edit composition
    (`Event::TextEditing`).
  - **Cost to close the gap (inferred)**: adding a selection anchor (`anchor: Option<usize>`), SDL3
    clipboard support, macOS `Cmd` handling, and a `scroll_x` offset inside `sm-ui::TextInput` and
    `Layer::text_field` is roughly 150–250 lines of Rust and benefits both apps with no new crate.
- **TV D-pad focus**: General-purpose Rust UI crates target mouse and keyboard first; few treat
  directional arrow navigation, OK/Back handling, popup focus trapping, and scroll-into-view as
  first-class (inferred). Having `sm-ui` compute focus directly over the laid-out rects is simpler
  and more predictable than adapting a desktop-first focus graph.

## Bearing on PianoMachine and KaraokeMachine

The trade-off is not all-or-nothing:

1. **Keep `sm-ui` as the shared widget, drawing, and D-pad focus layer** (inferred). The hard
   visual, platform, and TV-navigation constraints are already solved there, and no full Rust UI
   framework matches them without fighting the library.
2. **Do not adopt `taffy` proactively while both apps' native UIs are already working** (inferred):
   - The native SDL3 UI surface is intentionally lean (stage plus title bar, transport bar, song
     list, structured side panels, and popups), while heavier configuration and management UIs
     (Package Builder, TV admin page) live in the browser where real CSS already exists.
   - Rewriting working `pm-display` layouts (`panels.rs`, `parts.rs`, `browser.rs`, `frame.rs`,
     `list_popup.rs`) would be churn, and `layout.rs` (the binary split tree for lanes) is domain
     logic that `taffy` would not replace.
   - Adopting `taffy` only for new screens would leave `sm-ui` with two parallel layout models, and
     making `TaffyTree` ergonomic requires a `Scale`-aware facade plus wiring `sm-text` into
     `compute_layout_with_measure` for wrapped labels and buttons.
   - `taffy` only replaces rect math, not interaction plumbing (drag capture, scroll physics,
     hover/tooltip timers, click-outside popup dismissal, D-pad scroll-into-view).
3. **Prefer small shared helpers in `sm-ui` first** (inferred). Extracting recurring layout cursors
   (row/stack/left-right split helpers, side-panel row scaffolds), shared interaction plumbing, and
   the remaining `TextInput` features (selection, SDL3 clipboard, horizontal scroll) solves the
   actual duplication between PianoMachine and KaraokeMachine with zero new dependencies.
4. **Revisit `taffy` only if a genuinely new, reflow-heavy native UI arrives** (inferred) — such as
   multi-column grids or complex Mouse / Touch / TV reflow in KaraokeMachine or a future
   `songmachine-lib` app. If so, build a minimal `Scale`-aware facade in `sm-ui` against that first
   real screen and feed its rects into `sm_ui::Layer` incrementally rather than rewriting existing
   screens.

## Sources

- Taffy: [GitHub](https://github.com/DioxusLabs/taffy), [taffylayout.com](https://taffylayout.com/)
- Clay: [GitHub (C)](https://github.com/nicbarker/clay), [`clay-layout` on crates.io](https://crates.io/crates/clay-layout), [`cobogo` (Rust port)](https://github.com/JoaoHenriqueBarbosa/cobogo)
- Morphorm: [GitHub](https://github.com/vizia/morphorm)
- egui: [GitHub](https://github.com/emilk/egui)
- RAUI: [GitHub](https://github.com/RAUI-org/raui)
- Slint: [slint.dev](https://slint.dev/), [software renderer](https://crates.io/crates/i-slint-renderer-software)
- Parley & Masonry: [Parley on GitHub](https://github.com/linebender/parley), [Xilem / Masonry on GitHub](https://github.com/linebender/xilem)
- cosmic-text & ropey: [cosmic-text on GitHub](https://github.com/pop-os/cosmic-text), [ropey on GitHub](https://github.com/cessen/ropey)
