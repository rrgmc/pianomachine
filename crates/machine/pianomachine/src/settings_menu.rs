//! The Settings list: the player's switches used less often than the control strip's, each
//! otherwise only a key, the views folder, and what is still experimental; each a line with its
//! value now, under a heading for the experimental ones.
//!
//! Only what is shown and which line is chosen: the app changes what a line names (see
//! `App::settings_change`). Drawn as the screen's `ChoiceList`, as the Views list is.

use pm_display::{ChoiceList, RollChords};

use crate::words::{say, say_with};

/// What a line of the Settings list changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// The language the app speaks: opens the language list, as Ctrl+L.
    Language,
    /// The General MIDI instrument names translated or in English, as Ctrl+Shift+L.
    InstrumentNames,
    /// The falling notes' names, as K.
    NoteNames,
    /// Every note of a run of one key named, as Shift+K.
    RepeatedNames,
    /// The keys fitted to the section played or the whole song, as Z.
    AutoFit,
    /// The color scheme, as F1 and F2.
    Colors,
    /// The drum lanes always shown, as D.
    DrumsAlways,
    /// The parts list's lights, as N.
    PartLights,
    /// The timeline beside each part of the whole parts list, as G.
    PartTimelines,
    /// The count-in, as Shift+M.
    CountIn,
    /// The click's volume, as `[` and `]`.
    ClickVolume,
    /// The views folder: asks the system for another.
    ViewsFolder,
    /// The heading of what is still experimental: no setting, never selected.
    Experimental,
    /// The chord symbols a song marks, drawn over its lyrics.
    Chords,
    /// The chords on the piano rolls: none, the song's chart, or detected per part.
    RollChords,
    /// The chord that last reached the keyboard, named in each roll's top-right corner.
    LastChord,
    /// A line across the rolls at every beat, the bar's first in a color of its own.
    BeatLines,
}

/// The lines, in the order the list shows them: the language, the screen, the practice aids, the
/// views folder, what is experimental.
pub const LINES: [Line; 17] = [
    Line::Language,
    Line::InstrumentNames,
    Line::NoteNames,
    Line::RepeatedNames,
    Line::AutoFit,
    Line::Colors,
    Line::DrumsAlways,
    Line::PartLights,
    Line::PartTimelines,
    Line::CountIn,
    Line::ClickVolume,
    Line::ViewsFolder,
    Line::Experimental,
    Line::Chords,
    Line::RollChords,
    Line::LastChord,
    Line::BeatLines,
];

/// The lines a rule is drawn above, starting a group.
const GROUPS: [Line; 4] = [
    Line::NoteNames,
    Line::CountIn,
    Line::ViewsFolder,
    Line::Experimental,
];

/// The lines that title a group rather than change anything.
const HEADINGS: [Line; 1] = [Line::Experimental];

/// Whether line `i` is a heading.
fn is_heading(i: usize) -> bool {
    LINES.get(i).is_some_and(|line| HEADINGS.contains(line))
}

/// Each setting's value now, as the list says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Values {
    /// The language the app speaks, by its own name.
    pub language: String,
    /// Whether the instrument names are translated.
    pub translate_instruments: bool,
    /// Whether falling notes carry their names.
    pub note_names: bool,
    /// Whether every note of a run of one key is named.
    pub repeated_names: bool,
    /// Whether the keys fit the section played.
    pub auto_fit: bool,
    /// The color scheme, by its name.
    pub colors: String,
    /// Whether the drum lanes are always shown.
    pub drums_always: bool,
    /// Whether the parts list's lights are on.
    pub part_lights: bool,
    /// Whether the whole parts list has its timelines.
    pub part_timelines: bool,
    /// Whether the count-in is on.
    pub count_in: bool,
    /// The click's volume, in percent.
    pub click_volume: u16,
    /// The views folder, shortened, if this run keeps one.
    pub views_folder: Option<String>,
    /// Whether chord symbols are drawn over the lyrics.
    pub chords: bool,
    /// Which chords the piano rolls show.
    pub roll_chords: RollChords,
    /// Whether the chord that last reached the keyboard is named in each roll's corner.
    pub last_chord: bool,
    /// Whether a line falls across the rolls at every beat.
    pub beat_lines: bool,
}

