//! A side panel described rather than drawn: its groups, each row's words and its control, with
//! the hit each part of the control answers to. What the API gives a page, so the page draws any
//! panel from it and sets each control by its name.
//!
//! **Made by the code that lays the panel out**: [`SidePanelLayout::describe`] runs the panel's
//! own row functions with a recorder in place of the drawing, so a row added to a panel is in its
//! description with nothing else to change, and the two cannot drift. The names of the controls
//! ([`SideHit::control_id`]) and of a choice's options ([`SideHit::option_id`]) are written out
//! here, once, since a client keeps them: they are the panel's contract, and a test pins them.
//!
//! **And laid out again from it**: [`SidePanelLayout::from_description`] puts a description through
//! the same rows, section headings and folding the app's own panels are laid out with, so a panel
//! drawn on another device from what the API gave it looks and answers as the app's does, and a
//! click on it is the [`SideHit`] the description carries. [`SideHit::from_names`] reads a hit back
//! from its names, for a description that came over the wire.
//!
//! [`SidePanelLayout::describe`]: crate::SidePanelLayout::describe

use sdl3::render::FRect;

use crate::color::Scheme;
use crate::controls::{ControlHit, WaitChord, WaitDoubles, WaitOctaves};
use crate::frame::PanelId;
use crate::lane::Letter;
use crate::lanes::{LaneSetting, LanesHit};
use crate::lyrics::LyricChords;
use crate::panels::{
    Control, Listening, LyricsPosition, PanelSection, Rows, ScreenOn, Sheet, SideHit,
    SidePanelLayout, pad_to_target,
};
use crate::roll_chords::RollChords;
use crate::sheet::SheetSize;
use crate::staff_roll::StaffLine;
use crate::text::Text;
use crate::ui::{Scale, SidePanel};

/// A panel, described.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelDescription {
    /// Which panel.
    pub id: PanelId,
    /// Its title, in the app's language.
    pub title: String,
    /// Its groups of rows, in order.
    pub groups: Vec<DescribedGroup>,
}

/// A group of rows: a section of the View or Settings panel, or one of Practice's unnamed groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedGroup {
    /// The section, with its heading's words; `None` for a group with no heading.
    pub section: Option<DescribedSection>,
    /// Its rows, in order: every row of a section, folded or not.
    pub rows: Vec<DescribedRow>,
}

/// A section's heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedSection {
    /// Which section.
    pub section: PanelSection,
    /// Its name, in the app's language.
    pub title: String,
    /// What it holds, in the app's language.
    pub hint: String,
}

/// A row: its words and its control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedRow {
    /// The row's words, in the app's language.
    pub label: String,
    /// The smaller line under them, if any.
    pub hint: Option<String>,
    /// What changes it.
    pub control: DescribedControl,
}

impl DescribedRow {
    /// The name of the row's control ([`SideHit::control_id`] of its first hit); `None` for a
    /// row that only says something.
    #[must_use]
    pub fn id(&self) -> Option<&'static str> {
        self.control.hits().first().map(|hit| hit.control_id())
    }
}

/// A row's control, with the hit each of its parts answers to, as a click on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescribedControl {
    /// None: the row says something (a download's progress).
    Info,
    /// A switch greyed out, off, that nothing turns over: what it needs is missing (wait mode with
    /// no MIDI input connected).
    Unavailable,
    /// A switch, on or off.
    Switch {
        /// Whether it is on.
        on: bool,
        /// What turns it over.
        hit: SideHit,
    },
    /// A value with a button either side.
    Stepper {
        /// The value as the panel shows it.
        value: String,
        /// The button that lowers it.
        down: SideHit,
        /// The button that raises it.
        up: SideHit,
    },
    /// A choice of several.
    Choice {
        /// Each option's words.
        options: Vec<String>,
        /// The option chosen, if any is.
        chosen: Option<usize>,
        /// What each option answers to, in the options' order.
        hits: Vec<SideHit>,
    },
    /// One button.
    Button {
        /// Its words.
        label: String,
        /// What it does.
        hit: SideHit,
    },
    /// Buttons side by side: each one's words and what it does.
    Buttons(Vec<(String, SideHit)>),
    /// A value shown, and nothing to change it with.
    Value(String),
}

impl DescribedControl {
    /// The control with no part only the app's own screen may press ([`SideHit::local_only`],
    /// [`SideHit::screen_only`]); `None` when nothing of the row is left to show.
    fn for_clients(self) -> Option<Self> {
        let local = |hit: &SideHit| hit.local_only();
        let kept = |hit: &SideHit| !hit.local_only() && !hit.screen_only();
        Some(match self {
            Self::Button { hit, .. } if hit.local_only() => return None,
            // The row's words stay: the address, the version.
            Self::Button { hit, .. } if hit.screen_only() => Self::Info,
            Self::Choice {
                options,
                chosen,
                hits,
            } if hits.iter().any(local) => Self::Value(
                chosen
                    .and_then(|at| options.get(at).cloned())
                    .unwrap_or_default(),
            ),
            Self::Buttons(mut buttons) => {
                buttons.retain(|(_, hit)| kept(hit));
                if buttons.is_empty() {
                    Self::Info
                } else {
                    Self::Buttons(buttons)
                }
            }
            Self::Switch { hit, .. } if !kept(&hit) => Self::Info,
            Self::Stepper { down, up, .. } if !kept(&down) || !kept(&up) => Self::Info,
            other => other,
        })
    }

    /// Every hit the control answers to.
    #[must_use]
    pub fn hits(&self) -> Vec<SideHit> {
        match self {
            Self::Info | Self::Unavailable | Self::Value(_) => Vec::new(),
            Self::Switch { hit, .. } | Self::Button { hit, .. } => vec![*hit],
            Self::Stepper { down, up, .. } => vec![*down, *up],
            Self::Choice { hits, .. } => hits.clone(),
            Self::Buttons(buttons) => buttons.iter().map(|(_, hit)| *hit).collect(),
        }
    }
}

