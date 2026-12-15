//! A panel's description both ways: `pm-display`'s [`PanelDescription`] as the API gives it
//! ([`PanelDto::from_description`]), read back from it ([`PanelDto::to_description`]), and a
//! click on a panel drawn from it as the request that does what the click does
//! ([`control_request`]).
//!
//! The app gives its panels out with the first; a device controlling it reads them back with the
//! second, lays them out with `pm_display::SidePanelLayout::from_description` (the app's own rows,
//! so they look and answer as the app's do), and sends the third for each click. Only with the
//! `display` feature, so a crate that serves or calls the API without drawing (the Package
//! Builder) does not build SDL for it.

use pm_display::{
    DescribedControl, DescribedGroup, DescribedRow, DescribedSection, PanelDescription, PanelId,
    PanelSection, SideHit,
};

use crate::dto::{
    ControlDto, ControlValue, GroupDto, NumberDto, OptionDto, PanelDto, RowDto, SectionDto,
    SetControlDto, only_on_the_apps_screen,
};

impl PanelDto {
    /// `described` as the API gives it, with `number` the number behind each stepper, by its
    /// control's name: each control by its kind, each part by the names of its hit
    /// ([`SideHit::control_id`], [`SideHit::option_id`]).
    #[must_use]
    pub fn from_description(
        described: &PanelDescription,
        number: impl Fn(&str) -> Option<NumberDto>,
    ) -> Self {
        Self {
            id: described.id.key().to_owned(),
            title: described.title.clone(),
            groups: (described.groups.iter())
                .map(|group| GroupDto {
                    section: group.section.as_ref().map(|s| SectionDto {
                        id: s.section.name().to_owned(),
                        title: s.title.clone(),
                        hint: s.hint.clone(),
                    }),
                    rows: (group.rows.iter())
                        .map(|row| RowDto {
                            id: row.id().map(str::to_owned),
                            label: row.label.clone(),
                            hint: row.hint.clone(),
                            control: control_dto(row, &number),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    /// The panel described, read back: what a device controlling the app lays out and draws it
    /// from. `None` for a panel this build does not know.
    ///
    /// Read leniently, as the app and the device may be of different versions: a section this
    /// build does not know is a group with no heading, and a control whose names it does not
    /// know ([`SideHit::from_names`]) keeps its row's words with nothing to press, a choice and a
    /// stepper showing their value.
    #[must_use]
    pub fn to_description(&self) -> Option<PanelDescription> {
        Some(PanelDescription {
            id: PanelId::from_key(&self.id)?,
            title: self.title.clone(),
            groups: (self.groups.iter())
                .map(|group| DescribedGroup {
                    section: (group.section.as_ref()).and_then(|s| {
                        Some(DescribedSection {
                            section: PanelSection::from_name(&s.id)?,
                            title: s.title.clone(),
                            hint: s.hint.clone(),
                        })
                    }),
                    rows: (group.rows.iter())
                        .map(|row| DescribedRow {
                            label: row.label.clone(),
                            hint: row.hint.clone(),
                            control: described_control(row),
                        })
                        .collect(),
                })
                .collect(),
        })
    }
}

/// `row`'s control as the API gives it.
fn control_dto(row: &DescribedRow, number: impl Fn(&str) -> Option<NumberDto>) -> ControlDto {
    let option = |label: &str, hit: SideHit| OptionDto {
        id: hit.option_id().map(str::to_owned),
        label: label.to_owned(),
    };
    match &row.control {
        DescribedControl::Info => ControlDto::Info,
        DescribedControl::Unavailable => ControlDto::Unavailable,
        DescribedControl::Value(value) => ControlDto::Value {
            value: value.clone(),
        },
        DescribedControl::Switch { on, .. } => ControlDto::Switch { on: *on },
        DescribedControl::Stepper { value, .. } => ControlDto::Stepper {
            value: value.clone(),
            number: row.id().and_then(number),
        },
        DescribedControl::Choice {
            options,
            chosen,
            hits,
        } => ControlDto::Choice {
            options: (options.iter().zip(hits))
                .map(|(label, hit)| option(label, *hit))
                .collect(),
            chosen: *chosen,
        },
        DescribedControl::Button { label, .. } => ControlDto::Button {
            label: label.clone(),
        },
        DescribedControl::Buttons(buttons) => ControlDto::Buttons {
            buttons: (buttons.iter())
                .map(|(label, hit)| option(label, *hit))
                .collect(),
        },
    }
}

/// `row`'s control read back, each part's hit from its names; as [`PanelDto::to_description`]
/// says, a control whose names this build does not know is shown with nothing to press.
fn described_control(row: &RowDto) -> DescribedControl {
    let id = row.id.as_deref().unwrap_or_default();
    let named = |option: Option<&str>| SideHit::from_names(id, option);
    let fallback = |value: Option<&str>| {
        value.map_or(DescribedControl::Info, |value| {
            DescribedControl::Value(value.to_owned())
        })
    };
    match &row.control {
        ControlDto::Info => DescribedControl::Info,
        ControlDto::Unavailable => DescribedControl::Unavailable,
        ControlDto::Value { value } => DescribedControl::Value(value.clone()),
        ControlDto::Switch { on } => named(None).map_or(DescribedControl::Info, |hit| {
            DescribedControl::Switch { on: *on, hit }
        }),
        ControlDto::Stepper { value, .. } => match (named(Some("down")), named(Some("up"))) {
            (Some(down), Some(up)) => DescribedControl::Stepper {
                value: value.clone(),
                down,
                up,
            },
            _ => fallback(Some(value)),
        },
        ControlDto::Choice { options, chosen } => {
            let hits: Option<Vec<SideHit>> = (options.iter().enumerate())
                .map(|(at, option)| match &option.id {
                    Some(name) => named(Some(name)),
                    None => SideHit::line(id, at),
                })
                .collect();
            match hits {
                Some(hits) => DescribedControl::Choice {
                    options: options.iter().map(|o| o.label.clone()).collect(),
                    chosen: *chosen,
                    hits,
                },
                None => fallback(Some(
                    (chosen.and_then(|at| options.get(at)))
                        .map_or("", |option| option.label.as_str()),
                )),
            }
        }
        ControlDto::Button { label } => {
            named(None).map_or(DescribedControl::Info, |hit| DescribedControl::Button {
                label: label.clone(),
                hit,
            })
        }
        ControlDto::Buttons { buttons } => {
            let known: Vec<(String, SideHit)> = (buttons.iter())
                .filter_map(|b| Some((b.label.clone(), named(b.id.as_deref())?)))
                .collect();
            if known.is_empty() {
                DescribedControl::Info
            } else {
                DescribedControl::Buttons(known)
            }
        }
    }
}

/// What a client sends to do what a click on a panel does: `POST` to `path` (under
/// [`crate::API_PATH`]) with `body`.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlRequest {
    /// `/panels/{panel}/controls/{control}`.
    pub path: String,
    /// The value: a switch's new state, a stepper's `"down"` or `"up"`, a choice's option by its
    /// name (by its place where it has none), one of a row of buttons by its name; none for a
    /// button, `{}`.
    pub body: SetControlDto,
}

/// The request that does what a click on `hit` does on `panel`, as
/// `POST /panels/{panel}/controls/{control}` takes it (`handlers::set_control`); `None` for a hit
/// no row of the panel answers to (Close, a heading's fold, which a client does itself) and for
/// a control only the app's own screen may press ([`only_on_the_apps_screen`]), which the route
/// refuses.
///
/// A switch is sent the state it is to take, not turned over, so a click sent twice, or after
/// the app turned it already, leaves it as the person saw it set.
#[must_use]
pub fn control_request(panel: &PanelDescription, hit: SideHit) -> Option<ControlRequest> {
    let control = hit.control_id();
    if only_on_the_apps_screen(control) {
        return None;
    }
    let row = (panel.groups.iter().flat_map(|g| &g.rows))
        .find(|row| row.control.hits().contains(&hit))?;
    let name = || {
        hit.option_id()
            .map(|name| ControlValue::Name(name.to_owned()))
    };
    let value = match &row.control {
        DescribedControl::Switch { on, .. } => Some(ControlValue::Bool(!on)),
        DescribedControl::Stepper { .. } => name(),
        DescribedControl::Choice { hits, .. } => name().or_else(|| {
            let at = hits.iter().position(|h| *h == hit)?;
            Some(ControlValue::Number(i64::try_from(at).ok()?))
        }),
        DescribedControl::Buttons(buttons) if buttons.len() > 1 => name(),
        _ => None,
    };
    Some(ControlRequest {
        path: format!("/panels/{}/controls/{control}", panel.id.key()),
        body: SetControlDto { value },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_display::{
        ApiRows, BankChoices, ControlHit, Controls, Listening, MidiSettings, PanelState,
        SidePanelLayout, UpdateRows,
    };
    use sm_locale::Locale;

    /// A state with every row the panels can show.
    fn every_row(wait_input: bool) -> PanelState {
        PanelState {
            controls: Controls {
                speed: 80,
                transpose: -2,
                metronome: true,
                names: true,
                bends: true,
                midi: true,
                wait_input,
                loop_a: Some(4_000_000),
                ..Controls::default()
            },
            click_volume: 100,
            lyrics_position: Some(pm_display::LyricsPosition::Top),
            has_chord_part: true,
            color_guide: true,
            by_channel: Some(true),
            played_chord: Some((true, "C4".into())),
            input_keyboard: Some((true, "61 keys".into())),
            bank: "GeneralUser GS".into(),
            bank_status: Some("Downloading: 40%".into()),
            bank_choices: BankChoices {
                download: Some("Colombo GM GS2, 274 MB".into()),
                choose: true,
                chosen: true,
            },
            midi: Some(MidiSettings {
                bluetooth: true,
                ..MidiSettings::default()
            }),
            language: "English".into(),
            views_folder: Some("Views".into()),
            views_folder_choice: true,
            screen_on: Some(pm_display::ScreenOn::Always),
            api: Some(ApiRows {
                listening: Listening::HomeNetwork,
                address: Some("http://pianomachine.local:7370".into()),
            }),
            updates: Some(UpdateRows {
                auto: true,
                status: "Version 1.0".into(),
            }),
            note_timing_ms: -120,
            ..PanelState::default()
        }
    }

    /// Every panel the app describes, whole and as a client sees it, its lists offered as choices
    /// as the app offers them.
    fn every_panel() -> Vec<PanelDescription> {
        let mut panels = Vec::new();
        for wait_input in [false, true] {
            for locale in [Locale::English, Locale::BrazilianPortuguese] {
                for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
                    let mut whole = SidePanelLayout::describe(locale, id, &every_row(wait_input));
                    panels.push(whole.clone());
                    whole.offer_choice(
                        SideHit::Language,
                        vec!["System".into(), "English".into(), "Português".into()],
                        Some(1),
                        vec![
                            SideHit::SetLanguage(None),
                            SideHit::SetLanguage(Some(Locale::English)),
                            SideHit::SetLanguage(Some(Locale::BrazilianPortuguese)),
                        ],
                    );
                    whole.offer_choice(
                        SideHit::MidiOut,
                        vec!["Built-in".into(), "Port 1".into()],
                        Some(0),
                        vec![SideHit::MidiOutLine(0), SideHit::MidiOutLine(1)],
                    );
                    panels.push(whole.clone().for_clients());
                    panels.push(whole);
                }
            }
        }
        panels
    }

    #[test]
    fn a_panel_is_given_with_its_names_and_its_steppers_numbers() {
        let state = PanelState {
            controls: Controls {
                speed: 80,
                ..Controls::default()
            },
            ..PanelState::default()
        };
        let described =
            SidePanelLayout::describe(sm_locale::Locale::English, PanelId::Practice, &state);
        let speed = NumberDto {
            value: 80,
            min: 25,
            max: 150,
            step: 5,
        };
        let panel =
            PanelDto::from_description(&described, |name| (name == "speed").then_some(speed));
        assert_eq!(panel.id, "practice");
        let row = (panel.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.id.as_deref() == Some("speed"))
            .expect("speed");
        assert_eq!(
            row.control,
            ControlDto::Stepper {
                value: "80%".to_owned(),
                number: Some(speed),
            }
        );
        let view = PanelDto::from_description(
            &SidePanelLayout::describe(sm_locale::Locale::English, PanelId::View, &state),
            |_| None,
        );
        let colors = (view.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.id.as_deref() == Some("colors"))
            .expect("colors");
        let ControlDto::Choice { options, .. } = &colors.control else {
            panic!("a choice");
        };
        let ids: Vec<_> = options.iter().map(|o| o.id.as_deref()).collect();
        assert_eq!(ids, [Some("pitch"), Some("part"), Some("octave")]);
        assert_eq!(
            view.groups[0].section.as_ref().map(|s| s.id.as_str()),
            Some("lyrics")
        );
    }

    #[test]
    fn a_panel_given_out_reads_back_as_it_was_described() {
        // As a client is given it: the bank's row of the whole panel names both its buttons
        // `choose-bank`, which no client is given.
        for panel in every_panel().into_iter().map(PanelDescription::for_clients) {
            let dto = PanelDto::from_description(&panel, |_| None);
            // Over the wire and back.
            let json = serde_json::to_string(&dto).expect("written");
            let read: PanelDto = serde_json::from_str(&json).expect("read");
            assert_eq!(read.to_description().as_ref(), Some(&panel), "{json}");
        }
    }

    #[test]
    fn what_a_newer_app_adds_is_shown_with_nothing_to_press() {
        let row = |id: &str, control: ControlDto| RowDto {
            id: Some(id.to_owned()),
            label: "New".into(),
            hint: None,
            control,
        };
        let dto = PanelDto {
            id: "view".into(),
            title: "View".into(),
            groups: vec![GroupDto {
                section: Some(SectionDto {
                    id: "a-newer-section".into(),
                    title: "Newer".into(),
                    hint: String::new(),
                }),
                rows: vec![
                    row("a-newer-switch", ControlDto::Switch { on: true }),
                    row(
                        "a-newer-choice",
                        ControlDto::Choice {
                            options: vec![OptionDto {
                                id: Some("one".into()),
                                label: "One".into(),
                            }],
                            chosen: Some(0),
                        },
                    ),
                    row(
                        "a-newer-stepper",
                        ControlDto::Stepper {
                            value: "3".into(),
                            number: None,
                        },
                    ),
                ],
            }],
        };
        let read = dto.to_description().expect("a panel this build knows");
        assert_eq!(read.groups[0].section, None);
        let controls: Vec<&DescribedControl> =
            read.groups[0].rows.iter().map(|r| &r.control).collect();
        assert_eq!(
            controls,
            [
                &DescribedControl::Info,
                &DescribedControl::Value("One".into()),
                &DescribedControl::Value("3".into()),
            ]
        );
        let unknown = PanelDto {
            id: "a-newer-panel".into(),
            ..dto
        };
        assert_eq!(unknown.to_description(), None);
    }

    /// The control and the value of `hit`'s request on `panel`.
    fn request(panel: &PanelDescription, hit: SideHit) -> Option<(String, Option<ControlValue>)> {
        control_request(panel, hit).map(|r| (r.path, r.body.value))
    }

    #[test]
    fn a_click_is_the_request_that_does_what_it_does() {
        let state = every_row(true);
        let practice = SidePanelLayout::describe(Locale::English, PanelId::Practice, &state);
        let name = |s: &str| Some(ControlValue::Name(s.to_owned()));
        assert_eq!(
            request(&practice, SideHit::Control(ControlHit::Faster)),
            Some(("/panels/practice/controls/speed".into(), name("up")))
        );
        // A switch is sent the state it is to take.
        assert_eq!(
            request(&practice, SideHit::Control(ControlHit::Metronome)),
            Some((
                "/panels/practice/controls/metronome".into(),
                Some(ControlValue::Bool(false))
            ))
        );
        // The loop's buttons, two of them with a start set.
        assert_eq!(
            request(&practice, SideHit::Control(ControlHit::LoopB)),
            Some(("/panels/practice/controls/loop".into(), name("end")))
        );

        let view = SidePanelLayout::describe(Locale::English, PanelId::View, &state);
        assert_eq!(
            request(
                &view,
                SideHit::Control(ControlHit::Scheme(pm_display::Scheme::Part))
            ),
            Some(("/panels/view/controls/colors".into(), name("part")))
        );
        // Not a row's: the panel's own.
        assert_eq!(request(&view, SideHit::Close), None);
        assert_eq!(
            request(&view, SideHit::Fold(PanelSection::Notes)),
            None,
            "a client folds its own"
        );
        // Not on this panel.
        assert_eq!(request(&view, SideHit::Control(ControlHit::Faster)), None);

        let mut settings = SidePanelLayout::describe(Locale::English, PanelId::Settings, &state);
        // Only the app's own screen presses these.
        assert_eq!(request(&settings, SideHit::ChooseBank), None);
        assert_eq!(request(&settings, SideHit::ApiCard), None);
        // One button alone is pressed with no value.
        assert_eq!(
            request(&settings, SideHit::DownloadBank),
            Some(("/panels/settings/controls/download-bank".into(), None))
        );
        // A port, which has no name, by its place.
        settings.offer_choice(
            SideHit::MidiOut,
            vec!["Built-in".into(), "Port 1".into()],
            Some(0),
            vec![SideHit::MidiOutLine(0), SideHit::MidiOutLine(1)],
        );
        assert_eq!(
            request(&settings, SideHit::MidiOutLine(1)),
            Some((
                "/panels/settings/controls/midi-out".into(),
                Some(ControlValue::Number(1))
            ))
        );
    }

    #[test]
    fn every_click_on_a_panel_a_client_sees_has_a_request() {
        for panel in every_panel() {
            let seen = panel.for_clients();
            for row in seen.groups.iter().flat_map(|g| &g.rows) {
                for hit in row.control.hits() {
                    let sent = control_request(&seen, hit);
                    assert!(sent.is_some(), "{:?}: {row:?}", seen.id);
                }
            }
        }
    }
}
