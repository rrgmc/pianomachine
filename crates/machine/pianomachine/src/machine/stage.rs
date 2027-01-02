//! The Stage, the lanes and the parts as the API sees them: [`App::stage_dto`] says what the
//! Stage's boxes, the Lanes panel and the Parts panel show, and [`App::stage_command`] changes them
//! by what a click on Arrange or on those panels runs.
//!
//! **Described from the panels' own lists.** A lane's settings and the values each takes, *New
//! lane*'s list and each part's lane chip's come from [`LanesView::describe`], the lists the
//! Lanes panel hangs from its buttons, and a value is set by pressing its item's hit through
//! [`App::lanes_click`], so the API offers what a click offers and does what it does. The boxes and
//! the dividers are [`Layout::rects`] and [`Layout::dividers`] on the stage as the screen last laid
//! it out, in shares of it; a divider is moved by [`Layout::drag`] with the pointer where the share
//! asked for puts it, so it snaps as a drag does; a lane is dropped by [`Layout::dock`] or
//! [`Layout::swap`], as Arrange drops it.

use pm_api::ControlError;
use pm_api::dto::{
    ChordPartDto, ControlValue, DividerDto, LaneDto, LaneSettingDto, NewLaneOptionDto, OptionDto,
    PartDto, RectDto, ShapeDto, StageCommand, StageDto,
};
use pm_display::color::Rgb;
use pm_display::layout::Drop as LaneDrop;
use pm_display::view::Spotlit;
use pm_display::{
    DescribedOption, Edge, LaneSetting, LaneShows, LanesDescription, LanesHit, LanesView, Layout,
    Letter, NewLaneOf, Screen, Split,
};
use pm_machine_core::words::{self, say, say_with};
use sdl3::render::FRect;

use crate::{App, LANE_NAME_MAX};