impl PanelDescription {
    /// The panel as a client of the API sees and sets it: without what only the app's own screen
    /// may press ([`SideHit::local_only`]). A button that picks a path goes, with its row when it
    /// was the row's only control; a choice of who can reach the API is shown as the value chosen,
    /// with nothing to change it; a group left with no row goes.
    ///
    /// See [the decision](../../../../docs/decisions/interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes):
    /// nothing on the page or in the API picks a path on the app's machine.
    #[must_use]
    pub fn for_clients(mut self) -> Self {
        for group in &mut self.groups {
            let rows = std::mem::take(&mut group.rows);
            group.rows = (rows.into_iter())
                .filter_map(|mut row| {
                    row.control = row.control.for_clients()?;
                    Some(row)
                })
                .collect();
        }
        self.groups.retain(|group| !group.rows.is_empty());
        self
    }

    /// The row whose control is the button `button` (one that opens a list on the app's screen)
    /// described instead as a choice of the list's lines: `options` their words, `chosen` the
    /// one chosen now, `hits` what chooses each without opening the list. Nothing when no row
    /// has that button.
    pub fn offer_choice(
        &mut self,
        button: SideHit,
        options: Vec<String>,
        chosen: Option<usize>,
        hits: Vec<SideHit>,
    ) {
        let row = (self.groups.iter_mut().flat_map(|g| &mut g.rows)).find(
            |row| matches!(row.control, DescribedControl::Button { hit, .. } if hit == button),
        );
        if let Some(row) = row {
            row.control = DescribedControl::Choice {
                options,
                chosen,
                hits,
            };
        }
    }

    /// The row whose control is named `id`.
    #[must_use]
    pub fn row(&self, id: &str) -> Option<&DescribedRow> {
        self.groups
            .iter()
            .flat_map(|g| &g.rows)
            .find(|row| row.id() == Some(id))
    }

    /// The piece of this panel `sheet` shows on its own on a compact screen, titled `title`: what
    /// [`SidePanelLayout::sheet`] lays out of the app's own state, picked out of the panel's
    /// description, for a device drawing another app's sheets from what its API gives. `None`
    /// when this is not the panel the sheet is a piece of ([`Sheet::panel`]).
    ///
    /// Practice's sheets are its groups by the controls they hold (speed and loop, less the
    /// transpose; the transpose alone; the metronome's clicks), Settings' by their sections, and
    /// View is the panel whole; a test holds each to the sheet the app lays out.
    #[must_use]
    pub fn sheet(&self, sheet: Sheet, title: &str) -> Option<Self> {
        if self.id != sheet.panel() {
            return None;
        }
        let holds =
            |group: &DescribedGroup, id: &str| group.rows.iter().any(|r| r.id() == Some(id));
        let in_sections = |sections: &[PanelSection]| -> Vec<DescribedGroup> {
            (self.groups.iter())
                .filter(|g| (g.section.as_ref()).is_some_and(|s| sections.contains(&s.section)))
                .cloned()
                .collect()
        };
        let groups = match sheet {
            Sheet::View => self.groups.clone(),
            Sheet::Sound => in_sections(&[
                PanelSection::Sound,
                PanelSection::MidiOut,
                PanelSection::MidiIn,
            ]),
            Sheet::Language => in_sections(&[PanelSection::Language]),
            Sheet::Updates => in_sections(&[PanelSection::Updates]),
            Sheet::About => in_sections(&[PanelSection::About]),
            Sheet::SpeedLoop => (self.groups.iter())
                .filter(|g| holds(g, "speed") || holds(g, "loop"))
                .map(|g| DescribedGroup {
                    section: g.section.clone(),
                    rows: (g.rows.iter())
                        .filter(|r| r.id() != Some("transpose"))
                        .cloned()
                        .collect(),
                })
                .collect(),
            Sheet::Transpose => (self.groups.iter())
                .filter(|g| holds(g, "transpose"))
                .map(|g| DescribedGroup {
                    section: g.section.clone(),
                    rows: (g.rows.iter())
                        .filter(|r| r.id() == Some("transpose"))
                        .cloned()
                        .collect(),
                })
                .collect(),
            Sheet::Metronome => (self.groups.iter())
                .filter(|g| holds(g, "metronome"))
                .cloned()
                .collect(),
        };
        Some(Self {
            id: self.id,
            title: title.to_owned(),
            groups,
        })
    }
}

impl SidePanelLayout {
    /// Lays out the panel `described` says, as [`SidePanelLayout::new`] lays out the app's own:
    /// at the right of `area`, the sections `folded` to their heading, scrolled down by `scroll`
    /// pixels, with the same rows, headings, header buttons and scrolling, so the panel looks the
    /// same and a click on it hits the same [`SideHit`]. What a device controlling another app
    /// draws that app's panels with, from the descriptions its API gives.
    ///
    /// Its words are the description's: nothing is looked up in this app's language.
    #[must_use]
    pub fn from_description(
        text: &Text,
        scale: Scale,
        area: FRect,
        described: &PanelDescription,
        folded: &[PanelSection],
        scroll: f32,
    ) -> Self {
        // The rows take no word of their own here, so any catalog does.
        let words = crate::words::messages(sm_locale::Locale::English);
        let width = Self::width(scale, area.w);
        let panel = SidePanel::at_right(area, width, scale, false);
        Self::lay_out(
            text,
            (scale, words),
            (panel, &described.title),
            folded,
            scroll,
            |rows| replay(rows, described),
        )
    }
}

impl SidePanelLayout {
    /// Lays out the sheet `described` says ([`PanelDescription::sheet`]), as
    /// [`SidePanelLayout::sheet`] lays out the app's own: over `area`, as wide as a phone's screen
    /// and no wider than [`Sheet::MOST_PT`], at its right, the sections `folded` to their heading,
    /// scrolled down by `scroll` pixels, a finger's targets padded. A compact screen's panels on
    /// a device controlling another app.
    #[must_use]
    pub fn sheet_from_description(
        text: &Text,
        scale: Scale,
        area: FRect,
        described: &PanelDescription,
        folded: &[PanelSection],
        scroll: f32,
    ) -> Self {
        let words = crate::words::messages(sm_locale::Locale::English);
        let width = scale.pt(Sheet::MOST_PT).min(area.w);
        let panel = SidePanel::at_right(area, width, scale, true);
        let mut layout = Self::lay_out(
            text,
            (scale, words),
            (panel, &described.title),
            folded,
            scroll,
            |rows| replay(rows, described),
        );
        if scale.is_touch() {
            pad_to_target(&mut layout.rows);
        }
        layout
    }
}

