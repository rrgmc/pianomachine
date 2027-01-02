//! The command line's lane options: lanes named by their letter, A to F, as the Lanes panel names
//! them. `--lane B:3,4` puts parts 3 and 4 on lane B; `--lane-name`, `--lane-type`,
//! `--lane-bass`, `--lane-instrument`, `--lane-clef`, `--lane-capo`, `--lane-drums` and
//! `--lane-simplify` set a lane's settings; `--i-play`, `--lane-solo` and `--lane-hide` its switches; `--layout` where the lanes stand, as the layout's
//! text (`A:40|(B/C)`, see [`Layout::parse`]). A lane given as a number, as before the letters,
//! is refused with the letter form, and so is `--lyrics-lane`, which a lane of lyrics replaced.
//!
//! [`LaneArgs::take`] reads one option; [`apply`] builds the lanes they ask for on a song's
//! [`Lanes`]. See [the
//! decision](../../../docs/decisions/parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it),
//! and [the layout's](../../../docs/decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two).

use std::ffi::OsString;

use anyhow::{Context, Result, anyhow, bail};
use pm_display::{
    ChordsFrom, LaneBass, LaneCapo, LaneClef, LaneDrums, LaneInstrument, LaneShows, LaneSimplify,
    Layout, LayoutError, Letter,
};
use pm_machine_core::args::part_numbers;
use pm_machine_core::lanes::{Lane, Lanes};

/// Every option [`LaneArgs::take`] reads.
pub const OPTIONS: [&str; 14] = [
    "--lane",
    "--lane-name",
    "--lane-type",
    "--lane-bass",
    "--lane-instrument",
    "--lane-clef",
    "--lane-capo",
    "--lane-drums",
    "--lane-simplify",
    "--i-play",
    "--lane-solo",
    "--lane-hide",
    "--layout",
    "--lyrics-lane",
];

/// What `--lane-type` makes a lane show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneKind {
    /// The notes of the parts on it.
    Notes,
    /// Chords from the song's chart when it has one, else detected from its parts.
    Chords,
    /// Chords from this source.
    From(ChordsFrom),
    /// The lyrics.
    Lyrics,
}

impl LaneKind {
    /// The kind `--lane-type` names: `notes`, `chords`, `chart`, `detected`, `chord-part` or
    /// `lyrics`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "notes" => Some(Self::Notes),
            "chords" => Some(Self::Chords),
            "lyrics" => Some(Self::Lyrics),
            other => ChordsFrom::from_name(other).map(Self::From),
        }
    }
}

/// The lane options given, in the order given.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaneArgs {
    /// Parts put on a lane (`--lane B:3,4`), as (part, lane), the part numbered from 0.
    pub parts: Vec<(usize, Letter)>,
    /// The parts `--part` names, numbered from 0, which go on lane A unless `--lane` places
    /// them. Not read by [`LaneArgs::take`]: the caller copies them in.
    pub played: Vec<usize>,
    /// Lanes named (`--lane-name A:Right hand`).
    pub names: Vec<(Letter, String)>,
    /// What lanes show (`--lane-type C:chart`).
    pub kinds: Vec<(Letter, LaneKind)>,
    /// Whether lanes of chords show a slash chord's bass (`--lane-bass C:off`).
    pub bass: Vec<(Letter, LaneBass)>,
    /// What lanes are drawn as (`--lane-instrument C:guitar`): a lane of chords any instrument,
    /// a lane of notes keys or a staff (`A:staff`).
    pub drawn: Vec<(Letter, LaneInstrument)>,
    /// Which clef lanes on a staff use (`--lane-clef C:bass`); `grand` on a lane of notes.
    pub clefs: Vec<(Letter, LaneClef)>,
    /// Where lanes have a capo (`--lane-capo C:3`).
    pub capos: Vec<(Letter, LaneCapo)>,
    /// How lanes of drums split their hits (`--lane-drums D:sounds`).
    pub drums: Vec<(Letter, LaneDrums)>,
    /// Which lanes of notes draw them simplified (`--lane-simplify A:on`).
    pub simplify: Vec<(Letter, LaneSimplify)>,
    /// Lanes the player plays (`--i-play A,B`).
    pub i_play: Vec<Letter>,
    /// Lanes soloed (`--lane-solo A`).
    pub solo: Vec<Letter>,
    /// Lanes taken off the stage (`--lane-hide C`).
    pub hide: Vec<Letter>,
    /// Where the lanes stand (`--layout "A|(B/C)"`); the last given counts.
    pub layout: Option<Layout>,
}

