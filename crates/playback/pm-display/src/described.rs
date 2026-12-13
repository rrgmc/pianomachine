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
//! [`SidePanelLayout::describe`]: crate::SidePanelLayout::describe

use crate::color::Scheme;
use crate::controls::ControlHit;
use crate::frame::PanelId;
use crate::panels::{PanelSection, SideHit};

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
    /// Every hit the control answers to.
    #[must_use]
    pub fn hits(&self) -> Vec<SideHit> {
        match self {
            Self::Info | Self::Value(_) => Vec::new(),
            Self::Switch { hit, .. } | Self::Button { hit, .. } => vec![*hit],
            Self::Stepper { down, up, .. } => vec![*down, *up],
            Self::Choice { hits, .. } => hits.clone(),
            Self::Buttons(buttons) => buttons.iter().map(|(_, hit)| *hit).collect(),
        }
    }
}

impl PanelDescription {
    /// The row whose control is named `id`.
    #[must_use]
    pub fn row(&self, id: &str) -> Option<&DescribedRow> {
        self.groups
            .iter()
            .flat_map(|g| &g.rows)
            .find(|row| row.id() == Some(id))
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

impl PanelSection {
    /// The section's name in the API: `lyrics`, `notes`, `chords`, `keyboard`, `lanes`, `sound`,
    /// `midi-out`, `midi-in`, `language`, `general` or `updates`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Lyrics => "lyrics",
            Self::Notes => "notes",
            Self::Chords => "chords",
            Self::Keyboard => "keyboard",
            Self::Lanes => "lanes",
            Self::Sound => "sound",
            Self::MidiOut => "midi-out",
            Self::MidiIn => "midi-in",
            Self::Language => "language",
            Self::General => "general",
            Self::Updates => "updates",
        }
    }
}

impl SideHit {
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
            Self::LyricsTwoLines => "lyrics-two-lines",
            Self::LyricsPosition(_) => "lyrics-position",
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
            Self::MidiOut => "midi-out",
            Self::MidiIn => "midi-in",
            Self::Thru => "thru",
            Self::Thin => "thin",
            Self::MidiLevel(_) => "midi-level",
            Self::Language => "language",
            Self::InstrumentNames(_) => "instrument-names",
            Self::ViewsFolder => "views-folder",
            Self::Listening(_) => "listening",
            Self::ApiCard => "api-card",
            Self::Bluetooth => "bluetooth",
            Self::DownloadBank => "download-bank",
            Self::ChooseBank => "choose-bank",
            Self::DefaultBank => "default-bank",
            Self::UpdatesAuto => "updates-auto",
            Self::CheckUpdates => "check-updates",
        }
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
            Self::StaffLine(line) => Some(line.name()),
            Self::ScreenOn(choice) => Some(choice.name()),
            Self::RollChords(chords) => Some(chords.name()),
            Self::LyricChords(chords) => Some(chords.name()),
            Self::InstrumentNames(translated) => {
                Some(if translated { "translated" } else { "original" })
            }
            Self::Listening(listening) => Some(listening.name()),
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
        ControlHit::ChordNoteColors => "chord-note-colors",
        ControlHit::StaffNoteColors => "staff-note-colors",
        ControlHit::NeckNames => "neck-names",
        ControlHit::StaffNames => "staff-names",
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Controls;
    use crate::panels::{PanelState, SidePanelLayout};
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
            3,
            "speed and transpose, the clicks, the loop"
        );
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
        assert_eq!(PanelId::from_key("view"), Some(PanelId::View));
        assert_eq!(PanelId::Practice.key(), "practice");
        assert_eq!(PanelSection::MidiOut.key(), "midi-out");
    }
}