/// Lays `described`'s groups out down `rows`, each as the row functions that described it did: a
/// section through its heading, an unnamed group between `begin` and `end`.
fn replay(rows: &mut Rows, described: &PanelDescription) {
    for group in &described.groups {
        let each = |rows: &mut Rows| {
            for row in &group.rows {
                let control = Control::from_described(&row.control);
                rows.row(&row.label, row.hint.as_deref(), control);
            }
        };
        match &group.section {
            Some(heading) => rows.headed(heading.section, (&heading.title, &heading.hint), each),
            None => {
                rows.begin();
                each(rows);
                rows.end();
            }
        }
    }
}

impl PanelId {
    /// The panel's name in the API: `lanes`, `parts`, `practice`, `view` or `settings`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Lanes => "lanes",
            Self::Parts => "parts",
            Self::Practice => "practice",
            Self::View => "view",
            Self::Settings => "settings",
        }
    }

    /// The panel named `key`, as [`PanelId::key`] gives it.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.key() == key)
    }
}

impl SideHit {
    /// Whether only the app's own screen may press it, never a client of the API: what picks a
    /// file or a folder on the app's machine (the views folder's Change, the bank's Choose…, each
    /// a system dialog) or changes who can reach the API (*Playing from outside*, which off would
    /// cut the client's own connection, and the home network would open to every device on it).
    /// Choosing among the app's own options (a bank it offers, a language, a MIDI port) is not.
    #[must_use]
    pub fn local_only(self) -> bool {
        matches!(
            self,
            Self::ViewsFolder | Self::ChooseBank | Self::Listening(_)
        )
    }

    /// Whether what it does is only on the app's own screen, so a client of the API, which
    /// does not see that screen, is never offered it: it opens a list, a sheet or a dialog there
    /// (the language list, the MIDI port lists, the address card, the song libraries, which the
    /// admin page has a card of its own for, the color guide, the Licenses page, the system's Bluetooth pairing), or
    /// answers only there (Check now, whose answer is a notice and the song list's offer), or opens
    /// the device's browser (the privacy policy), or deletes what only that screen offers again (the
    /// sample songs). A list a client may choose from is described as a choice of its lines
    /// instead ([`PanelDescription::offer_choice`]).
    #[must_use]
    pub fn screen_only(self) -> bool {
        matches!(
            self,
            Self::Language
                | Self::MidiOut
                | Self::MidiIn
                | Self::ApiCard
                | Self::SongLibrary
                | Self::ColorGuide
                | Self::Bluetooth
                | Self::CheckUpdates
                | Self::Licenses
                | Self::PrivacyPolicy
                | Self::RemoveSamples
        )
    }