impl LaneArgs {
    /// Reads `option` with its `value` when it is a lane option (one of [`OPTIONS`]), saying
    /// whether it was; an option of another kind is left to the caller.
    pub fn take(&mut self, option: &str, value: Option<&str>) -> Result<bool> {
        match option {
            "--lane" => self.parts.extend(lane(value)?),
            "--lane-name" => self.names.push(lane_name(value)?),
            "--lane-type" => self.kinds.push(lane_type(value)?),
            "--lane-bass" => self.bass.push(lane_bass(value)?),
            "--lane-instrument" => self.drawn.push(lane_instrument(value)?),
            "--lane-clef" => self.clefs.push(lane_clef(value)?),
            "--lane-capo" => self.capos.push(lane_capo(value)?),
            "--lane-drums" => self.drums.push(lane_drums(value)?),
            "--lane-simplify" => self.simplify.push(lane_simplify(value)?),
            "--i-play" => self.i_play.extend(letters(option, value)?),
            "--lane-solo" => self.solo.extend(letters(option, value)?),
            "--lane-hide" => self.hide.extend(letters(option, value)?),
            "--layout" => self.layout = Some(layout(value)?),
            "--lyrics-lane" => return Err(lyrics_lane()),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether no lane option, nor `--part`, was given: the song's lanes are left as it opens.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
            && self.played.is_empty()
            && self.names.is_empty()
            && self.kinds.is_empty()
            && self.bass.is_empty()
            && self.drawn.is_empty()
            && self.clefs.is_empty()
            && self.capos.is_empty()
            && self.drums.is_empty()
            && self.simplify.is_empty()
            && self.i_play.is_empty()
            && self.solo.is_empty()
            && self.hide.is_empty()
            && self.layout.is_none()
    }
}

/// An example of `option`'s value, for its messages.
fn example(option: &str) -> &'static str {
    match option {
        "--lane-name" => "A:Right hand",
        "--lane-type" => "C:chart",
        "--lane-bass" => "C:off",
        "--lane-instrument" => "C:guitar",
        "--lane-clef" => "C:bass",
        "--lane-capo" => "C:3",
        "--lane-drums" => "D:sounds",
        "--lane-simplify" => "A:on",
        "--i-play" => "A,B",
        "--lane-solo" => "A",
        "--lane-hide" => "C",
        "--layout" => "A|(B/C)",
        _ => "B:3,4",
    }
}

/// The lane `text` names for `option`, A to F, upper or lower case. A number, a lane as it was
/// before the letters, is refused with the letter form.
pub fn letter(option: &str, text: &str) -> Result<Letter> {
    let text = text.trim();
    if let Some(letter) = Letter::parse(text) {
        return Ok(letter);
    }
    if text.parse::<u32>().is_ok() {
        bail!(
            "{option}: lanes are lettered A to F now, such as {}",
            example(option)
        );
    }
    bail!("{option}: {text} is not a lane from A to F")
}

/// The lane before the `:` of `option`'s `value` and what follows it, trimmed; `needs` says what
/// the option takes when the value is missing or has no `:`.
fn lane_and<'a>(option: &str, value: Option<&'a str>, needs: &str) -> Result<(Letter, &'a str)> {
    let wrong = || format!("{option} needs {needs}, such as {}", example(option));
    let (lane, rest) = value.and_then(|v| v.split_once(':')).with_context(wrong)?;
    Ok((letter(option, lane)?, rest.trim()))
}

/// The parts `--lane` puts on a lane, `B:3,4` (parts 3 and 4 on lane B), as (part, lane), the
/// part numbered from 0.
pub fn lane(value: Option<&str>) -> Result<Vec<(usize, Letter)>> {
    let (lane, parts) = lane_and("--lane", value, "a lane and part numbers")?;
    let parts = part_numbers("--lane", Some(OsString::from(parts)))?;
    if parts.is_empty() {
        bail!("--lane needs a lane and part numbers, such as B:3,4");
    }
    Ok(parts.into_iter().map(|part| (part, lane)).collect())
}

/// A lane and its name from `--lane-name`, such as `A:Right hand`.
pub fn lane_name(value: Option<&str>) -> Result<(Letter, String)> {
    let (lane, name) = lane_and("--lane-name", value, "a lane and a name")?;
    Ok((lane, name.to_owned()))
}

/// A lane and what it shows from `--lane-type`, such as `C:chart`. `parts`, the chords of a lane's
/// own parts before a lane of chords held none, is refused with `detected`.
pub fn lane_type(value: Option<&str>) -> Result<(Letter, LaneKind)> {
    let needs = "a lane and notes, chords, chart, detected, chord-part or lyrics";
    let (lane, kind) = lane_and("--lane-type", value, needs)?;
    if kind == "parts" {
        bail!(
            "--lane-type: parts is detected now, the chords of every part together, such as {lane}:detected"
        );
    }
    let kind = LaneKind::from_name(kind)
        .with_context(|| format!("--lane-type needs {needs}, such as C:chart"))?;
    Ok((lane, kind))
}

