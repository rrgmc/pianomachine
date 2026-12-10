//! Every tuning number of the suitability score, in one place.
//!
//! These are heuristics, not facts. Keeping them together means a revision is a change here (and a
//! raise of [`crate::REVISION`]), not a hunt through the scoring code.

/// Melodic (non-drum) channels a real arrangement has without drums.
pub const MIN_MELODIC_CHANNELS: usize = 3;

/// Melodic channels a real arrangement has with a drum channel beside them.
pub const MIN_MELODIC_CHANNELS_WITH_DRUMS: usize = 2;

/// The shortest song that is not a sketch, in microseconds.
pub const MIN_DURATION_US: u64 = 60_000_000;

/// Fewer notes a minute than this suggests a stub or a broken file.
pub const MIN_NOTES_PER_MINUTE: f64 = 60.0;

/// The largest share of a part's notes outside its instrument's range that still counts as a small
/// violation, scoring 1 rather than 0.
pub const SMALL_OUT_OF_RANGE: f64 = 0.05;

/// How many notes at once over its instrument's polyphony a part may play and still count as a
/// small violation.
pub const SMALL_POLYPHONY_EXCESS: usize = 1;

/// How much of a note's end may overlap the next note's start without the two counting as
/// sounding at once, in microseconds: a sequenced legato line overlaps by a few ticks, and is still
/// one note at a time.
pub const LEGATO_OVERLAP_US: u64 = 50_000;

/// How far after a chord's first note another may start and still be played with it, in
/// microseconds: a sequenced strum spreads its strings over a few tens of milliseconds, while even
/// a fast run's notes are further apart.
pub const CHORD_SPREAD_US: u64 = 50_000;

/// The smallest share of the parts' melodic notes a part must play to move the playable range: a
/// handful of effect notes that an instrument cannot play do not make the song unplayable.
pub const MIN_PART_SHARE: f64 = 0.05;

/// What one General MIDI family can play: its keys and how many notes at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family {
    /// What it is called in a warning, as in "the guitar family".
    pub name: &'static str,
    /// The lowest key it plays.
    pub lowest: u8,
    /// The highest key it plays.
    pub highest: u8,
    /// The most notes it sounds at once.
    pub polyphony: usize,
}

const fn family(name: &'static str, lowest: u8, highest: u8, polyphony: usize) -> Family {
    Family {
        name,
        lowest,
        highest,
        polyphony,
    }
}

/// The playable range and polyphony of each GM family (program / 8), in program order.
///
/// **A first guess**, from the real instruments the family's programs name, with the solo winds
/// and synth leads monophonic and the families a keyboard plays as ten fingers. The corpus will
/// suggest revisions. Guitars reach down to a seven-string's B (35) and basses to a five-string's
/// (23): the first 3,000 files of a corpus played below the four- and six-string low E so often
/// that the standard tunings flagged one bass part in three.
pub const FAMILIES: [Family; 16] = [
    family("piano", 21, 108, 10),
    family("chromatic percussion", 48, 108, 4),
    family("organ", 24, 108, 10),
    family("guitar", 35, 88, 6),
    family("bass", 23, 67, 2),
    family("solo string", 28, 103, 4),
    family("ensemble", 28, 103, 10),
    family("brass", 28, 84, 2),
    family("reed", 34, 96, 1),
    family("pipe", 55, 108, 1),
    family("synth lead", 21, 108, 1),
    family("synth pad", 21, 108, 10),
    family("synth effect", 21, 108, 10),
    family("ethnic", 36, 96, 4),
    family("percussive", 21, 108, 4),
    family("sound effect", 0, 127, 16),
];
