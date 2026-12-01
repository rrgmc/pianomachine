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

// --- The lyrics suitability, KaraokeMachine's numbers (`km-suitability`'s `Thresholds`). --------

/// How close to a note's start a syllable must land to count as synced, in milliseconds.
pub const SYNC_WINDOW_MS: u64 = 120;

/// The share of syllables landing near a note below which the words are called badly synced.
pub const POOR_SYNC_ALIGNMENT: f32 = 0.5;

/// Fewer syllables than this, credits set aside, and the file cannot be sung from.
pub const MIN_LYRIC_SYLLABLES: usize = 20;

/// The least share of the song the words must span, first syllable to last, to be sung from.
pub const MIN_LYRIC_COVERAGE: f32 = 0.15;

/// Fewer syllables than this and the words are thinner than a song's, without being absent.
pub const SPARSE_LYRIC_SYLLABLES: usize = 60;

/// A span below this share of the song and the words are thinner than a song's.
pub const SPARSE_LYRIC_COVERAGE: f32 = 0.40;

/// The least singing, first counted syllable to last, worth choosing a song for, in milliseconds.
pub const MIN_SUNG_MS: u64 = 45_000;

/// The fewest lines of chord names before a lyric track is read as a chord chart.
pub const MIN_CHORD_LINES: usize = 8;

/// The least share of the judged lines that must be chord names for a chord chart.
pub const CHORD_CHART_SHARE: f32 = 0.80;

// Melody detection: KaraokeMachine's `Thresholds`, its melody and singing-range fields.

/// Minimum fraction of sounding time with one note for a channel to be a melody candidate.
///
/// A sung line is monophonic. Allowing a little slack absorbs overlapping note-offs from sloppy
/// sequencing without admitting actual chords.
pub const MELODY_MIN_MONOPHONY: f32 = 0.90;
/// The same minimum for a channel that pairs with the words: the syllables land on its notes at
/// [`MELODY_MIN_LYRIC_ALIGNMENT`] or better, and its notes start on syllables at
/// [`MELODY_MIN_NOTES_ON_WORDS`] or better. A sung line is often doubled a third below on its own
/// channel through a chorus; the pairing is what lets the floor drop.
pub const MELODY_MIN_MONOPHONY_ALIGNED: f32 = 0.60;
/// Least share of a channel's notes, among those played while the words run, that must start
/// within [`NOTE_ALIGN_WINDOW_MS`] of a syllable for the lower monophony floor to apply.
pub const MELODY_MIN_NOTES_ON_WORDS: f32 = 0.70;
/// Minimum syllable-to-note alignment for alignment alone to qualify a channel.
pub const MELODY_MIN_LYRIC_ALIGNMENT: f32 = 0.70;
/// How far ahead of the runner-up the winner must score. Below this, detection abstains.
pub const MELODY_MARGIN: f32 = 1.5;
/// How close a note onset must be to a syllable to count as the note being sung.
pub const NOTE_ALIGN_WINDOW_MS: u32 = 60;
/// How close a syllable and its own note must be for the two to count as a pair: words timed by
/// hand sit up to a fifth of a second from their notes.
pub const NOTE_PAIRING_WINDOW_MS: u32 = 250;
/// Least share of syllables with a note inside [`NOTE_PAIRING_WINDOW_MS`], and of the notes played
/// while the words run with a syllable inside it, for a channel to have one note for each syllable.
pub const MELODY_MIN_NOTE_PAIRING: f32 = 0.90;
/// How close a note onset must be to a syllable for the channel to count as playing while it is
/// sung: whether the channel is there under the words at all.
pub const MELODY_PRESENCE_WINDOW_MS: u32 = 1_000;
/// Least share of syllables with a note on a channel within [`MELODY_PRESENCE_WINDOW_MS`] for the
/// channel to be a melody candidate: the gate a track name cannot talk its way past.
pub const MELODY_MIN_LYRIC_PRESENCE: f32 = 0.5;
/// Channel 4 in 1-based terms, the common karaoke convention, used only as a tiebreaker.
pub const CONVENTIONAL_MELODY_CHANNEL: u8 = 3;
/// Least share of a file's syllables that must be one Latin letter for its words to count as typed
/// one letter to an event, and its alignment to be measured on line starts.
pub const LETTER_TYPED_SHARE: f32 = 0.90;
/// Fewest syllables a file needs before that share is judged.
pub const LETTER_TYPED_MIN_SYLLABLES: usize = 32;
/// Fewest lines a letter-typed file needs for its line starts to stand in for its syllables.
pub const LETTER_TYPED_MIN_LINES: usize = 8;

/// Lowest note still plausibly sung: G2, below a bass voice.
pub const VOCAL_KEY_MIN: u8 = 43;
/// Highest note still plausibly sung: C6, above a soprano.
pub const VOCAL_KEY_MAX: u8 = 84;
/// Lowest plausible median note, G3. The median describes the register; the extremes do not.
pub const VOCAL_MEDIAN_MIN: u8 = 55;
/// Highest plausible median note, G5.
pub const VOCAL_MEDIAN_MAX: u8 = 79;
/// Fraction of a channel's notes that must be inside the singing range for it to be a melody
/// candidate at all: a gate, not a bonus.
pub const MELODY_MIN_VOCAL_FRACTION: f32 = 0.90;

/// Whether a channel's notes sit where a person could sing them: the median in the comfortable
/// register and nearly every note inside the plausible range.
pub fn is_vocal_range(median_key: u8, vocal_key_fraction: f32) -> bool {
    (VOCAL_MEDIAN_MIN..=VOCAL_MEDIAN_MAX).contains(&median_key)
        && vocal_key_fraction >= MELODY_MIN_VOCAL_FRACTION
}