/// A lane and whether it shows a slash chord's bass from `--lane-bass`, such as `C:off`.
pub fn lane_bass(value: Option<&str>) -> Result<(Letter, LaneBass)> {
    let needs = "a lane and auto, on or off";
    let (lane, bass) = lane_and("--lane-bass", value, needs)?;
    let bass = LaneBass::from_name(bass)
        .with_context(|| format!("--lane-bass needs {needs}, such as C:off"))?;
    Ok((lane, bass))
}

/// A lane and what it is drawn as from `--lane-instrument`, such as `C:guitar`, or `A:staff` for
/// a lane of notes on a staff (a lane of notes drawn as anything but keys or a staff draws keys),
/// or `D:sheet` for a lane of lyrics as a chord sheet.
pub fn lane_instrument(value: Option<&str>) -> Result<(Letter, LaneInstrument)> {
    let needs = "a lane and keys, guitar, ukulele, staff, names or sheet";
    let (lane, drawn) = lane_and("--lane-instrument", value, needs)?;
    let drawn = LaneInstrument::from_name(drawn)
        .with_context(|| format!("--lane-instrument needs {needs}, such as C:guitar"))?;
    Ok((lane, drawn))
}

/// A lane and which clef it uses on a staff from `--lane-clef`, such as `C:bass`; `grand`, the
/// grand staff, on a lane of notes (a lane of chords takes it as `auto`).
pub fn lane_clef(value: Option<&str>) -> Result<(Letter, LaneClef)> {
    let needs = "a lane and auto, treble, bass or grand";
    let (lane, clef) = lane_and("--lane-clef", value, needs)?;
    let clef = LaneClef::from_name(clef)
        .with_context(|| format!("--lane-clef needs {needs}, such as C:bass"))?;
    Ok((lane, clef))
}

/// A lane and the fret its capo is on from `--lane-capo`, such as `C:3`, or `C:none`.
pub fn lane_capo(value: Option<&str>) -> Result<(Letter, LaneCapo)> {
    let needs = "a lane and none or a fret from 1 to 7";
    let (lane, capo) = lane_and("--lane-capo", value, needs)?;
    let capo = LaneCapo::from_name(capo)
        .with_context(|| format!("--lane-capo needs {needs}, such as C:3"))?;
    Ok((lane, capo))
}

/// A lane and whether it draws its notes simplified, from `--lane-simplify`, such as `A:on`.
pub fn lane_simplify(value: Option<&str>) -> Result<(Letter, LaneSimplify)> {
    let needs = "a lane and on or off";
    let (lane, simplify) = lane_and("--lane-simplify", value, needs)?;
    let simplify = LaneSimplify::from_name(simplify)
        .with_context(|| format!("--lane-simplify needs {needs}, such as A:on"))?;
    Ok((lane, simplify))
}

/// A lane and how its drums are split from `--lane-drums`, such as `D:sounds`.
pub fn lane_drums(value: Option<&str>) -> Result<(Letter, LaneDrums)> {
    let needs = "a lane and sounds or drums";
    let (lane, drums) = lane_and("--lane-drums", value, needs)?;
    let drums = LaneDrums::from_name(drums)
        .with_context(|| format!("--lane-drums needs {needs}, such as D:sounds"))?;
    Ok((lane, drums))
}

/// The lanes of a `--i-play`, `--lane-solo` or `--lane-hide` list, such as `A,B`.
pub fn letters(option: &str, value: Option<&str>) -> Result<Vec<Letter>> {
    let wrong = || format!("{option} needs lanes, such as {}", example(option));
    let letters = value
        .with_context(wrong)?
        .split(',')
        .filter(|l| !l.trim().is_empty())
        .map(|l| letter(option, l))
        .collect::<Result<Vec<_>>>()?;
    if letters.is_empty() {
        bail!(wrong());
    }
    Ok(letters)
}

/// Where `--layout` puts the lanes, such as `A:40|(B/C)`: lane A on the left in 40% of the stage,
/// B over C on the right. A number where a lane is expected, a lane as it was before the letters,
/// is refused with the letter form.
pub fn layout(value: Option<&str>) -> Result<Layout> {
    let text = value.filter(|v| !v.trim().is_empty()).with_context(|| {
        format!(
            "--layout needs the lanes' layout, such as {}",
            example("--layout")
        )
    })?;
    Layout::parse(text).map_err(|error| match error {
        LayoutError::UnknownLetter { found, .. } if found.is_ascii_digit() => anyhow!(
            "--layout: lanes are lettered A to F now, such as {}",
            example("--layout")
        ),
        error => anyhow!("--layout {text}: {error}"),
    })
}

/// The refusal of `--lyrics-lane`: the lyrics go on a lane of their own, made by `--lane-type`.
pub fn lyrics_lane() -> anyhow::Error {
    anyhow!(
        "--lyrics-lane is gone: the lyrics go on a lane of their own, such as --lane-type D:lyrics"
    )
}