    /// The name of the control this hit is a part of, the same for both buttons of a stepper and
    /// every option of a choice: what a client sets the control by.
    #[must_use]
    pub fn control_id(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Fold(_) => "fold",
            Self::FoldAll(_) => "fold-all",
            Self::Control(control) => control_name(control),
            Self::ClickVolume(_) => "click-volume",
            Self::WaitOctaves(_) => "wait-octaves",
            Self::WaitChord(_) => "wait-chord",
            Self::WaitDoubles(_) => "wait-doubles",
            Self::WaitLane(_) => "wait-lane",
            Self::BothHands => "both-hands",
            Self::SecondWaitLane(_) => "second-wait-lane",
            Self::LyricsTwoLines => "lyrics-two-lines",
            Self::LyricsPosition(_) => "lyrics-position",
            Self::SheetSize(_) => "sheet-size",
            Self::LastChord => "last-chord",
            Self::HitLine => "hit-line",
            Self::StaffLine(_) => "staff-line",
            Self::EveryGrid => "every-grid",
            Self::GridSpeed => "grid-speed",
            Self::GridDrums => "grid-drums",
            Self::SeekTimeline => "seek-timeline",
            Self::PlayedChord => "played-chord",
            Self::ChordSplit(_) => "chord-split",
            Self::InputKeyboard => "input-keyboard",
            Self::InputSize(_) => "input-size",
            Self::NoteTiming(_) => "note-timing",
            Self::ScreenOn(_) => "screen-on",
            Self::RollChords(_) => "roll-chords",
            Self::LyricChords(_) => "lyric-chords",
            Self::ColorGuide => "color-guide",
            Self::MidiOut | Self::MidiOutLine(_) => "midi-out",
            Self::MidiIn | Self::MidiInLine(_) => "midi-in",
            Self::Thru => "thru",
            Self::Thin => "thin",
            Self::MidiLevel(_) => "midi-level",
            Self::Language | Self::SetLanguage(_) => "language",
            Self::InstrumentNames(_) => "instrument-names",
            Self::ViewsFolder => "views-folder",
            Self::Listening(_) => "listening",
            Self::ApiCard => "api-card",
            Self::SongLibrary => "song-library",
            Self::Bluetooth => "bluetooth",
            Self::DownloadBank => "download-bank",
            Self::ChooseBank => "choose-bank",
            Self::DefaultBank => "default-bank",
            Self::UpdatesAuto => "updates-auto",
            Self::CheckUpdates => "check-updates",
            Self::Licenses => "licenses",
            Self::PrivacyPolicy => "privacy-policy",
            Self::RemoveSamples => "remove-samples",
        }
    }

    /// The hit whose [`SideHit::control_id`] is `control` and [`SideHit::option_id`] `option`: a
    /// row's hit read back from the names a description gives over the wire. `None` for names no
    /// row's hit has (a control a newer app added), and for the panel's own buttons (Close, a
    /// heading's fold), which are no row's. A line of a list, which has no name, is
    /// [`SideHit::line`].
    #[must_use]
    pub fn from_names(control: &str, option: Option<&str>) -> Option<Self> {
        Self::named()
            .into_iter()
            .find(|hit| hit.control_id() == control && hit.option_id() == option)
    }

    /// Line `place` of the list control `control` chooses from by place, its lines having no
    /// names: `midi-out`'s and `midi-in`'s ports ([`SideHit::MidiOutLine`]). `None` for any other
    /// control.
    #[must_use]
    pub fn line(control: &str, place: usize) -> Option<Self> {
        let place = u8::try_from(place).ok()?;
        match control {
            "midi-out" => Some(Self::MidiOutLine(place)),
            "midi-in" => Some(Self::MidiInLine(place)),
            _ => None,
        }
    }

    /// Every hit a row of a panel can answer to that has names of its own: all but the panel's
    /// own buttons and the lines of a list. A test holds that each has names no other has.
    fn named() -> Vec<Self> {
        use ControlHit as C;
        let controls = [
            C::PlayPause,
            C::Stop,
            C::Slower,
            C::Faster,
            C::TransposeDown,
            C::TransposeUp,
            C::LoopA,
            C::LoopB,
            C::ClearLoop,
            C::Metronome,
            C::CountIn,
            C::Lyrics,
            C::Names,
            C::Repeats,
            C::AutoFit,
            C::PartTimelines,
            C::SoftColors,
            C::NoteStrength,
            C::DimSounding,
            C::Bends,
            C::BendJoin,
            C::ChordNoteColors,
            C::StaffNoteColors,
            C::NeckNames,
            C::StaffNames,
            C::StaffDurations,
            C::ChordBass,
            C::ChordNameColors,
            C::ByChannel,
            C::RotateLanes,
            C::Views,
            C::Settings,
            C::Chords,
            C::RollChords,
            C::BeatLines,
            C::DrumTracks,
            C::MidiIn,
            C::MidiOut,
            C::Wait,
        ];
        let mut hits: Vec<Self> = (controls.into_iter())
            .chain(Scheme::ALL.map(C::Scheme))
            .map(Self::Control)
            .collect();
        hits.extend([
            Self::LyricsTwoLines,
            Self::LastChord,
            Self::HitLine,
            Self::EveryGrid,
            Self::GridSpeed,
            Self::GridDrums,
            Self::SeekTimeline,
            Self::PlayedChord,
            Self::InputKeyboard,
            Self::ColorGuide,
            Self::MidiOut,
            Self::MidiIn,
            Self::Thru,
            Self::Thin,
            Self::Language,
            Self::SetLanguage(None),
            Self::ViewsFolder,
            Self::ApiCard,
            Self::SongLibrary,
            Self::Bluetooth,
            Self::DownloadBank,
            Self::ChooseBank,
            Self::DefaultBank,
            Self::UpdatesAuto,
            Self::CheckUpdates,
            Self::Licenses,
            Self::PrivacyPolicy,
            Self::RemoveSamples,
        ]);
        for up in [false, true] {
            hits.extend([
                Self::ClickVolume(up),
                Self::ChordSplit(up),
                Self::InputSize(up),
                Self::NoteTiming(up),
                Self::MidiLevel(up),
                Self::InstrumentNames(up),
            ]);
        }
        hits.extend(LyricsPosition::ALL.map(Self::LyricsPosition));
        hits.extend(SheetSize::ALL.map(Self::SheetSize));
        hits.extend(StaffLine::ALL.map(Self::StaffLine));
        hits.extend(WaitOctaves::ALL.map(Self::WaitOctaves));
        hits.extend(WaitChord::ALL.map(Self::WaitChord));
        hits.extend(WaitDoubles::ALL.map(Self::WaitDoubles));
        hits.extend(crate::lane::Letter::ALL.map(Self::WaitLane));
        hits.push(Self::BothHands);
        hits.extend(crate::lane::Letter::ALL.map(Self::SecondWaitLane));
        hits.extend(ScreenOn::ALL.map(Self::ScreenOn));
        hits.extend(RollChords::ALL.map(Self::RollChords));
        hits.extend(LyricChords::ALL.map(Self::LyricChords));
        hits.extend(Listening::ALL.map(Self::Listening));
        hits.extend((sm_locale::Locale::ALL.iter()).map(|&l| Self::SetLanguage(Some(l))));
        hits
    }

    /// The name of the option, or of the button, this hit is among its control's: a choice's
    /// option (`pitch`, `top`), a stepper's `down` or `up`, a row of buttons' each. `None` for the
    /// only hit of its control.
    #[must_use]
    pub fn option_id(self) -> Option<&'static str> {
        let step = |up: bool| Some(if up { "up" } else { "down" });
        match self {
            Self::Control(ControlHit::Scheme(scheme)) => Some(match scheme {
                Scheme::PitchClass => "pitch",
                Scheme::Part => "part",
                Scheme::Octave => "octave",
            }),
            Self::Control(ControlHit::Slower | ControlHit::TransposeDown) => step(false),
            Self::Control(ControlHit::Faster | ControlHit::TransposeUp) => step(true),
            Self::Control(ControlHit::LoopA) => Some("start"),
            Self::Control(ControlHit::LoopB) => Some("end"),
            Self::Control(ControlHit::ClearLoop) => Some("clear"),
            Self::ClickVolume(up)
            | Self::ChordSplit(up)
            | Self::InputSize(up)
            | Self::NoteTiming(up)
            | Self::MidiLevel(up) => step(up),
            Self::LyricsPosition(position) => Some(position.name()),
            Self::SheetSize(size) => Some(size.name()),
            Self::StaffLine(line) => Some(line.name()),
            Self::WaitOctaves(octaves) => Some(octaves.name()),
            Self::WaitChord(chord) => Some(chord.name()),
            Self::WaitDoubles(doubles) => Some(doubles.name()),
            Self::WaitLane(letter) | Self::SecondWaitLane(letter) => Some(LETTERS[letter.index()]),
            Self::ScreenOn(choice) => Some(choice.name()),
            Self::RollChords(chords) => Some(chords.name()),
            Self::LyricChords(chords) => Some(chords.name()),
            Self::InstrumentNames(translated) => {
                Some(if translated { "translated" } else { "original" })
            }
            Self::Listening(listening) => Some(listening.name()),
            Self::SetLanguage(locale) => Some(locale.map_or("system", sm_locale::Locale::tag)),
            _ => None,
        }
    }
}