/// The Settings list, while it is open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Menu {
    /// The line the arrows are on.
    selected: usize,
}

impl Menu {
    /// Moves the arrows' line by `delta`, held to the lines there are, past a heading in the
    /// direction moved (or back, at an end).
    pub fn move_by(&mut self, delta: isize) {
        let last = LINES.len() - 1;
        let mut at = self.selected.saturating_add_signed(delta).min(last);
        let step: isize = if delta < 0 { -1 } else { 1 };
        while is_heading(at) {
            let next = at.saturating_add_signed(step).min(last);
            at = if next == at {
                at.saturating_add_signed(-step).min(last)
            } else {
                next
            };
        }
        self.selected = at;
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Puts the arrows on line `line`, as a click does; a heading leaves them where they are.
    pub fn select(&mut self, line: usize) {
        if !is_heading(line) {
            self.selected = line.min(LINES.len() - 1);
        }
    }

    /// The list as the screen draws it, with the values in `values`.
    pub fn view(&self, values: &Values) -> ChoiceList {
        let on_off = |on: bool| say(if on { "settings-on" } else { "settings-off" });
        let items = LINES
            .iter()
            .map(|line| {
                let (label, value) = match line {
                    Line::Language => ("settings-language", values.language.clone()),
                    Line::InstrumentNames => (
                        "settings-instrument-names",
                        say(if values.translate_instruments {
                            "settings-instruments-translated"
                        } else {
                            "settings-instruments-original"
                        }),
                    ),
                    Line::NoteNames => ("settings-note-names", on_off(values.note_names)),
                    Line::RepeatedNames => {
                        ("settings-repeated-names", on_off(values.repeated_names))
                    }
                    Line::AutoFit => (
                        "settings-auto-fit",
                        say(if values.auto_fit {
                            "settings-fit-section"
                        } else {
                            "settings-fit-song"
                        }),
                    ),
                    Line::Colors => ("settings-colors", values.colors.clone()),
                    Line::DrumsAlways => (
                        "settings-drum-lanes",
                        say(if values.drums_always {
                            "settings-drums-always"
                        } else {
                            "settings-drums-with-part"
                        }),
                    ),
                    Line::PartLights => ("settings-part-lights", on_off(values.part_lights)),
                    Line::PartTimelines => {
                        ("settings-part-timelines", on_off(values.part_timelines))
                    }
                    Line::CountIn => ("settings-count-in", on_off(values.count_in)),
                    Line::ClickVolume => (
                        "settings-click-volume",
                        say_with(
                            "settings-percent",
                            &[("percent", values.click_volume.into())],
                        ),
                    ),
                    Line::Experimental => return say("settings-experimental"),
                    Line::Chords => ("settings-chords", on_off(values.chords)),
                    Line::RollChords => (
                        "settings-roll-chords",
                        say(roll_chords_key(values.roll_chords)),
                    ),
                    Line::LastChord => ("settings-last-chord", on_off(values.last_chord)),
                    Line::BeatLines => ("settings-beat-lines", on_off(values.beat_lines)),
                    Line::ViewsFolder => {
                        return match &values.views_folder {
                            Some(folder) => {
                                say_with("views-folder", &[("folder", folder.as_str().into())])
                            }
                            None => say("views-folder-none"),
                        };
                    }
                };
                say_with(
                    "settings-line",
                    &[("setting", say(label).into()), ("value", value.into())],
                )
            })
            .collect();
        ChoiceList {
            title: say("settings-title"),
            items,
            selected: self.selected,
            current: None,
            hint: say("settings-hint"),
            separators: GROUPS
                .iter()
                .filter_map(|group| LINES.iter().position(|line| line == group))
                .collect(),
            headings: (0..LINES.len()).filter(|&i| is_heading(i)).collect(),
        }
    }
}

/// The catalog key that names `choice` in the list and in the notice.
pub fn roll_chords_key(choice: RollChords) -> &'static str {
    match choice {
        RollChords::Off => "settings-off",
        RollChords::Chart => "settings-roll-chords-chart",
        RollChords::Detected => "settings-roll-chords-detected",
        RollChords::Struck => "settings-roll-chords-struck",
    }
}