/// What lane `letter` shows for `kind`, in a song with a chart or not and lyrics or not.
fn shows(
    letter: Letter,
    kind: LaneKind,
    has_chart: bool,
    has_lyrics: bool,
) -> Result<(LaneShows, ChordsFrom), String> {
    Ok(match kind {
        LaneKind::Notes => (LaneShows::Notes, ChordsFrom::default()),
        LaneKind::Chords if has_chart => (LaneShows::Chords, ChordsFrom::Chart),
        LaneKind::Chords => (LaneShows::Chords, ChordsFrom::Detected),
        LaneKind::From(ChordsFrom::Chart) if !has_chart => {
            return Err(format!(
                "--lane-type {letter}:chart: the song has no chord chart; {letter}:detected finds its chords"
            ));
        }
        LaneKind::From(from) => (LaneShows::Chords, from),
        LaneKind::Lyrics if !has_lyrics => {
            return Err(format!(
                "--lane-type {letter}:lyrics: the song has no lyrics"
            ));
        }
        LaneKind::Lyrics => (LaneShows::Lyrics, ChordsFrom::default()),
    })
}

/// The word for what a lane shows, in a message.
fn showing(lane: &Lane) -> &'static str {
    match lane.shows {
        LaneShows::Notes => "notes",
        LaneShows::Chords => "chords",
        LaneShows::Lyrics => "the lyrics",
    }
}

/// Lane `letter` of `built` for `option` to change: one that will stand, a lane of chords or lyrics,
/// or a lane of notes with a part on it.
fn standing<'a>(
    built: &'a mut [Option<Lane>; Letter::COUNT],
    part: &[Option<Letter>],
    letter: Letter,
    option: &str,
) -> Result<&'a mut Lane, String> {
    let has_parts = part.contains(&Some(letter));
    built[letter.index()]
        .as_mut()
        .filter(|lane| !lane.goes_when_empty() || has_parts)
        .ok_or_else(|| {
            format!(
                "{option} {letter}: there is no lane {letter}; put parts on it with --lane {letter}:N or make it with --lane-type"
            )
        })
}

/// Puts `parts` on lane `letter` of `built` for `option`, making it a lane of notes when there is
/// none; refused for the lane of lyrics. A part past the song's is passed over.
fn place(
    built: &mut [Option<Lane>; Letter::COUNT],
    part: &mut [Option<Letter>],
    option: &str,
    letter: Letter,
    parts: &[usize],
) -> Result<(), String> {
    let lane = built[letter.index()].get_or_insert_with(|| Lane::new(LaneShows::Notes));
    if !lane.sounds() {
        return Err(format!(
            "{option}: lane {letter} shows {}, and parts go only on a lane of notes or chords",
            showing(lane)
        ));
    }
    for &p in parts {
        if let Some(on) = part.get_mut(p) {
            *on = Some(letter);
        }
    }
    Ok(())
}