/// `#rrggbb`.
fn hex((r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The color `#rrggbb` names, either case.
fn parse_hex(text: &str) -> Option<Rgb> {
    let hex = text.trim().strip_prefix('#').filter(|h| h.len() == 6)?;
    let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some((byte(0)?, byte(2)?, byte(4)?))
}

/// A share of the stage kept to four places, so a box that did not move says the same.
fn share(value: f32) -> f32 {
    (value * 10_000.0).round() / 10_000.0
}

/// `rect` in shares of `area`.
fn unit(rect: FRect, area: FRect) -> RectDto {
    RectDto {
        x: share((rect.x - area.x) / area.w.max(1.0)),
        y: share((rect.y - area.y) / area.h.max(1.0)),
        w: share(rect.w / area.w.max(1.0)),
        h: share(rect.h / area.h.max(1.0)),
    }
}

/// The edge, or the middle, a client drops a lane on, by name.
fn drop_named(name: &str) -> Option<LaneDrop> {
    Some(match name {
        "left" => LaneDrop::Edge(Edge::Left),
        "right" => LaneDrop::Edge(Edge::Right),
        "top" => LaneDrop::Edge(Edge::Top),
        "bottom" => LaneDrop::Edge(Edge::Bottom),
        "middle" => LaneDrop::Middle,
        _ => return None,
    })
}

/// The items of a list as options, the ones that cannot be picked left out unless chosen, and
/// the place of the one chosen.
fn options(items: &[DescribedOption<LanesHit>]) -> (Vec<OptionDto>, Option<usize>) {
    let offered: Vec<&DescribedOption<LanesHit>> =
        items.iter().filter(|o| o.enabled || o.checked).collect();
    let chosen = offered.iter().position(|o| o.checked);
    let options = offered
        .into_iter()
        .map(|o| OptionDto {
            id: o.hit.option_id().map(str::to_owned),
            label: o.label.clone(),
        })
        .collect();
    (options, chosen)
}

/// What a value that is not one the setting takes says.
fn wrong(what: &str) -> ControlError {
    ControlError::Rejected(format!("that is not a value `{what}` takes"))
}

impl App {
    /// The lanes and the parts as the Lanes panel would show them, described.
    fn lanes_described(&self) -> LanesDescription {
        let lines = self.parts_lines();
        let lanes = self.lane_lines();
        let chord_part = self.chord_part_choice();
        let loaded = self.loaded.as_ref();
        let view = LanesView {
            lanes: &lanes,
            parts: &lines,
            cursor: None,
            opened: &[],
            slim: false,
            list: None,
            list_scroll: 0.0,
            free: loaded.and_then(|l| l.lanes.free()),
            has_chart: loaded.is_some_and(|l| l.has_chart()),
            has_lyrics: loaded.is_some_and(|l| l.has_lyrics()),
            lyrics_taken: loaded.and_then(|l| l.lanes.lyrics_lane()),
            arranging: false,
            remove_armed: None,
            timelines: None,
            editing: true,
            key: loaded.and_then(|l| self.screen.key(&l.song)),
            chord_part: chord_part.as_ref(),
        };
        view.describe(words::locale())
    }

    /// The stage the lanes stand on, in its own pixels, as the screen last laid it out: the
    /// stage whole until it has.
    fn stage_area(&self) -> FRect {
        let stage = self.stage();
        self.screen
            .layout_area()
            .filter(|a| a.w > 0.0 && a.h > 0.0)
            .unwrap_or(FRect::new(0.0, 0.0, stage.w.max(1.0), stage.h.max(1.0)))
    }

    /// The layout the Stage stands in: the compact shape on a compact screen, else the lanes' own.
    fn stage_layout(&self) -> Option<Layout> {
        let loaded = self.loaded.as_ref()?;
        self.compact_layout()
            .or_else(|| Some(loaded.lanes.layout().clone()))
    }

    /// The Stage, the lanes and the parts as the API gives them; `None` with no song open.
    pub(crate) fn stage_dto(&self) -> Option<StageDto> {
        let loaded = self.loaded.as_ref()?;
        let locale = words::locale();
        let described = self.lanes_described();
        let lines = self.parts_lines();
        let area = self.stage_area();
        let layout = self.stage_layout()?;
        let shown = |letter: Letter| loaded.lanes.shown(letter);
        let rects = layout.rects(area, shown, Screen::BOX_GAP);
        let arrange = !self.compact();
        let lanes = described
            .lanes
            .iter()
            .filter_map(|lane| {
                let letter = lane.letter;
                let kept = loaded.lanes.lane(letter)?;
                Some(LaneDto {
                    letter: letter.to_string(),
                    name: kept.name.clone(),
                    called: lane.called.clone(),
                    default_name: loaded.lane_default_name(letter),
                    badge: lane.badge.clone(),
                    shows: kept.shows.name().to_owned(),
                    color: hex(letter.color()),
                    i_play: kept.i_play,
                    solo: kept.solo,
                    hidden: kept.hidden,
                    sounds: lane.sounds,
                    wait: loaded.lanes.is_wait(letter),
                    can_wait: loaded.lanes.can_wait(letter),
                    parts: loaded.lanes.parts_on(letter),
                    settings: lane
                        .settings
                        .iter()
                        .map(|setting| {
                            let (options, chosen) = options(&setting.options);
                            LaneSettingDto {
                                id: setting.setting.name().to_owned(),
                                label: setting.label.clone(),
                                value: setting.value.clone(),
                                options,
                                chosen,
                            }
                        })
                        .collect(),
                    rect: (rects.iter())
                        .find(|(l, _)| *l == letter)
                        .map(|(_, r)| unit(*r, area)),
                })
            })
            .collect();
        let dividers = if arrange {
            (layout.dividers(area, shown, Screen::BOX_GAP).into_iter())
                .map(|d| {
                    let (start, length, gap, at) = match d.split {
                        Split::Across => (d.span.x, d.span.w, d.gap.w, d.gap.x),
                        Split::Down => (d.span.y, d.span.h, d.gap.h, d.gap.y),
                    };
                    let ratio = (at - start) / (length - gap).max(1.0);
                    DividerDto {
                        id: d.id,
                        split: match d.split {
                            Split::Across => "across",
                            Split::Down => "down",
                        }
                        .to_owned(),
                        percent: (ratio * 100.0).round().clamp(0.0, 100.0) as u8,
                        gap: unit(d.gap, area),
                        span: unit(d.span, area),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let shapes = if arrange {
            let (shapes, current) = loaded.shapes();
            (shapes.iter().enumerate())
                .map(|(i, shape)| ShapeDto {
                    layout: shape.to_text(),
                    name: shape.name(locale),
                    current: current == Some(i),
                })
                .collect()
        } else {
            (self.compact_shapes().iter())
                .map(|shape| ShapeDto {
                    layout: shape.to_text(),
                    name: shape.name(locale),
                    current: shape.same_shape(&layout),
                })
                .collect()
        };
        let parts = (lines.iter().enumerate())
            .map(|(part, line)| {
                let (lanes, chosen) = described
                    .part_lanes
                    .get(part)
                    .map_or_else(|| (Vec::new(), None), |chip| options(chip));
                PartDto {
                    name: line.name.clone(),
                    lane: loaded.lanes.part_lane(part).map(|l| l.to_string()),
                    muted: loaded.muted.get(part).copied().unwrap_or_default(),
                    solo: loaded.solo.get(part).copied().unwrap_or_default(),
                    color: hex(line.icon_color),
                    own_color: loaded.part_color.get(part).is_some_and(Option::is_some),
                    chord_part: line.chords,
                    kind: line.kind.name().to_owned(),
                    sings: line.sings,
                    off_lane: line.off_lane,
                    lanes,
                    chosen,
                }
            })
            .collect();
        let new_lane = (described.new_lane.iter())
            .filter_map(|option| {
                let (part, shows) = match option.hit {
                    LanesHit::NewLaneWith(NewLaneOf::Part(part)) => (Some(part), None),
                    LanesHit::NewLaneWith(NewLaneOf::Chords) => (None, Some(LaneShows::Chords)),
                    LanesHit::NewLaneWith(NewLaneOf::Lyrics) => (None, Some(LaneShows::Lyrics)),
                    _ => return None,
                };
                Some(NewLaneOptionDto {
                    part,
                    shows: shows.map(|s| s.name().to_owned()),
                    label: option.label.clone(),
                    enabled: option.enabled,
                })
            })
            .collect();
        let chord_part = self.chord_part_choice().map(|choice| ChordPartDto {
            chosen: choice.choices.iter().position(|(p, _)| *p == choice.chosen),
            options: (choice.choices.iter())
                .map(|(part, label)| OptionDto {
                    id: Some(part.map_or_else(|| "auto".to_owned(), |p| p.to_string())),
                    label: label.clone(),
                })
                .collect(),
        });
        Some(StageDto {
            every: loaded.every(),
            band: self.band_wanted(),
            arrange,
            aspect: share(area.w / area.h.max(1.0)),
            layout: layout.to_text(),
            lanes,
            dividers,
            shapes,
            parts,
            new_lane,
            chord_part,
            free: loaded.lanes.free().map(|l| l.to_string()),
            has_chart: loaded.has_chart(),
            has_lyrics: loaded.has_lyrics(),
            key: self.screen.key(&loaded.song).map(|key| key.name()),
        })
    }

    /// Lane `name` of the song open, or why not.
    fn lane_named(&self, name: &str) -> Result<Letter, ControlError> {
        Letter::parse(name)
            .filter(|&letter| {
                (self.loaded.as_ref()).is_some_and(|l| l.lanes.lane(letter).is_some())
            })
            .ok_or_else(|| ControlError::Unknown(format!("the song has no lane `{name}`")))
    }

    /// Does `command` to the Stage, a lane or a part of the song open, as a click there would,
    /// and answers the Stage as it is then.
    pub(crate) fn stage_command(
        &mut self,
        command: StageCommand,
    ) -> Result<StageDto, ControlError> {
        if self.loaded.is_none() {
            return Err(ControlError::NoSong);
        }
        match command {
            StageCommand::Every(every) => self.set_every(every),
            StageCommand::Band(band) => self.set_band(band),
            StageCommand::Divider(id, percent) => self.set_divider(id, percent)?,
            StageCommand::Move { lane, onto, to } => {
                let lane = self.lane_named(&lane)?;
                let onto = self.lane_named(&onto)?;
                let drop = drop_named(&to).ok_or_else(|| wrong("to"))?;
                self.arrangeable()?;
                let shown = (self.loaded.as_ref()).is_some_and(|l| {
                    l.lanes.layout().contains(lane) && l.lanes.layout().contains(onto)
                });
                if lane == onto || !shown {
                    return Err(ControlError::Rejected(format!(
                        "lane {lane} cannot be dropped on lane {onto}"
                    )));
                }
                // As Arrange, All parts gives way to the Stage.
                if self.loaded.as_ref().is_some_and(|l| l.every()) {
                    self.set_every(false);
                }
                if let Some(loaded) = &mut self.loaded {
                    loaded.drop_lane(lane, (onto, drop));
                }
            }
            StageCommand::Layout(text) => {
                let shape =
                    Layout::parse(&text).map_err(|e| ControlError::Rejected(e.to_string()))?;
                if self.compact() {
                    self.edit_lanes(|lanes| lanes.set_layout(shape));
                } else {
                    let size = self.stage_size();
                    if let Some(loaded) = &mut self.loaded {
                        loaded.set_shape(shape, size);
                    }
                }
            }
            StageCommand::NewLane(with) => {
                let hit = match (with.part, with.shows.as_deref()) {
                    (Some(part), None) => LanesHit::NewLaneWith(NewLaneOf::Part(part)),
                    (None, Some("chords")) => LanesHit::NewLaneWith(NewLaneOf::Chords),
                    (None, Some("lyrics")) => LanesHit::NewLaneWith(NewLaneOf::Lyrics),
                    _ => return Err(wrong("shows")),
                };
                let described = self.lanes_described();
                let offered = (described.new_lane.iter())
                    .find(|o| o.hit == hit)
                    .ok_or_else(|| ControlError::Unknown("New lane offers no such lane".into()))?;
                if !offered.enabled {
                    let max = self.lane_max();
                    let full = self
                        .loaded
                        .as_ref()
                        .is_none_or(|l| l.lanes.free().is_none());
                    return Err(ControlError::Rejected(match (full, with.part) {
                        (false, Some(part)) => {
                            say_with("lanes-alone", &[("part", (part + 1).into())])
                        }
                        _ => say_with("lanes-at-most", &[("count", max.into())]),
                    }));
                }
                self.lanes_click(hit);
            }
            StageCommand::RemoveLane(lane) => {
                let letter = self.lane_named(&lane)?;
                // The second click Remove lane asks for, given at once.
                self.lane_remove_asked = None;
                self.edit_lanes(|lanes| lanes.remove(letter));
                self.lanes_opened.retain(|&l| l != letter);
            }
            StageCommand::ClearLanes => self.clear_lanes(),
            StageCommand::RenameLane(lane, name) => {
                let letter = self.lane_named(&lane)?;
                if self.lane_naming.as_ref().is_some_and(|(l, _)| *l == letter) {
                    self.lane_naming = None;
                }
                let name: String = name.trim().chars().take(LANE_NAME_MAX).collect();
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.name = name));
            }
            StageCommand::SwapLetters(a, b) => {
                let (a, b) = (self.lane_named(&a)?, self.lane_named(&b)?);
                if a != b {
                    self.lanes_click(LanesHit::SwapLetters(a, b));
                }
            }
            StageCommand::LaneSetting {
                lane,
                setting,
                value,
            } => self.set_lane_setting(&lane, &setting, value)?,
            StageCommand::PartSetting {
                part,
                setting,
                value,
            } => self.set_part_setting(part, &setting, value)?,
            StageCommand::ChordPart(part) => {
                let choice = self
                    .chord_part_choice()
                    .ok_or_else(|| ControlError::Rejected(say("settings-chord-part-none")))?;
                if !choice.choices.iter().any(|(p, _)| *p == part) {
                    return Err(ControlError::Unknown(format!(
                        "part {} names no chords",
                        part.map_or(0, |p| p + 1)
                    )));
                }
                self.set_chord_part(part);
            }
            StageCommand::Spotlight(part) => {
                let loaded = self.loaded.as_mut().ok_or(ControlError::NoSong)?;
                if part >= loaded.parts.parts.len() {
                    return Err(ControlError::Unknown(format!(
                        "the song has no part {part}"
                    )));
                }
                loaded.pick(part);
                self.spotlight = Some((Spotlit::part(part), std::time::Instant::now()));
            }
            StageCommand::SpotlightLane(lane) => {
                let letter = self.lane_named(&lane)?;
                let loaded = self.loaded.as_ref().ok_or(ControlError::NoSong)?;
                let on = (0..loaded.lanes.parts())
                    .filter(|&p| loaded.lanes.part_lane(p) == Some(letter));
                self.spotlight = Some((Spotlit::parts(on), std::time::Instant::now()));
            }
            StageCommand::Pick(part) => {
                let loaded = self.loaded.as_mut().ok_or(ControlError::NoSong)?;
                if part >= loaded.parts.parts.len() {
                    return Err(ControlError::Unknown(format!(
                        "the song has no part {part}"
                    )));
                }
                loaded.pick(part);
            }
            StageCommand::OpenLane(lane, open) => {
                let letter = self.lane_named(&lane)?;
                let opened = self.lanes_opened.contains(&letter);
                if open && !opened {
                    self.lanes_opened.push(letter);
                } else if !open {
                    self.lanes_opened.retain(|&l| l != letter);
                }
            }
            StageCommand::Reset => {
                // The second press Reset asks for, given at once.
                self.reset_asked = Some(std::time::Instant::now());
                self.reset_parts();
            }
        }
        self.stage_dto().ok_or(ControlError::NoSong)
    }

    /// Refused on a compact screen, whose lanes stand in shapes only.
    fn arrangeable(&self) -> Result<(), ControlError> {
        if self.compact() {
            return Err(ControlError::Rejected(
                "the lanes stand in shapes only on this screen".to_owned(),
            ));
        }
        Ok(())
    }

    /// Moves divider `id` to `percent` of its split, as a drag puts it there: snapped, and kept
    /// from leaving either side too small.
    fn set_divider(&mut self, id: usize, percent: i64) -> Result<(), ControlError> {
        self.arrangeable()?;
        let area = self.stage_area();
        let loaded = self.loaded.as_ref().ok_or(ControlError::NoSong)?;
        let shown = |letter: Letter| loaded.lanes.shown(letter);
        let divider = (loaded.lanes.layout().dividers(area, shown, Screen::BOX_GAP))
            .into_iter()
            .find(|d| d.id == id)
            .ok_or_else(|| ControlError::Unknown(format!("the Stage has no divider {id}")))?;
        let ratio = percent.clamp(0, 100) as f32 / 100.0;
        let (span, gap) = (divider.span, divider.gap);
        let at = match divider.split {
            Split::Across => (
                span.x + gap.w / 2.0 + ratio * (span.w - gap.w),
                span.y + span.h / 2.0,
            ),
            Split::Down => (
                span.x + span.w / 2.0,
                span.y + gap.h / 2.0 + ratio * (span.h - gap.h),
            ),
        };
        if let Some(loaded) = &mut self.loaded {
            loaded.drag_divider(id, at, area);
        }
        Ok(())
    }

    /// Sets one of lane `lane`'s switches or settings to `value`, as its card or its settings'
    /// lists would.
    fn set_lane_setting(
        &mut self,
        lane: &str,
        setting: &str,
        value: Option<ControlValue>,
    ) -> Result<(), ControlError> {
        let letter = self.lane_named(lane)?;
        let described = self.lanes_described();
        let card = (described.lanes.iter())
            .find(|l| l.letter == letter)
            .ok_or_else(|| ControlError::Unknown(format!("the song has no lane `{lane}`")))?;
        let kept = (self.loaded.as_ref())
            .and_then(|l| l.lanes.lane(letter))
            .cloned()
            .ok_or(ControlError::NoSong)?;
        if setting == "wait" {
            let can = (self.loaded.as_ref()).is_some_and(|l| l.lanes.can_wait(letter));
            let on = (self.loaded.as_ref()).is_some_and(|l| l.lanes.is_wait(letter));
            return match value {
                _ if !can => Err(ControlError::Unknown(format!(
                    "lane {letter} has no `wait`: only a lane of notes is waited on"
                ))),
                None | Some(ControlValue::Bool(true)) => {
                    if !on {
                        self.lanes_click(LanesHit::Wait(letter));
                    }
                    Ok(())
                }
                // One lane of notes is always the one waited on: another is made it instead.
                Some(ControlValue::Bool(false)) if on => Err(ControlError::Rejected(format!(
                    "lane {letter} stays the one waited on until another is made it"
                ))),
                Some(ControlValue::Bool(false)) => Ok(()),
                Some(_) => Err(wrong(setting)),
            };
        }
        let switch = match setting {
            "i-play" if card.sounds => Some((kept.i_play, LanesHit::IPlay(letter))),
            "solo" if card.sounds => Some((kept.solo, LanesHit::Solo(letter))),
            "hide" => Some((kept.hidden, LanesHit::Hide(letter))),
            _ => None,
        };
        if let Some((on, hit)) = switch {
            let wanted = match value {
                None => !on,
                Some(ControlValue::Bool(wanted)) => wanted,
                Some(_) => return Err(wrong(setting)),
            };
            if wanted != on {
                self.lanes_click(hit);
            }
            return Ok(());
        }
        let row = (LaneSetting::from_name(setting))
            .and_then(|s| card.settings.iter().find(|row| row.setting == s))
            .ok_or_else(|| ControlError::Unknown(format!("lane {letter} has no `{setting}`")))?;
        let Some(ControlValue::Name(name)) = value else {
            return Err(wrong(setting));
        };
        let option = (row.options.iter())
            .find(|o| o.enabled && o.hit.option_id() == Some(name.as_str()))
            .ok_or_else(|| wrong(setting))?;
        self.lanes_click(option.hit);
        Ok(())
    }

    /// Sets one of part `part`'s own settings to `value`, as the Parts panel would: its lane (as
    /// its lane chip's list), its Mute and Solo, its color.
    fn set_part_setting(
        &mut self,
        part: usize,
        setting: &str,
        value: Option<ControlValue>,
    ) -> Result<(), ControlError> {
        let loaded = self.loaded.as_ref().ok_or(ControlError::NoSong)?;
        if part >= loaded.parts.parts.len() {
            return Err(ControlError::Unknown(format!(
                "the song has no part {part}"
            )));
        }
        let switch = |on: bool, value: Option<ControlValue>| match value {
            None => Ok(!on),
            Some(ControlValue::Bool(wanted)) => Ok(wanted),
            Some(_) => Err(wrong(setting)),
        };
        match setting {
            "lane" => {
                let Some(ControlValue::Name(name)) = value else {
                    return Err(wrong(setting));
                };
                let name = match Letter::parse(&name) {
                    Some(letter) => letter.to_string(),
                    None => name,
                };
                let described = self.lanes_described();
                let hit = (described.part_lanes.get(part).into_iter().flatten())
                    .find(|o| o.enabled && o.hit.option_id() == Some(name.as_str()))
                    .map(|o| o.hit)
                    .ok_or_else(|| wrong(setting))?;
                self.lanes_click(hit);
            }
            "mute" => {
                let on = loaded.muted.get(part).copied().unwrap_or_default();
                if switch(on, value)? != on {
                    self.toggle_muted(part);
                }
            }
            "solo" => {
                let on = loaded.solo.get(part).copied().unwrap_or_default();
                if switch(on, value)? != on {
                    self.toggle_solo(part);
                }
            }
            "color" => {
                let color = match value {
                    None => None,
                    Some(ControlValue::Name(text)) => {
                        Some(parse_hex(&text).ok_or_else(|| wrong(setting))?)
                    }
                    Some(_) => return Err(wrong(setting)),
                };
                self.set_part_color(part, color);
            }
            _ => {
                return Err(ControlError::Unknown(format!("a part has no `{setting}`")));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_written_and_read_as_hex() {
        assert_eq!(hex((255, 128, 0)), "#ff8000");
        assert_eq!(parse_hex("#FF8000"), Some((255, 128, 0)));
        assert_eq!(parse_hex("ff8000"), None);
        assert_eq!(parse_hex("#ff80"), None);
    }

    #[test]
    fn a_lane_is_dropped_on_an_edge_or_the_middle_by_name() {
        assert_eq!(drop_named("left"), Some(LaneDrop::Edge(Edge::Left)));
        assert_eq!(drop_named("middle"), Some(LaneDrop::Middle));
        assert_eq!(drop_named("under"), None);
    }
}