/// What line `line` of the list changes; `None` past the end and for a heading.
pub fn line(line: usize) -> Option<Line> {
    LINES.get(line).copied().filter(|l| !HEADINGS.contains(l))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        Values {
            language: "English".into(),
            translate_instruments: true,
            note_names: true,
            repeated_names: false,
            auto_fit: true,
            colors: "by pitch".into(),
            drums_always: false,
            part_lights: true,
            part_timelines: true,
            count_in: true,
            click_volume: 80,
            views_folder: Some("Documents/PianoMachine/Views".into()),
            chords: false,
            roll_chords: RollChords::Off,
            last_chord: false,
            beat_lines: false,
        }
    }

    #[test]
    fn each_line_says_its_setting_and_its_value() {
        let list = Menu::default().view(&values());
        assert_eq!(list.items.len(), LINES.len());
        assert_eq!(list.items[0], "Language: English");
        assert_eq!(list.items[3], "Name repeated notes: off");
        assert_eq!(list.items[5], "Colors: by pitch");
        assert_eq!(list.items[8], "Part timelines: on");
        assert_eq!(list.items[10], "Click volume: 80%");
        assert_eq!(list.items[11], "Views folder: Documents/PianoMachine/Views");
        assert_eq!(list.items[12], "Experimental");
        assert_eq!(list.items[13], "Chords over the lyrics: off");
        assert_eq!(list.items[14], "Chords on the rolls: off");
        assert_eq!(list.items[15], "Last chord in the rolls' corner: off");
        assert_eq!(list.items[16], "Beat lines on the rolls: off");
        let detected = Menu::default().view(&Values {
            roll_chords: RollChords::Detected,
            ..values()
        });
        assert_eq!(detected.items[14], "Chords on the rolls: detected per part");
        let struck = Menu::default().view(&Values {
            roll_chords: RollChords::Struck,
            ..values()
        });
        assert_eq!(
            struck.items[14],
            "Chords on the rolls: detected per part, where struck"
        );
        assert_eq!(list.separators, [2, 9, 11, 12], "rules above each group");
        assert_eq!(list.headings, [12]);
        let none = Menu::default().view(&Values {
            views_folder: None,
            ..values()
        });
        assert!(none.items[11].contains("none yet"));
    }

    #[test]
    fn the_arrows_stay_in_the_list() {
        let mut menu = Menu::default();
        menu.move_by(-1);
        assert_eq!(menu.selected(), 0);
        menu.move_by(100);
        assert_eq!(menu.selected(), LINES.len() - 1);
        menu.select(2);
        assert_eq!(line(menu.selected()), Some(Line::NoteNames));
        assert_eq!(line(LINES.len()), None);
    }

    #[test]
    fn the_arrows_and_a_click_pass_over_a_heading() {
        let mut menu = Menu::default();
        menu.select(11);
        menu.move_by(1);
        assert_eq!(line(menu.selected()), Some(Line::Chords), "down, over it");
        menu.move_by(-1);
        assert_eq!(
            line(menu.selected()),
            Some(Line::ViewsFolder),
            "up, over it"
        );
        menu.select(12);
        assert_eq!(menu.selected(), 11, "a click on it moves nothing");
        assert_eq!(line(12), None, "it changes nothing");
    }
}