/// The name of a practice aid's or a display switch's control.
fn control_name(control: ControlHit) -> &'static str {
    match control {
        ControlHit::PlayPause => "play-pause",
        ControlHit::Stop => "stop",
        ControlHit::Slower | ControlHit::Faster => "speed",
        ControlHit::TransposeDown | ControlHit::TransposeUp => "transpose",
        ControlHit::LoopA | ControlHit::LoopB | ControlHit::ClearLoop => "loop",
        ControlHit::Metronome => "metronome",
        ControlHit::CountIn => "count-in",
        ControlHit::Lyrics => "lyrics",
        ControlHit::Names => "note-names",
        ControlHit::Repeats => "repeated-names",
        ControlHit::AutoFit => "auto-fit",
        ControlHit::Scheme(_) => "colors",
        ControlHit::PartTimelines => "part-timelines",
        ControlHit::SoftColors => "soft-colors",
        ControlHit::NoteStrength => "note-strength",
        ControlHit::DimSounding => "dim-sounding",
        ControlHit::Bends => "bends",
        ControlHit::BendJoin => "bend-join",
        ControlHit::ChordNoteColors => "chord-note-colors",
        ControlHit::StaffNoteColors => "staff-note-colors",
        ControlHit::NeckNames => "neck-names",
        ControlHit::StaffNames => "staff-names",
        ControlHit::StaffDurations => "staff-durations",
        ControlHit::ChordBass => "chord-bass",
        ControlHit::ChordNameColors => "chord-name-colors",
        ControlHit::Seek(_) => "seek",
        ControlHit::ByChannel => "by-channel",
        ControlHit::RotateLanes => "rotate-lanes",
        ControlHit::Views => "views",
        ControlHit::Settings => "settings",
        ControlHit::Chords => "chords",
        ControlHit::RollChords => "roll-chords-step",
        ControlHit::BeatLines => "beat-lines",
        ControlHit::DrumTracks => "drum-tracks",
        ControlHit::MidiIn => "midi-in-list",
        ControlHit::MidiOut => "midi-out-list",
        ControlHit::Wait => "wait",
    }
}

/// The Lanes panel described: each lane's words and settings, what *New lane* offers, and where
/// each part's lane chip can put it. Made by [`crate::LanesView::describe`] from the lists the
/// panel hangs from its buttons, so a client offers what a click there offers, and sets each by
/// the hit it answers to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanesDescription {
    /// The lanes there are, in letter order.
    pub lanes: Vec<DescribedLane>,
    /// *New lane*'s list: each part alone on a new lane, then a lane of chords, then the lyrics'.
    pub new_lane: Vec<DescribedOption<LanesHit>>,
    /// Each part's lane chip's list, by part number: *No lane*, the lanes that take parts, and
    /// *New lane*.
    pub part_lanes: Vec<Vec<DescribedOption<LanesHit>>>,
}

/// A lane described: what its card says, and its settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedLane {
    /// Its letter.
    pub letter: Letter,
    /// What it is called: its name, else its one part's name or its parts' families, else what it
    /// shows.
    pub called: String,
    /// What its badge says it shows: "Notes", "Chart · Guitar".
    pub badge: String,
    /// Whether it has I play and Solo: a lane with parts to sound. Every lane has Hide.
    pub sounds: bool,
    /// Its settings list's rows, each with its values.
    pub settings: Vec<DescribedLaneSetting>,
}

/// A row of a lane's settings list, and the values its own list offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedLaneSetting {
    /// Which setting.
    pub setting: LaneSetting,
    /// Its name, in the app's language.
    pub label: String,
    /// Its value now, worded.
    pub value: String,
    /// The values it takes, in order, the one it has checked.
    pub options: Vec<DescribedOption<LanesHit>>,
}

/// An item of a list hung from a panel's button: its words, what a click on it hits, and whether
/// it is the value chosen and can be picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedOption<H> {
    /// What it says.
    pub label: String,
    /// What a click on it hits.
    pub hit: H,
    /// Whether it is the value chosen now.
    pub checked: bool,
    /// Whether it can be picked.
    pub enabled: bool,
}

impl LaneSetting {
    /// Every setting, in the order a lane's settings list has them.
    pub const ALL: [LaneSetting; 8] = [
        LaneSetting::Shows,
        LaneSetting::From,
        LaneSetting::Drawn,
        LaneSetting::Bass,
        LaneSetting::Clef,
        LaneSetting::Capo,
        LaneSetting::Drums,
        LaneSetting::Simplify,
    ];

    /// The setting's name in the API, as a view keeps it: `shows`, `from`, `drawn`, `bass`,
    /// `clef`, `capo`, `drums` or `simplify`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LaneSetting::Shows => "shows",
            LaneSetting::From => "from",
            LaneSetting::Drawn => "drawn",
            LaneSetting::Bass => "bass",
            LaneSetting::Clef => "clef",
            LaneSetting::Capo => "capo",
            LaneSetting::Drums => "drums",
            LaneSetting::Simplify => "simplify",
        }
    }

    /// The setting named `name`, as [`LaneSetting::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

impl LanesHit {
    /// The name of the value a lane's setting is set to by this hit, as a view keeps it
    /// (`chords`, `guitar`, `treble`); a lane chip's place, `none`, a letter (`A`) or `new`.
    /// `None` for any other hit.
    #[must_use]
    pub fn option_id(self) -> Option<&'static str> {
        Some(match self {
            Self::Shows(_, shows) => shows.name(),
            Self::From(_, from) => from.name(),
            Self::Drawn(_, drawn) => drawn.name(),
            Self::Bass(_, bass) => bass.name(),
            Self::Clef(_, clef) => clef.name(),
            Self::Capo(_, capo) => capo.name(),
            Self::Drums(_, drums) => drums.name(),
            Self::Simplify(_, simplify) => simplify.name(),
            Self::PutPart { on, .. } => match on {
                crate::PutOn::None => "none",
                crate::PutOn::New => "new",
                crate::PutOn::Lane(letter) => LETTERS[letter.index()],
            },
            _ => return None,
        })
    }
}