/// Builds on `lanes` the lanes `args` asks for, in a song with a chord chart (`has_chart`) or not
/// and lyrics (`has_lyrics`) or not; nothing when no lane option was given. The lanes there are
/// stay unless an option changes them: `--part` takes every part off its lane and puts its own on
/// lane A, `--lane` then puts parts where it says (a part past the song's is passed over, as
/// `--part`'s always were), `--lane-type` makes a lane show something else (`chords` the chart when
/// there is one, else chords detected from every part), and the settings and switches go on the
/// lanes that stand. `--layout` becomes the lanes' layout; a lane it leaves out gets its box at
/// the next [`Lanes::sync_layout`], and with no `--layout` every lane does, in the default shape.
/// Refused, changing nothing: parts on a lane of chords or lyrics, a second lane of lyrics, a
/// chart or lyrics the song does not have, a setting for a lane there is not, I play or Solo on a
/// lane that does not sound, and a layout naming a lane there is not.
pub fn apply(
    args: &LaneArgs,
    lanes: &mut Lanes,
    has_chart: bool,
    has_lyrics: bool,
) -> Result<(), String> {
    if args.is_empty() {
        return Ok(());
    }
    let count = lanes.parts();
    let mut built: [Option<Lane>; Letter::COUNT] =
        std::array::from_fn(|i| lanes.lane(Letter::ALL[i]).cloned());
    let mut part: Vec<Option<Letter>> = (0..count).map(|p| lanes.part_lane(p)).collect();

    for &(letter, kind) in &args.kinds {
        let (shows, from) = shows(letter, kind, has_chart, has_lyrics)?;
        let lane = built[letter.index()].get_or_insert_with(|| Lane::new(shows));
        lane.shows = shows;
        if shows == LaneShows::Chords {
            lane.from = from;
        }
        if shows != LaneShows::Notes {
            lane.i_play = false;
            lane.solo = false;
            for on in part.iter_mut().filter(|on| **on == Some(letter)) {
                *on = None;
            }
        }
    }
    let mut lyrics = Letter::ALL.into_iter().filter(|l| {
        built[l.index()]
            .as_ref()
            .is_some_and(|lane| lane.shows == LaneShows::Lyrics)
    });
    if let (Some(first), Some(second)) = (lyrics.next(), lyrics.next()) {
        return Err(format!(
            "--lane-type {second}:lyrics: one lane has the lyrics at most, and {first} has them"
        ));
    }

    if !args.played.is_empty() {
        part.iter_mut().for_each(|on| *on = None);
        place(&mut built, &mut part, "--part", Letter::A, &args.played)?;
    }
    for &(p, letter) in &args.parts {
        place(&mut built, &mut part, "--lane", letter, &[p])?;
    }

    for (letter, name) in &args.names {
        standing(&mut built, &part, *letter, "--lane-name")?
            .name
            .clone_from(name);
    }
    for &(letter, bass) in &args.bass {
        standing(&mut built, &part, letter, "--lane-bass")?.bass = bass;
    }
    for &(letter, drawn) in &args.drawn {
        standing(&mut built, &part, letter, "--lane-instrument")?.drawn = drawn;
    }
    for &(letter, clef) in &args.clefs {
        standing(&mut built, &part, letter, "--lane-clef")?.clef = clef;
    }
    for &(letter, capo) in &args.capos {
        standing(&mut built, &part, letter, "--lane-capo")?.capo = capo;
    }
    for &(letter, drums) in &args.drums {
        standing(&mut built, &part, letter, "--lane-drums")?.drums = drums;
    }
    for &(letter, simplify) in &args.simplify {
        standing(&mut built, &part, letter, "--lane-simplify")?.simplify = simplify;
    }
    for (option, list) in [("--i-play", &args.i_play), ("--lane-solo", &args.solo)] {
        for &letter in list {
            let lane = standing(&mut built, &part, letter, option)?;
            if !lane.sounds() {
                return Err(format!(
                    "{option} {letter}: lane {letter} shows {}, and only a lane of notes or chords sounds",
                    showing(lane)
                ));
            }
            if option == "--i-play" {
                lane.i_play = true;
            } else {
                lane.solo = true;
            }
        }
    }
    for &letter in &args.hide {
        standing(&mut built, &part, letter, "--lane-hide")?.hidden = true;
    }
    if let Some(layout) = &args.layout {
        for letter in layout.letters() {
            standing(&mut built, &part, letter, "--layout")?;
        }
    }

    let list = Letter::ALL
        .into_iter()
        .filter_map(|letter| built[letter.index()].take().map(|lane| (letter, lane)))
        .collect();
    lanes.restore(list, &part);
    if let Some(layout) = &args.layout {
        lanes.set_layout(layout.clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(c: &str) -> Letter {
        Letter::parse(c).unwrap()
    }

    fn refused<T: std::fmt::Debug>(result: Result<T>) -> String {
        format!("{:#}", result.unwrap_err())
    }

    #[test]
    fn lane_puts_parts_on_a_lettered_lane() {
        assert_eq!(lane(Some("B:3,4")).unwrap(), [(2, l("B")), (3, l("B"))]);
        assert_eq!(lane(Some("f:1")).unwrap(), [(0, l("F"))]);
        assert!(
            refused(lane(Some("2:3,4"))).contains("lanes are lettered A to F now, such as B:3,4")
        );
        assert!(refused(lane(Some("G:1"))).contains("G is not a lane from A to F"));
        assert!(refused(lane(Some("B"))).contains("such as B:3,4"));
        assert!(refused(lane(Some("B:"))).contains("part numbers"));
        assert!(refused(lane(Some("B:0"))).contains("not a part number"));
        assert!(lane(None).is_err());
    }

    #[test]
    fn lane_name_names_a_lettered_lane() {
        assert_eq!(
            lane_name(Some("A: Right hand ")).unwrap(),
            (l("A"), "Right hand".to_owned())
        );
        assert_eq!(
            lane_name(Some("C:a:b")).unwrap(),
            (l("C"), "a:b".to_owned())
        );
        assert!(
            refused(lane_name(Some("1:X")))
                .contains("lanes are lettered A to F now, such as A:Right hand")
        );
        assert!(lane_name(Some("Right hand")).is_err());
    }

    #[test]
    fn lane_type_reads_every_kind_and_refuses_parts() {
        let kinds = [
            ("notes", LaneKind::Notes),
            ("chords", LaneKind::Chords),
            ("chart", LaneKind::From(ChordsFrom::Chart)),
            ("detected", LaneKind::From(ChordsFrom::Detected)),
            ("chord-part", LaneKind::From(ChordsFrom::ChordPart)),
            ("lyrics", LaneKind::Lyrics),
        ];
        for (name, kind) in kinds {
            assert_eq!(
                lane_type(Some(&format!("C:{name}"))).unwrap(),
                (l("C"), kind)
            );
        }
        let parts = refused(lane_type(Some("C:parts")));
        assert!(
            parts.contains("detected") && parts.contains("C:detected"),
            "{parts}"
        );
        assert!(refused(lane_type(Some("C:banjo"))).contains("notes, chords, chart"));
        assert!(refused(lane_type(Some("3:chart"))).contains("lettered A to F now"));
    }

    #[test]
    fn the_chord_settings_read_their_names() {
        assert_eq!(lane_bass(Some("C:off")).unwrap(), (l("C"), LaneBass::Off));
        assert_eq!(
            lane_instrument(Some("D:ukulele")).unwrap(),
            (l("D"), LaneInstrument::Ukulele)
        );
        assert_eq!(lane_clef(Some("e:bass")).unwrap(), (l("E"), LaneClef::Bass));
        assert_eq!(
            lane_clef(Some("A:grand")).unwrap(),
            (l("A"), LaneClef::Grand)
        );
        assert!(refused(lane_bass(Some("C:loud"))).contains("auto, on or off"));
        assert!(refused(lane_instrument(Some("C:banjo"))).contains("keys, guitar"));
        assert!(refused(lane_clef(Some("C:alto"))).contains("auto, treble, bass or grand"));
        assert_eq!(
            lane_drums(Some("D:sounds")).unwrap(),
            (l("D"), LaneDrums::Sounds)
        );
        assert!(refused(lane_drums(Some("D:kit"))).contains("sounds or drums"));
        assert_eq!(
            lane_simplify(Some("A:on")).unwrap(),
            (l("A"), LaneSimplify::On)
        );
        assert!(refused(lane_simplify(Some("A:yes"))).contains("on or off"));
        assert_eq!(lane_capo(Some("C:3")).unwrap(), (l("C"), LaneCapo::ALL[3]));
        assert_eq!(lane_capo(Some("C:none")).unwrap().1, LaneCapo::NONE);
        assert!(refused(lane_capo(Some("C:8"))).contains("none or a fret from 1 to 7"));
        for (option, given) in [
            ("--lane-bass", lane_bass(Some("2:off")).map(|_| ())),
            (
                "--lane-instrument",
                lane_instrument(Some("2:guitar")).map(|_| ()),
            ),
            ("--lane-clef", lane_clef(Some("2:bass")).map(|_| ())),
        ] {
            let message = refused(given);
            assert!(message.starts_with(option) && message.contains("lettered A to F now"));
        }
    }

    #[test]
    fn the_switches_take_lists_of_letters() {
        assert_eq!(letters("--i-play", Some("A,b")).unwrap(), [l("A"), l("B")]);
        assert_eq!(letters("--lane-solo", Some("A")).unwrap(), [l("A")]);
        assert_eq!(letters("--lane-hide", Some("C,")).unwrap(), [l("C")]);
        assert!(
            refused(letters("--i-play", Some("1,2"))).contains("lettered A to F now, such as A,B")
        );
        assert!(refused(letters("--lane-hide", Some(""))).contains("such as C"));
        assert!(letters("--lane-solo", None).is_err());
    }

    #[test]
    fn take_reads_the_lane_options_and_refuses_lyrics_lane() {
        let mut args = LaneArgs::default();
        let given = [
            ("--lane", "B:3,4"),
            ("--lane-name", "A:Right hand"),
            ("--lane-type", "C:chart"),
            ("--lane-bass", "C:off"),
            ("--lane-instrument", "C:guitar"),
            ("--lane-clef", "C:bass"),
            ("--lane-capo", "C:3"),
            ("--i-play", "A,B"),
            ("--lane-solo", "A"),
            ("--lane-hide", "C"),
        ];
        for (option, value) in given {
            assert!(args.take(option, Some(value)).unwrap(), "{option}");
        }
        assert!(
            !args.take("--part", Some("1")).unwrap(),
            "not a lane option"
        );
        assert_eq!(args.parts, [(2, l("B")), (3, l("B"))]);
        assert_eq!(args.names, [(l("A"), "Right hand".to_owned())]);
        assert_eq!(args.kinds, [(l("C"), LaneKind::From(ChordsFrom::Chart))]);
        assert_eq!(args.bass, [(l("C"), LaneBass::Off)]);
        assert_eq!(args.drawn, [(l("C"), LaneInstrument::Guitar)]);
        assert_eq!(args.clefs, [(l("C"), LaneClef::Bass)]);
        assert_eq!(args.capos, [(l("C"), LaneCapo::ALL[3])]);
        assert_eq!(args.i_play, [l("A"), l("B")]);
        assert_eq!(args.solo, [l("A")]);
        assert_eq!(args.hide, [l("C")]);
        let lyrics = refused(args.take("--lyrics-lane", Some("2")));
        assert!(lyrics.contains("--lane-type D:lyrics"), "{lyrics}");
        assert!(format!("{}", lyrics_lane()).contains("--lane-type D:lyrics"));
        assert!(OPTIONS.iter().all(|o| o.starts_with("--")));
    }

    /// The lanes as (letter, what it shows), and each part's lane.
    fn summary(lanes: &Lanes) -> (Vec<(char, LaneShows)>, Vec<Option<Letter>>) {
        (
            lanes
                .iter()
                .map(|(l, lane)| (l.char(), lane.shows))
                .collect(),
            (0..lanes.parts()).map(|p| lanes.part_lane(p)).collect(),
        )
    }

    #[test]
    fn apply_builds_the_lanes_in_letter_order() {
        let mut args = LaneArgs {
            played: vec![0, 1],
            ..LaneArgs::default()
        };
        for (option, value) in [
            ("--lane", "B:2,4"),
            ("--lane", "B:2"),
            ("--lane", "A:9"),
            ("--lane-type", "C:chords"),
            ("--lane-type", "D:lyrics"),
            ("--lane-name", "A:Right hand"),
            ("--lane-instrument", "C:guitar"),
            ("--lane-bass", "C:off"),
            ("--lane-clef", "C:bass"),
            ("--lane-capo", "C:3"),
            ("--i-play", "A"),
            ("--lane-solo", "B"),
            ("--lane-hide", "C"),
        ] {
            args.take(option, Some(value)).unwrap();
        }
        let mut lanes = Lanes::new(5);
        apply(&args, &mut lanes, false, true).unwrap();
        let (a, b, c, d) = (l("A"), l("B"), l("C"), l("D"));
        assert_eq!(
            summary(&lanes),
            (
                vec![
                    ('A', LaneShows::Notes),
                    ('B', LaneShows::Notes),
                    ('C', LaneShows::Chords),
                    ('D', LaneShows::Lyrics)
                ],
                vec![Some(a), Some(b), None, Some(b), None]
            ),
            "--lane moves part 2 off A; part 9 is past the song's"
        );
        let lane_a = lanes.lane(a).unwrap();
        assert_eq!(lane_a.name, "Right hand");
        assert!(lane_a.i_play && !lane_a.solo);
        assert!(lanes.lane(b).unwrap().solo);
        let chords = lanes.lane(c).unwrap();
        assert_eq!(
            chords.from,
            ChordsFrom::Detected,
            "no chart: chords are detected"
        );
        assert_eq!(
            (chords.drawn, chords.bass, chords.clef, chords.hidden),
            (LaneInstrument::Guitar, LaneBass::Off, LaneClef::Bass, true)
        );
        assert_eq!(chords.capo, LaneCapo::ALL[3]);
        assert_eq!(lanes.lyrics_lane(), Some(d));

        let mut with_chart = Lanes::new(5);
        apply(&args, &mut with_chart, true, true).unwrap();
        assert_eq!(with_chart.lane(c).unwrap().from, ChordsFrom::Chart);
    }

    #[test]
    fn apply_with_nothing_given_leaves_the_lanes() {
        let mut lanes = Lanes::new(2);
        lanes.put_on_new(1).unwrap();
        let before = lanes.clone();
        apply(&LaneArgs::default(), &mut lanes, true, true).unwrap();
        assert_eq!(lanes, before);
    }

    #[test]
    fn apply_keeps_the_lanes_no_option_changes() {
        // The song opened with its busiest part on A; only a lane of lyrics and A's name given.
        let mut lanes = Lanes::new(3);
        lanes.put_on_new(2).unwrap();
        let mut args = LaneArgs::default();
        args.take("--lane-type", Some("B:lyrics")).unwrap();
        args.take("--lane-name", Some("A:Melody")).unwrap();
        apply(&args, &mut lanes, false, true).unwrap();
        assert_eq!(lanes.part_lane(2), Some(l("A")));
        assert_eq!(lanes.lane(l("A")).unwrap().name, "Melody");
        assert_eq!(lanes.lyrics_lane(), Some(l("B")));
    }

    #[test]
    fn apply_refuses_what_cannot_stand_and_changes_nothing() {
        // The options, whether the song has a chart and lyrics, and what the refusal says.
        type Case<'a> = (&'a [(&'a str, &'a str)], bool, bool, &'a str);
        let cases: [Case<'_>; 8] = [
            (
                &[("--lane-type", "B:lyrics"), ("--lane", "B:1")],
                true,
                true,
                "lane B shows the lyrics, and parts go only on a lane of notes or chords",
            ),
            (
                &[("--lane-type", "C:lyrics"), ("--lane-type", "D:lyrics")],
                true,
                true,
                "one lane has the lyrics at most, and C has them",
            ),
            (&[("--lane-type", "C:lyrics")], true, false, "no lyrics"),
            (&[("--lane-type", "C:chart")], false, true, "no chord chart"),
            (
                &[("--lane-name", "E:Bass")],
                true,
                true,
                "there is no lane E",
            ),
            (
                &[("--lane-type", "C:lyrics"), ("--i-play", "C")],
                true,
                true,
                "only a lane of notes or chords sounds",
            ),
            (
                &[("--lane-type", "C:lyrics"), ("--lane-solo", "C")],
                true,
                true,
                "only a lane of notes or chords sounds",
            ),
            (
                &[("--lane-type", "A:chart"), ("--lane-hide", "B")],
                true,
                true,
                "there is no lane B",
            ),
        ];
        for (given, has_chart, has_lyrics, says) in cases {
            let mut args = LaneArgs::default();
            for (option, value) in given {
                args.take(option, Some(value)).unwrap();
            }
            let mut lanes = Lanes::new(2);
            lanes.put_on_new(0).unwrap();
            let before = lanes.clone();
            let error = apply(&args, &mut lanes, has_chart, has_lyrics).unwrap_err();
            assert!(error.contains(says), "{given:?}: {error}");
            assert_eq!(lanes, before, "{given:?} changed the lanes");
        }
        // `--part` on a lane A of lyrics.
        let mut args = LaneArgs {
            played: vec![0],
            ..LaneArgs::default()
        };
        args.take("--lane-type", Some("A:lyrics")).unwrap();
        let error = apply(&args, &mut Lanes::new(1), true, true).unwrap_err();
        assert!(
            error.starts_with("--part: lane A shows the lyrics"),
            "{error}"
        );
    }

    #[test]
    fn layout_reads_the_layouts_text_and_refuses_numbers() {
        let read = layout(Some("A:40|(b/C)")).unwrap();
        assert_eq!(read.to_text(), "A:40|(B/C)");
        let numbers = refused(layout(Some("1|2")));
        assert!(
            numbers.contains("--layout: lanes are lettered A to F now, such as A|(B/C)"),
            "{numbers}"
        );
        let twice = refused(layout(Some("A|A")));
        assert!(
            twice.starts_with("--layout A|A:") && twice.contains("written twice"),
            "{twice}"
        );
        assert!(refused(layout(Some(" "))).contains("such as A|(B/C)"));
        assert!(layout(None).is_err());
        let mut args = LaneArgs::default();
        assert!(args.take("--layout", Some("A/B")).unwrap());
        assert!(!args.is_empty());
        assert_eq!(args.layout.map(|l| l.to_text()).as_deref(), Some("A/B"));
    }

    #[test]
    fn apply_puts_the_lanes_in_the_layout_given() {
        let mut args = LaneArgs::default();
        for (option, value) in [
            ("--lane", "A:1"),
            ("--lane", "B:2"),
            ("--lane-type", "C:lyrics"),
            ("--layout", "C/(B|A)"),
        ] {
            args.take(option, Some(value)).unwrap();
        }
        let mut lanes = Lanes::new(2);
        apply(&args, &mut lanes, false, true).unwrap();
        assert_eq!(lanes.layout().to_text(), "C/(B|A)");

        // A lane left out of the layout is given a box when the lanes sync.
        args.layout = Some(Layout::parse("B/A").unwrap());
        let mut lanes = Lanes::new(2);
        apply(&args, &mut lanes, false, true).unwrap();
        assert_eq!(lanes.layout().to_text(), "B/A");
        lanes.sync_layout((1200.0, 600.0));
        assert_eq!(lanes.layout().letters(), [l("B"), l("A"), l("C")]);
    }

    #[test]
    fn apply_refuses_a_layout_naming_a_lane_not_made() {
        let mut args = LaneArgs::default();
        args.take("--lane", Some("A:1")).unwrap();
        // B is named only as a lane of notes with no part: it does not stand.
        args.take("--lane-type", Some("B:notes")).unwrap();
        args.take("--layout", Some("A|B")).unwrap();
        let mut lanes = Lanes::new(1);
        let before = lanes.clone();
        let error = apply(&args, &mut lanes, false, false).unwrap_err();
        assert!(
            error.starts_with("--layout B: there is no lane B"),
            "{error}"
        );
        assert_eq!(lanes, before, "nothing changed");
        args.layout = Some(Layout::parse("A|D").unwrap());
        let error = apply(&args, &mut lanes, false, false).unwrap_err();
        assert!(error.contains("there is no lane D"), "{error}");
    }

    #[test]
    fn a_lane_typed_notes_is_made_by_its_parts() {
        let mut args = LaneArgs::default();
        args.take("--lane-type", Some("B:notes")).unwrap();
        args.take("--lane", Some("B:1")).unwrap();
        let mut lanes = Lanes::new(1);
        apply(&args, &mut lanes, false, false).unwrap();
        assert_eq!(summary(&lanes).0, [('B', LaneShows::Notes)]);
        assert_eq!(lanes.part_lane(0), Some(l("B")));
    }
}