/// The letters as names, `A` to `F`.
const LETTERS: [&str; Letter::COUNT] = ["A", "B", "C", "D", "E", "F"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Controls;
    use crate::panels::PanelState;
    use sm_locale::Locale;

    fn state() -> PanelState {
        PanelState {
            controls: Controls {
                speed: 80,
                transpose: -2,
                metronome: true,
                names: true,
                ..Controls::default()
            },
            click_volume: 100,
            note_timing_ms: -120,
            // Folded sections are described all the same.
            folded: vec![PanelSection::Lyrics, PanelSection::Notes],
            ..PanelState::default()
        }
    }

    #[test]
    fn practice_is_described_with_its_values_and_the_hits_that_change_them() {
        let practice = SidePanelLayout::describe(Locale::English, PanelId::Practice, &state());
        assert_eq!(practice.title, "Practice");
        assert_eq!(
            practice.groups.len(),
            5,
            "speed and transpose, the play aids, the clicks, the loop, the reading aids"
        );
        assert!(practice.row("hit-line").is_some() && practice.row("dim-sounding").is_some());
        for id in [
            "note-names",
            "staff-names",
            "staff-note-colors",
            "staff-durations",
            "neck-names",
        ] {
            assert!(practice.row(id).is_some(), "{id}");
        }
        assert!(practice.groups.iter().all(|g| g.section.is_none()));
        let speed = practice.row("speed").expect("speed");
        assert_eq!(speed.label, "Speed");
        assert_eq!(
            speed.control,
            DescribedControl::Stepper {
                value: "80%".into(),
                down: SideHit::Control(ControlHit::Slower),
                up: SideHit::Control(ControlHit::Faster),
            }
        );
        assert!(matches!(
            practice.row("transpose").expect("transpose").control,
            DescribedControl::Stepper { ref value, .. } if value == "-2"
        ));
        assert!(matches!(
            practice.row("metronome").expect("metronome").control,
            DescribedControl::Switch { on: true, .. }
        ));
        let looped = practice.row("loop").expect("loop");
        assert_eq!(
            looped.control.hits(),
            vec![SideHit::Control(ControlHit::LoopA)]
        );
    }

    #[test]
    fn view_is_described_section_by_section_folded_or_not() {
        let view = SidePanelLayout::describe(Locale::BrazilianPortuguese, PanelId::View, &state());
        let sections: Vec<PanelSection> = view
            .groups
            .iter()
            .filter_map(|g| g.section.as_ref().map(|s| s.section))
            .collect();
        assert_eq!(
            sections,
            vec![
                PanelSection::Lyrics,
                PanelSection::Notes,
                PanelSection::Chords,
                PanelSection::Keyboard,
                PanelSection::Lanes,
            ]
        );
        assert!(!view.groups[0].rows.is_empty(), "a folded section's rows");
        let colors = view.row("colors").expect("colors");
        let DescribedControl::Choice {
            options,
            chosen,
            hits,
        } = &colors.control
        else {
            panic!("a choice: {colors:?}");
        };
        assert_eq!(options.len(), 3);
        assert_eq!(*chosen, Some(0));
        assert_eq!(hits[1].option_id(), Some("part"));
        assert!(view.row("speed").is_none(), "Practice's");
    }

    #[test]
    fn the_note_timing_is_described_with_its_sign() {
        let settings = SidePanelLayout::describe(Locale::English, PanelId::Settings, &state());
        let timing = settings.row("note-timing").expect("the note timing");
        assert_eq!(
            timing.control,
            DescribedControl::Stepper {
                value: "-120 ms".into(),
                down: SideHit::NoteTiming(false),
                up: SideHit::NoteTiming(true),
            }
        );
    }

    #[test]
    fn every_row_of_practice_and_view_has_a_name_of_its_own() {
        for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
            let panel = SidePanelLayout::describe(Locale::English, id, &state());
            let mut names: Vec<&str> = panel
                .groups
                .iter()
                .flat_map(|g| &g.rows)
                .filter_map(DescribedRow::id)
                .collect();
            let all = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), all, "{id:?}: {names:?}");
        }
    }

    #[test]
    fn a_client_is_described_no_control_that_picks_a_path_or_who_listens() {
        let state = PanelState {
            views_folder: Some("Views".into()),
            views_folder_choice: true,
            bank_choices: crate::panels::BankChoices {
                download: None,
                choose: true,
                chosen: true,
            },
            api: Some(crate::panels::ApiRows {
                listening: crate::panels::Listening::HomeNetwork,
                address: Some("http://pianomachine.local:7370".into()),
            }),
            ..state()
        };
        let whole = SidePanelLayout::describe(Locale::English, PanelId::Settings, &state);
        let hits = |panel: &PanelDescription| -> Vec<SideHit> {
            (panel.groups.iter())
                .flat_map(|g| &g.rows)
                .flat_map(|row| row.control.hits())
                .collect()
        };
        assert!(
            hits(&whole).iter().any(|hit| hit.local_only()),
            "the screen has them"
        );

        let seen = whole.for_clients();
        assert_eq!(hits(&seen).iter().find(|hit| hit.local_only()), None);
        assert_eq!(hits(&seen).iter().find(|hit| hit.screen_only()), None);
        assert!(seen.row("views-folder").is_none());
        assert!(seen.row("choose-bank").is_none());
        // The bundled bank is still one press away, now the only button of its row.
        assert_eq!(
            seen.row("default-bank").map(|row| row.control.hits().len()),
            Some(1)
        );
        // Who listens is said, and cannot be changed.
        let listening = (seen.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.control == DescribedControl::Value("Home network".into()));
        assert!(listening.is_some(), "{seen:#?}");
        // The card opens on the app's screen: its row says the address, and offers nothing.
        let card = (seen.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.hint.as_deref() == Some("http://pianomachine.local:7370"));
        assert_eq!(card.map(|row| &row.control), Some(&DescribedControl::Info));
    }

    #[test]
    fn no_button_a_client_is_offered_opens_anything_on_the_apps_screen() {
        let state = PanelState {
            views_folder_choice: true,
            bank_choices: crate::panels::BankChoices {
                download: Some("Download the recommended bank".into()),
                choose: true,
                chosen: true,
            },
            api: Some(crate::panels::ApiRows {
                listening: crate::panels::Listening::HomeNetwork,
                address: Some("http://pianomachine.local:7370".into()),
            }),
            midi: Some(crate::panels::MidiSettings {
                bluetooth: true,
                ..crate::panels::MidiSettings::default()
            }),
            updates: Some(crate::panels::UpdateRows {
                auto: true,
                status: "Version 1.0".into(),
            }),
            ..state()
        };
        for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
            let mut panel = SidePanelLayout::describe(Locale::English, id, &state);
            // As the app does: the language list offered as a choice of its lines.
            panel.offer_choice(
                SideHit::Language,
                vec!["System language: English".into(), "English".into()],
                Some(0),
                vec![
                    SideHit::SetLanguage(None),
                    SideHit::SetLanguage(Some(Locale::English)),
                ],
            );
            let seen = panel.for_clients();
            for row in seen.groups.iter().flat_map(|g| &g.rows) {
                for hit in row.control.hits() {
                    assert!(!hit.screen_only() && !hit.local_only(), "{id:?}: {row:?}");
                }
            }
            if id == PanelId::Settings {
                let language = seen.row("language").expect("the language, as a choice");
                let DescribedControl::Choice { hits, chosen, .. } = &language.control else {
                    panic!("a choice: {language:?}");
                };
                assert_eq!(*chosen, Some(0));
                assert_eq!(hits[0].option_id(), Some("system"));
                assert_eq!(hits[1].option_id(), Some("en"));
                assert!(seen.row("default-bank").is_some(), "the bundled bank stays");
                assert!(seen.row("download-bank").is_some(), "and the download");
                assert!(seen.row("updates-auto").is_some(), "the switch stays");
                assert!(
                    seen.row("check-updates").is_none(),
                    "Check now answers on the screen"
                );
                assert!(seen.row("bluetooth").is_none());
                assert!(seen.row("midi-out").is_none(), "no ports were offered");
            }
        }
    }

    /// A state with every row the panels can show: MIDI with wait mode's switch greyed out, the
    /// bank's download, the played chord and the player's keyboard, every Settings row.
    fn every_row() -> PanelState {
        PanelState {
            controls: Controls {
                midi: true,
                wait_input: false,
                names: true,
                bends: true,
                roll_chords: RollChords::Chart,
                loop_a: Some(12_000_000),
                ..state().controls
            },
            lyrics_position: Some(LyricsPosition::Bottom),
            has_chord_part: true,
            color_guide: true,
            by_channel: Some(false),
            played_chord: Some((true, "C4".into())),
            input_keyboard: Some((true, "61 keys, C2 to C7".into())),
            bank: "GeneralUser GS".into(),
            bank_status: Some("Downloading Colombo: 40%, a line long enough to wrap".into()),
            bank_choices: crate::panels::BankChoices {
                download: Some("Colombo GM GS2, 274 MB".into()),
                choose: true,
                chosen: true,
            },
            midi: Some(crate::panels::MidiSettings {
                bluetooth: true,
                channels: Some("1, 2".into()),
                ..crate::panels::MidiSettings::default()
            }),
            language: "English".into(),
            views_folder: Some("~/Dropbox/PianoMachine".into()),
            views_folder_choice: true,
            screen_on: Some(ScreenOn::Playing),
            api: Some(crate::panels::ApiRows {
                listening: Listening::HomeNetwork,
                address: Some("http://pianomachine.local:7370".into()),
            }),
            updates: Some(crate::panels::UpdateRows {
                auto: true,
                status: "This is version 1.0.0".into(),
            }),
            ..state()
        }
    }

    /// The panels, the states and the screens the parity is held over: a computer's window and a
    /// phone's, by mouse and by finger, scrolled or not, sections folded or not.
    fn every_way() -> Vec<(PanelId, PanelState, Scale, FRect, f32)> {
        let unfolded = PanelState {
            folded: Vec::new(),
            ..every_row()
        };
        let all_folded = PanelState {
            folded: PanelSection::ALL.to_vec(),
            ..every_row()
        };
        let mut ways = Vec::new();
        for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
            for state in [state(), every_row(), unfolded.clone(), all_folded.clone()] {
                for (scale, area) in [
                    (Scale::mouse(1.0), FRect::new(0.0, 40.0, 1280.0, 680.0)),
                    (Scale::mouse(2.0), FRect::new(0.0, 100.0, 2560.0, 1300.0)),
                    (Scale::touch(3.0), FRect::new(0.0, 177.0, 1179.0, 2379.0)),
                    (Scale::touch(2.0), FRect::new(0.0, 60.0, 2048.0, 1400.0)),
                ] {
                    for scroll in [0.0, 300.0] {
                        ways.push((id, state.clone(), scale, area, scroll));
                    }
                }
            }
        }
        ways
    }

    #[test]
    fn a_panel_laid_out_from_its_description_is_the_panel() {
        let text = Text::debug();
        for (id, state, scale, area, scroll) in every_way() {
            let locale = Locale::English;
            let own = SidePanelLayout::new(&text, (scale, locale), area, id, &state, scroll);
            let described = SidePanelLayout::describe(locale, id, &state);
            let again = SidePanelLayout::from_description(
                &text,
                scale,
                area,
                &described,
                &state.folded,
                scroll,
            );
            let at = format!("{id:?} at {scale:?} in {area:?}, folded {:?}", state.folded);
            assert_eq!(again.panel, own.panel, "{at}");
            assert_eq!(again.body, own.body, "{at}");
            assert_eq!(again.content_h, own.content_h, "{at}");
            assert_eq!(again.chrome.widgets, own.chrome.widgets, "{at}");
            assert_eq!(again.rows.widgets.len(), own.rows.widgets.len(), "{at}");
            for (a, b) in again.rows.widgets.iter().zip(&own.rows.widgets) {
                assert_eq!(a, b, "{at}");
            }
            // And a click anywhere on it hits the same.
            let r = own.panel.rect;
            for i in 0..=40 {
                for j in 0..=80 {
                    let (x, y) = (r.x + r.w * i as f32 / 40.0, r.y + r.h * j as f32 / 80.0);
                    assert_eq!(again.hit(x, y), own.hit(x, y), "{at} at ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn a_sheet_picked_out_of_its_panels_description_is_the_sheet() {
        let text = Text::debug();
        let no_midi = PanelState {
            controls: Controls {
                midi: false,
                ..every_row().controls
            },
            midi: None,
            updates: None,
            ..every_row()
        };
        let waiting = PanelState {
            controls: Controls {
                wait_input: true,
                ..every_row().controls
            },
            ..every_row()
        };
        let folded = PanelState {
            folded: PanelSection::ALL.to_vec(),
            ..every_row()
        };
        for sheet in Sheet::ALL {
            for state in [
                state(),
                every_row(),
                no_midi.clone(),
                waiting.clone(),
                folded.clone(),
            ] {
                let locale = Locale::English;
                let title = "Sheet";
                let whole = SidePanelLayout::describe(locale, sheet.panel(), &state);
                let picked = whole.sheet(sheet, title).expect("its panel");
                let at = format!("{sheet:?} of {:?}", state.controls);
                assert_eq!(
                    picked,
                    SidePanelLayout::describe_sheet(locale, (sheet, title), &state),
                    "{at}"
                );
                for (scale, area) in [
                    (Scale::mouse(1.0), FRect::new(0.0, 0.0, 1280.0, 640.0)),
                    (Scale::touch(3.0), FRect::new(0.0, 150.0, 1080.0, 1900.0)),
                    (Scale::touch(3.0), FRect::new(100.0, 0.0, 2200.0, 900.0)),
                ] {
                    for scroll in [0.0, 200.0] {
                        let own = SidePanelLayout::sheet(
                            &text,
                            (scale, locale),
                            area,
                            (sheet, title),
                            &state,
                            scroll,
                        );
                        let again = SidePanelLayout::sheet_from_description(
                            &text,
                            scale,
                            area,
                            &picked,
                            &state.folded,
                            scroll,
                        );
                        assert_eq!(again.panel, own.panel, "{at} at {scale:?}");
                        assert_eq!(again.content_h, own.content_h, "{at} at {scale:?}");
                        assert_eq!(again.chrome.widgets, own.chrome.widgets, "{at}");
                        assert_eq!(again.rows.widgets, own.rows.widgets, "{at} at {scale:?}");
                    }
                }
            }
            let other = if sheet.panel() == PanelId::View {
                PanelId::Practice
            } else {
                PanelId::View
            };
            let elsewhere = SidePanelLayout::describe(Locale::English, other, &every_row());
            assert_eq!(elsewhere.sheet(sheet, "Sheet"), None, "not {other:?}'s");
        }
    }

    #[test]
    fn a_panel_a_client_is_described_is_laid_out_without_what_it_may_not_press() {
        let text = Text::debug();
        let state = every_row();
        let seen =
            SidePanelLayout::describe(Locale::English, PanelId::Settings, &state).for_clients();
        let area = FRect::new(0.0, 40.0, 1280.0, 4000.0);
        let layout =
            SidePanelLayout::from_description(&text, Scale::mouse(1.0), area, &seen, &[], 0.0);
        let hits: Vec<SideHit> = (layout.rows.widgets.iter()).filter_map(|w| w.hit).collect();
        assert!(hits.contains(&SideHit::DefaultBank), "{hits:?}");
        assert!(hits.contains(&SideHit::Fold(PanelSection::Sound)));
        assert!(!hits.iter().any(|hit| hit.local_only() || hit.screen_only()));
    }

    #[test]
    fn wait_mode_with_no_input_is_described_as_a_switch_greyed_out() {
        let practice = SidePanelLayout::describe(Locale::English, PanelId::Practice, &every_row());
        let wait = (practice.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.label == "Wait for me")
            .map(|row| &row.control);
        assert_eq!(wait, Some(&DescribedControl::Unavailable));
    }

    #[test]
    fn every_hit_a_panel_describes_is_read_back_from_its_names() {
        let mut state = every_row();
        state.controls.wait_input = true;
        for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
            let panel = SidePanelLayout::describe(Locale::English, id, &state);
            for row in panel.groups.iter().flat_map(|g| &g.rows) {
                for hit in row.control.hits() {
                    assert_eq!(
                        SideHit::from_names(hit.control_id(), hit.option_id()),
                        Some(hit),
                        "{id:?}: {row:?}"
                    );
                }
            }
        }
        // The lists offered as choices.
        assert_eq!(
            SideHit::from_names("language", Some("pt-BR")),
            Some(SideHit::SetLanguage(Some(Locale::BrazilianPortuguese)))
        );
        assert_eq!(SideHit::line("midi-out", 2), Some(SideHit::MidiOutLine(2)));
        assert_eq!(SideHit::line("midi-in", 0), Some(SideHit::MidiInLine(0)));
        assert_eq!(SideHit::line("speed", 0), None);
        assert_eq!(SideHit::from_names("fold", None), None, "the panel's own");
        assert_eq!(
            SideHit::from_names("speed", None),
            None,
            "a stepper's needs its button"
        );
        assert_eq!(SideHit::from_names("a-newer-setting", None), None);
    }

    #[test]
    fn no_two_hits_have_the_same_names_and_every_name_reads_in_a_path() {
        let named = SideHit::named();
        for (i, a) in named.iter().enumerate() {
            for b in &named[i + 1..] {
                assert!(
                    (a.control_id(), a.option_id()) != (b.control_id(), b.option_id()),
                    "{a:?} and {b:?}"
                );
            }
            let plain = |name: &str| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            assert!(plain(a.control_id()), "{a:?}");
            assert!(a.option_id().is_none_or(plain), "{a:?}");
        }
    }

    #[test]
    fn the_names_a_client_keeps_are_pinned() {
        assert_eq!(SideHit::Control(ControlHit::Faster).control_id(), "speed");
        assert_eq!(SideHit::Control(ControlHit::Faster).option_id(), Some("up"));
        assert_eq!(SideHit::ClickVolume(false).option_id(), Some("down"));
        assert_eq!(
            SideHit::Control(ControlHit::Scheme(Scheme::Octave)).control_id(),
            "colors"
        );
        assert_eq!(SideHit::Control(ControlHit::LoopB).option_id(), Some("end"));
        assert_eq!(SideHit::HitLine.option_id(), None);
        assert_eq!(SideHit::NoteTiming(true).control_id(), "note-timing");
        assert_eq!(SideHit::NoteTiming(false).option_id(), Some("down"));
        assert_eq!(PanelId::from_key("view"), Some(PanelId::View));
        assert_eq!(PanelId::Practice.key(), "practice");
        assert_eq!(PanelSection::MidiOut.name(), "midi-out");
        let names: Vec<&str> = LaneSetting::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(
            names,
            [
                "shows", "from", "drawn", "bass", "clef", "capo", "drums", "simplify"
            ]
        );
        assert_eq!(LaneSetting::from_name("clef"), Some(LaneSetting::Clef));
        let put = |on| LanesHit::PutPart { part: 0, on };
        assert_eq!(put(crate::PutOn::None).option_id(), Some("none"));
        assert_eq!(put(crate::PutOn::New).option_id(), Some("new"));
        assert_eq!(put(crate::PutOn::Lane(Letter::A)).option_id(), Some("A"));
        assert_eq!(LanesHit::Close.option_id(), None);
    }
}
