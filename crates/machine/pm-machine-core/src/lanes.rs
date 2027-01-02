//! A song's lanes and which parts are on them: the model the Lanes and Parts panels set, with no
//! drawing, for the whole layout and the compact one.
//!
//! A part goes on one lane, A to F, or on none; a lane of notes, or of chords drawing its parts'
//! chords, exists while a part is on it. A dedicated lane, of the song's chords (a lane of chords
//! with no part) or of the lyrics, takes no part, never changes what it shows, and lasts until it
//! is removed ([`Lanes::takes_parts`]). A song's lanes may be capped below six
//! ([`Lanes::with_max`]). A lane keeps its letter while it exists and the others never renumber;
//! a new lane takes the lowest free letter, and a lane that went comes back with its name and
//! settings when its letter is taken again for the same kind of lane, until
//! [`Lanes::reset`]. Whether a lane's parts are the player's to carry is the lane's
//! ([`Lane::i_play`]); a part's own Mute and Solo stay apart from it. See [the
//! decisions](../../../docs/decisions/parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it).
//!
//! Where the lanes stand is their [`Layout`], kept here beside them: every lane has a box in it
//! once [`Lanes::sync_layout`] has run, a new lane halving the largest box. A hidden lane keeps its
//! box, closed up on the stage; so does a lane that went, until its letter is taken by another kind
//! of lane or [`Lanes::reset`], so that when it comes back it stands where it stood. See [the
//! decision](../../../docs/decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two).
//!
//! One lane that [can wait](Lanes::can_wait), a lane of notes (of keys, a staff or drums), is the
//! wait lane while there is one ([`Lanes::wait`]): the song stops at its notes in wait mode. The
//! lanes hold that through every change: the first such lane made takes it, and when it goes or
//! turns to chords the lowest letter that can wait takes over; a lane coming back does not take
//! it back. See [the
//! decision](../../../docs/decisions/playback.md#the-song-can-wait-for-the-players-notes-on-one-lane).
//! With [both hands](Lanes::both_hands) a second lane waits too ([`Lanes::second_wait`]), held
//! the same way: never the first, and the lowest other letter that can wait when it goes. See [the
//! decision](../../../docs/decisions/playback.md#wait-mode-can-wait-for-both-hands-on-two-lanes).

use pm_display::{
    ChordsFrom, LaneBass, LaneCapo, LaneClef, LaneDrums, LaneInstrument, LaneShows, LaneSimplify,
    LaneType, Layout, Letter, PartKind,
};

/// One lane: its name, what it shows and its switches. Its letter is where it is kept in
/// [`Lanes`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lane {
    /// The name the player gave it; empty for none, when it is called by its parts' families
    /// ([`Lanes::families`]).
    pub name: String,
    /// What it shows.
    pub shows: LaneShows,
    /// Where a lane of chords takes its chords from.
    pub from: ChordsFrom,
    /// What it is drawn as: a lane of chords any instrument, a lane of notes keys or a staff
    /// (any other draws keys, kept for when it shows chords again).
    pub drawn: LaneInstrument,
    /// Whether a lane of chords drawn as keys shows a slash chord's bass.
    pub bass: LaneBass,
    /// Which clef it uses on a staff; the grand staff only on a lane of notes.
    pub clef: LaneClef,
    /// Its capo, which renames the chords it shows to the shapes held: on a lane of chords drawn
    /// on strings or as names, and on the lyrics' lane.
    pub capo: LaneCapo,
    /// How a lane of drums splits its hits: a track per sound or per drum.
    pub drums: LaneDrums,
    /// Whether a lane of notes draws them simplified: a strummed chord's repeated keys as one
    /// note, its letters in one octave.
    pub simplify: LaneSimplify,
    /// I play: the lane's parts fall and are silent, for the player to carry. A lane of notes'
    /// only.
    pub i_play: bool,
    /// While any lane is soloed, only the soloed lanes' parts (and the parts soloed on their own)
    /// sound. A lane of notes' only.
    pub solo: bool,
    /// Taken off the stage, its box closed up, keeping its parts and settings.
    pub hidden: bool,
}

impl Lane {
    /// A new lane showing `shows`, its settings at their defaults.
    #[must_use]
    pub fn new(shows: LaneShows) -> Self {
        Self {
            shows,
            ..Self::default()
        }
    }

    /// What the screen draws it as: [`LaneType::Notes`] for notes and lyrics (the lyrics are
    /// told by [`Lanes::lyrics_lane`]), else its chords' source.
    #[must_use]
    pub fn lane_type(&self) -> LaneType {
        match self.shows {
            LaneShows::Notes | LaneShows::Lyrics => LaneType::Notes,
            LaneShows::Chords => self.from.lane_type(),
        }
    }

    /// Whether it sounds, and so has parts, I play and Solo: a lane of notes or of chords.
    #[must_use]
    pub fn sounds(&self) -> bool {
        self.shows.holds_parts()
    }

    /// Whether, kept with no part on it, it goes: a lane of notes, which would show nothing. A
    /// lane of chords kept with none is the song's chords, a dedicated lane, and stays; one that
    /// drew its parts' chords goes with its last part, as [`Lanes::put`] says.
    #[must_use]
    pub fn goes_when_empty(&self) -> bool {
        self.shows == LaneShows::Notes
    }
}

/// Why a part could not go on a new lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewLaneRefused {
    /// All six letters are taken, or every letter below the cap ([`Lanes::with_max`]).
    Full,
    /// The part is already alone on its lane.
    Alone,
    /// No such part.
    NoPart,
}

/// What a part was before the lanes, as the views of v1 and v2 kept it: whether it was played
/// (its notes drawn) and muted. Used to put an old view's parts on lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OldRole {
    /// Played and muted: the player's (Play).
    Play,
    /// Played and sounding (View).
    View,
    /// Neither (Hear).
    Hear,
    /// Muted and not played (Off).
    Off,
}

impl OldRole {
    /// The role of a part `played` and `muted`.
    #[must_use]
    pub fn of(played: bool, muted: bool) -> Self {
        match (played, muted) {
            (true, true) => OldRole::Play,
            (true, false) => OldRole::View,
            (false, false) => OldRole::Hear,
            (false, true) => OldRole::Off,
        }
    }
}

/// A song's lanes, by letter, the lane each part is on, and where the lanes stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Lanes {
    /// The lanes there are, by letter.
    lanes: [Option<Lane>; Letter::COUNT],
    /// The last of each letter's lanes that went, kept to come back when the letter is taken
    /// again for the same kind of lane, and whether it was a lane of parts (of notes, or of chords
    /// drawing its parts'), rather than a dedicated one.
    gone: [Option<(Lane, bool)>; Letter::COUNT],
    /// The lane each part is on, by part number.
    part: Vec<Option<Letter>>,
    /// The lane each part was last on, by part number: where the number key puts it back.
    last: Vec<Option<Letter>>,
    /// Where the lanes stand: a box for each lane once [`Lanes::sync_layout`] has run, and for
    /// the lane that went on a letter, kept for its comeback.
    layout: Layout,
    /// How many lanes there may be, 1 to six: only the letters below it are used.
    max: usize,
    /// The wait lane: one that [can wait](Lanes::can_wait) while there is one, else none.
    wait: Option<Letter>,
    /// Whether the song waits for both hands, on a second lane besides the wait lane.
    both: bool,
    /// The second wait lane, for both hands: another that can wait, while there is one.
    second: Option<Letter>,
    /// Which of the two wait lanes was chosen last, 0 or 1: a lane chosen with both lit takes
    /// the other's place.
    newest: usize,
}

impl Default for Lanes {
    /// No lanes and no parts, up to six lanes.
    fn default() -> Self {
        Self::new(0)
    }
}

impl Lanes {
    /// No lanes, and `parts` parts on none: how a song opens. Up to six lanes, A to F.
    #[must_use]
    pub fn new(parts: usize) -> Self {
        Self::with_max(parts, Letter::COUNT)
    }

    /// No lanes, `parts` parts on none, and up to `max` lanes (kept from 1 to six), on the
    /// letters below it. Every way a lane is made refuses past it as
    /// past six.
    #[must_use]
    pub fn with_max(parts: usize, max: usize) -> Self {
        Self {
            lanes: Default::default(),
            gone: Default::default(),
            part: vec![None; parts],
            last: vec![None; parts],
            layout: Layout::default(),
            max: max.clamp(1, Letter::COUNT),
            wait: None,
            both: false,
            second: None,
            newest: 0,
        }
    }

    /// The wait lane: the lane the song waits on in wait mode, while a lane that
    /// [can wait](Lanes::can_wait) exists; `None` while none does.
    #[must_use]
    pub fn wait(&self) -> Option<Letter> {
        self.wait
    }

    /// Whether lane `letter` can be the wait lane: it exists and shows notes (keys, a staff or a
    /// lane of drums). A lane of chords or of lyrics never can.
    #[must_use]
    pub fn can_wait(&self, letter: Letter) -> bool {
        self.lane(letter)
            .is_some_and(|lane| lane.shows == LaneShows::Notes)
    }

    /// Makes lane `letter` the wait lane; refused (`false`) for a lane that
    /// [cannot wait](Lanes::can_wait). The second wait lane, if it was that, takes the first's
    /// place.
    pub fn set_wait(&mut self, letter: Letter) -> bool {
        if !self.can_wait(letter) {
            return false;
        }
        if self.second == Some(letter) {
            self.second = self.wait;
        }
        self.wait = Some(letter);
        self.newest = 0;
        self.hold_wait();
        true
    }

    /// Whether the song waits for both hands: on the wait lane and a second one.
    #[must_use]
    pub fn both_hands(&self) -> bool {
        self.both
    }

    /// Waits for both hands, on a second lane besides the wait lane (the lowest other letter that
    /// can wait), or for one, on the wait lane alone.
    pub fn set_both_hands(&mut self, both: bool) {
        self.both = both;
        if !both {
            self.second = None;
        }
        self.hold_wait();
    }

    /// The second wait lane, while the song waits for [both hands](Lanes::both_hands) and a
    /// second lane can wait; never the [wait lane](Lanes::wait).
    #[must_use]
    pub fn second_wait(&self) -> Option<Letter> {
        self.second
    }

    /// The wait lanes: the wait lane, then the second one; each `None` while there is none.
    #[must_use]
    pub fn waits(&self) -> [Option<Letter>; 2] {
        [self.wait, self.second]
    }

    /// Whether lane `letter` is one the song waits on: the wait lane or the second one.
    #[must_use]
    pub fn is_wait(&self, letter: Letter) -> bool {
        self.waits().contains(&Some(letter))
    }

    /// Makes lane `letter` the second wait lane, while the song waits for both hands; refused
    /// (`false`) otherwise, or for a lane that [cannot wait](Lanes::can_wait). The wait lane, if
    /// it was that, takes the second's place.
    pub fn set_second_wait(&mut self, letter: Letter) -> bool {
        if !self.both || !self.can_wait(letter) {
            return false;
        }
        if self.wait == Some(letter) {
            self.wait = self.second;
        }
        self.second = Some(letter);
        self.newest = 1;
        self.hold_wait();
        true
    }

    /// Lane `letter` chosen to wait on, as a click on its hourglass or its menu's *Wait on this
    /// lane*: with one hand, it is the wait lane; with both, it takes the place of the wait lane
    /// chosen longer ago, unless it already is one. Refused (`false`) for a lane that [cannot
    /// wait](Lanes::can_wait).
    pub fn choose_wait(&mut self, letter: Letter) -> bool {
        if !self.can_wait(letter) {
            return false;
        }
        if self.is_wait(letter) {
            return true;
        }
        match (self.both, self.wait, self.second) {
            (true, Some(_), None) => self.set_second_wait(letter),
            // The wait lane chosen last: the second makes way.
            (true, Some(_), Some(_)) if self.newest == 0 => self.set_second_wait(letter),
            _ => self.set_wait(letter),
        }
    }

    /// Holds the wait lanes after a change: each kept while it can still wait, else the lowest
    /// letter that can and is not the other, else none; the second only with both hands. After
    /// every change of the lanes.
    fn hold_wait(&mut self) {
        let can = |lanes: &Self, letter: Option<Letter>| letter.filter(|&l| lanes.can_wait(l));
        self.wait = can(self, self.wait);
        self.second = can(self, self.second)
            .filter(|_| self.both)
            .filter(|&l| Some(l) != self.wait);
        let lowest = |lanes: &Self, not: Option<Letter>| {
            Letter::ALL
                .into_iter()
                .find(|&letter| lanes.can_wait(letter) && Some(letter) != not)
        };
        if self.wait.is_none() {
            self.wait = lowest(self, self.second).or_else(|| self.second.take());
        }
        if self.both && self.second.is_none() {
            self.second = lowest(self, self.wait);
        }
    }

    /// How many lanes there may be: six, or the cap [`Lanes::with_max`] was given.
    #[must_use]
    pub fn max(&self) -> usize {
        self.max
    }

    /// Changes the cap to `max` (kept from 1 to six), as the full app's does when its window turns
    /// compact or whole: the lanes past it stay, with their parts, and only a new lane is held to
    /// it.
    pub fn set_max(&mut self, max: usize) {
        self.max = max.clamp(1, Letter::COUNT);
    }

    /// The letters lanes may take: A up to the cap.
    fn letters(&self) -> impl Iterator<Item = Letter> + use<> {
        Letter::ALL.into_iter().take(self.max)
    }

    /// Back as the song opened: no lanes, every part on none, no lane remembered to come back, and
    /// an empty layout. The cap stays.
    pub fn reset(&mut self) {
        *self = Self::with_max(self.part.len(), self.max);
    }

    /// How many parts there are.
    #[must_use]
    pub fn parts(&self) -> usize {
        self.part.len()
    }

    /// The lane `letter`, while it exists.
    #[must_use]
    pub fn lane(&self, letter: Letter) -> Option<&Lane> {
        self.lanes[letter.index()].as_ref()
    }

    /// The lanes there are, by letter, in order.
    pub fn iter(&self) -> impl Iterator<Item = (Letter, &Lane)> {
        Letter::ALL
            .into_iter()
            .filter_map(|letter| self.lane(letter).map(|lane| (letter, lane)))
    }

    /// How many lanes there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.lanes.iter().flatten().count()
    }

    /// The letter a new lane would take: the lowest free one below the cap; `None` with six lanes,
    /// or as many as the cap.
    #[must_use]
    pub fn free(&self) -> Option<Letter> {
        self.letters().find(|&letter| self.lane(letter).is_none())
    }

    /// The lane `part` is on; `None` for none, or a part there is not.
    #[must_use]
    pub fn part_lane(&self, part: usize) -> Option<Letter> {
        self.part.get(part).copied().flatten()
    }

    /// The parts on `letter`, in part order.
    #[must_use]
    pub fn parts_on(&self, letter: Letter) -> Vec<usize> {
        (0..self.part.len())
            .filter(|&part| self.part[part] == Some(letter))
            .collect()
    }

    /// The lane of lyrics, if there is one: at most one, as there is one set of words.
    #[must_use]
    pub fn lyrics_lane(&self) -> Option<Letter> {
        self.iter()
            .find(|(_, lane)| lane.shows == LaneShows::Lyrics)
            .map(|(letter, _)| letter)
    }

    /// Whether parts go on lane `letter`: a lane of notes, or of chords with parts on it already,
    /// drawing their chords. A dedicated lane, of the song's chords or of the lyrics, takes none.
    #[must_use]
    pub fn takes_parts(&self, letter: Letter) -> bool {
        self.lane(letter)
            .is_some_and(|lane| lane.shows.takes_parts(self.part.contains(&Some(letter))))
    }

    /// Whether lane `letter` is a dedicated one: the song's chords, or the lyrics. It takes no
    /// part, and what it shows cannot change.
    #[must_use]
    pub fn dedicated(&self, letter: Letter) -> bool {
        self.lane(letter).is_some() && !self.takes_parts(letter)
    }

    /// Whether a lane showing `shows` can be made: a letter is free, and for lyrics none has them.
    #[must_use]
    pub fn can_add(&self, shows: LaneShows) -> bool {
        self.free().is_some() && (shows != LaneShows::Lyrics || self.lyrics_lane().is_none())
    }

    /// Makes a lane showing `shows` on the lowest free letter, the lane that went there coming back
    /// when it was the same kind: its name and settings, shown and not soloed. A lane of notes
    /// made here is empty, and goes again at the next change unless a part is put on it: use
    /// [`Lanes::put_on_new`] for one. A lane of chords or lyrics made here is a dedicated one.
    /// `None` when no lane can be made ([`Lanes::can_add`]).
    pub fn add(&mut self, shows: LaneShows) -> Option<Letter> {
        if !self.can_add(shows) {
            return None;
        }
        let letter = self.free()?;
        // A lane of notes is made to take a part, and a lane of parts that went comes back for
        // it, drawing chords or notes as it did; a dedicated lane comes back only as itself.
        let of_parts = shows == LaneShows::Notes;
        let lane = match self.gone[letter.index()].take() {
            // It comes back, in its box where it stood.
            Some((lane, held)) if held == of_parts && (held || lane.shows == shows) => Lane {
                hidden: false,
                solo: false,
                ..lane
            },
            // Another kind of lane: the box of the one that went goes, and the new lane is added
            // afresh at the next sync.
            _ => {
                self.layout.remove(letter);
                Lane::new(shows)
            }
        };
        self.lanes[letter.index()] = Some(lane);
        self.hold_wait();
        Some(letter)
    }

    /// Takes lane `letter` away: its parts go on no lane, and it is kept to come back, its box with
    /// it.
    pub fn remove(&mut self, letter: Letter) {
        let held = self.takes_parts(letter);
        for part in self.parts_on(letter) {
            self.part[part] = None;
        }
        if let Some(lane) = self.lanes[letter.index()].take() {
            self.gone[letter.index()] = Some((lane, held));
        }
        self.hold_wait();
    }

    /// Swaps the letters of lanes `a` and `b`: each takes the other's letter, keeping its name,
    /// settings and parts, and so stands where the other stood, as the layout keeps the boxes by
    /// letter. Refused (`false`) unless both lanes are there and differ.
    pub fn swap(&mut self, a: Letter, b: Letter) -> bool {
        if a == b || self.lane(a).is_none() || self.lane(b).is_none() {
            return false;
        }
        self.lanes.swap(a.index(), b.index());
        let other = |on: &mut Option<Letter>| {
            if *on == Some(a) {
                *on = Some(b);
            } else if *on == Some(b) {
                *on = Some(a);
            }
        };
        self.part.iter_mut().for_each(other);
        self.last.iter_mut().for_each(other);
        // The wait stays with its lane.
        other(&mut self.wait);
        other(&mut self.second);
        true
    }

    /// Puts `part` on lane `to`, or on none; refused (`false`) for a lane there is not, a lane
    /// that takes no parts ([`Lanes::takes_parts`]: a dedicated one), or a part there is not. A
    /// lane of notes left with no part goes, and so does a lane of chords drawing its parts'
    /// chords: kept with none it would turn into the song's chords, a lane of another kind.
    pub fn put(&mut self, part: usize, to: Option<Letter>) -> bool {
        if part >= self.part.len() {
            return false;
        }
        if let Some(letter) = to
            && self.part[part] != Some(letter)
            && !self.takes_parts(letter)
        {
            return false;
        }
        self.move_part(part, to);
        true
    }

    /// Puts `part`, which there is, on lane `to` or on none, whatever `to` takes: [`Lanes::put`]
    /// once it has said yes, and a new lane of parts.
    fn move_part(&mut self, part: usize, to: Option<Letter>) {
        let from = self.part[part];
        if let Some(from) = from {
            self.last[part] = Some(from);
        }
        self.part[part] = to;
        if let Some(to) = to {
            self.last[part] = Some(to);
        }
        if let Some(from) = from
            && !self.part.contains(&Some(from))
            && self.lane(from).is_some_and(Lane::sounds)
        {
            self.gone[from.index()] = self.lanes[from.index()].take().map(|lane| (lane, true));
        }
        self.hold_wait();
    }

    /// Puts `part` alone on a new lane of notes, the lowest free letter: a part's chip's *New
    /// lane*, and Alt+Shift with its number. Refused with six lanes (or the cap's), for a part
    /// already alone on its lane, and for a part there is not.
    pub fn put_on_new(&mut self, part: usize) -> Result<Letter, NewLaneRefused> {
        if part >= self.part.len() {
            return Err(NewLaneRefused::NoPart);
        }
        if let Some(on) = self.part[part]
            && self.parts_on(on).len() == 1
        {
            return Err(NewLaneRefused::Alone);
        }
        let letter = self.add(LaneShows::Notes).ok_or(NewLaneRefused::Full)?;
        // A lane of chords drawing its parts' that comes back takes the part as it did.
        self.move_part(part, Some(letter));
        Ok(letter)
    }

    /// The number key: a part on a lane goes on none; a part on none goes back on the lane it was
    /// last on while that still takes parts, else on a new lane (which brings back the lane that
    /// went, when its letter is the lowest free), else nowhere when six lanes (or the cap's) leave
    /// no room.
    /// Says whether it moved.
    pub fn toggle(&mut self, part: usize) -> bool {
        if part >= self.part.len() {
            return false;
        }
        if self.part[part].is_some() {
            return self.put(part, None);
        }
        if let Some(last) = self.last[part]
            && self.takes_parts(last)
        {
            return self.put(part, Some(last));
        }
        self.put_on_new(part).is_ok()
    }

    /// Alt with a part's number: the part to the next lane taking parts after its own, in letter
    /// order, then a new lane when it is not alone and a letter is free, and round; with `back`,
    /// the other way. A part on no lane goes on the first lane taking parts (the last, `back`), or
    /// a new one when there is none. A dedicated lane is passed over. Says whether it moved.
    pub fn step(&mut self, part: usize, back: bool) -> bool {
        if part >= self.part.len() {
            return false;
        }
        let from = self.part[part];
        let alone = from.is_some_and(|on| self.parts_on(on).len() == 1);
        // `None` among the stops stands for a new lane.
        let mut stops: Vec<Option<Letter>> = self
            .iter()
            .map(|(letter, _)| letter)
            .filter(|&letter| self.takes_parts(letter))
            .map(Some)
            .collect();
        if !alone && self.free().is_some() {
            stops.push(None);
        }
        if stops.is_empty() {
            return false;
        }
        let next = match from.and_then(|on| stops.iter().position(|&s| s == Some(on))) {
            Some(_) if stops.len() == 1 => return false,
            Some(at) if back => stops[(at + stops.len() - 1) % stops.len()],
            Some(at) => stops[(at + 1) % stops.len()],
            None if back => *stops.last().unwrap_or(&None),
            None => stops[0],
        };
        match next {
            Some(letter) => self.put(part, Some(letter)),
            None => self.put_on_new(part).is_ok(),
        }
    }

    /// Changes what lane `letter` shows: a lane with parts turns between notes and chords, keeping
    /// them. Refused are lyrics, which would take the parts off, and a dedicated lane, of the
    /// song's chords or of the lyrics ([`Lanes::dedicated`]), which keeps what it shows. I play
    /// and Solo go off on a lane that no longer sounds. Says whether it changed.
    pub fn set_shows(&mut self, letter: Letter, shows: LaneShows) -> bool {
        let Some(lane) = self.lane(letter) else {
            return false;
        };
        if lane.shows == shows || shows == LaneShows::Lyrics || self.dedicated(letter) {
            return false;
        }
        if let Some(lane) = self.lanes[letter.index()].as_mut() {
            lane.shows = shows;
            if !lane.sounds() {
                lane.i_play = false;
                lane.solo = false;
            }
        }
        self.hold_wait();
        true
    }

    /// Changes lane `letter`'s settings with `change`; nothing for a lane there is not. What it
    /// shows is [`Lanes::set_shows`]'s, and is put back if `change` touches it; I play and Solo
    /// stay off on a lane that does not sound.
    pub fn edit(&mut self, letter: Letter, change: impl FnOnce(&mut Lane)) {
        if let Some(lane) = self.lanes[letter.index()].as_mut() {
            let shows = lane.shows;
            change(lane);
            lane.shows = shows;
            if !lane.sounds() {
                lane.i_play = false;
                lane.solo = false;
            }
        }
    }

    /// Whether `part`'s notes fall: it is on a lane (of notes, as only those hold parts), shown
    /// or hidden, by part number.
    #[must_use]
    pub fn played(&self) -> Vec<bool> {
        self.part.iter().map(Option::is_some).collect()
    }

    /// Each part's lane as the screen indexes lanes, by part number: its letter's place from 0,
    /// and 0 for a part on no lane (which is not [played](Lanes::played), so never drawn).
    #[must_use]
    pub fn lane_numbers(&self) -> Vec<u8> {
        self.part
            .iter()
            .map(|on| on.map_or(0, |letter| letter.index() as u8))
            .collect()
    }

    /// Whether each part is silent, by part number: muted on its own (`own`, the Parts screen's
    /// Mute), or on a lane the player plays.
    #[must_use]
    pub fn muted(&self, own: &[bool]) -> Vec<bool> {
        (0..self.part.len())
            .map(|part| {
                own.get(part).copied().unwrap_or(false)
                    || self
                        .part_lane(part)
                        .and_then(|letter| self.lane(letter))
                        .is_some_and(|lane| lane.i_play)
            })
            .collect()
    }

    /// Whether each part is soloed, by part number: soloed on its own (`own`, the Parts screen's
    /// Solo), or on a soloed lane.
    #[must_use]
    pub fn soloed(&self, own: &[bool]) -> Vec<bool> {
        (0..self.part.len())
            .map(|part| {
                own.get(part).copied().unwrap_or(false)
                    || self
                        .part_lane(part)
                        .and_then(|letter| self.lane(letter))
                        .is_some_and(|lane| lane.solo)
            })
            .collect()
    }

    /// The families of the parts on lane `letter`, each once, in part order, `kinds` giving each
    /// part's by part number: what the lane is called while the player has not named it. Empty
    /// for a lane with no part, or with a part of no family `kinds` knows.
    #[must_use]
    pub fn families(&self, letter: Letter, kinds: &[PartKind]) -> Vec<PartKind> {
        let mut families = Vec::new();
        for part in self.parts_on(letter) {
            let Some(&kind) = kinds.get(part) else {
                return Vec::new();
            };
            if !families.contains(&kind) {
                families.push(kind);
            }
        }
        families
    }

    /// Each letter's lane as the screen reads it, by letter from A, for [`pm_display::Shown`]'s
    /// per-lane lists, `kinds` giving each part's family by part number; a letter with no lane is
    /// an empty lane of notes there.
    #[must_use]
    pub fn by_letter(&self, kinds: &[PartKind]) -> ByLetter {
        let mut out = ByLetter::default();
        for (letter, lane) in self.iter() {
            let i = letter.index();
            out.types[i] = lane.lane_type();
            out.hidden[i] = lane.hidden;
            out.bass[i] = lane.bass;
            out.instruments[i] = lane.drawn;
            out.clefs[i] = lane.clef;
            out.capos[i] = lane.capo;
            out.drums[i] = lane.drums;
            out.simplify[i] = lane.simplify;
            out.names[i].clone_from(&lane.name);
            out.families[i] = self.families(letter, kinds);
        }
        out
    }

    /// Puts the parts of a view saved before the lanes (v1 and v2) on lanes: `cells`, each part's
    /// old cell (its lane number), and `roles`, each part's play and mute as one, by part number;
    /// `lanes`, what each old cell showed, by cell. The cells in use (a part played on them, or
    /// showing chords or lyrics) become lanes lettered in the order of their numbers; past the
    /// sixth, their parts go on no lane. A cell whose played parts were all the player's (Play)
    /// becomes a lane the player plays, and a part on one with others it shares the lane with keeps
    /// its own Mute; a part not played goes on no lane, muted when it was Off. A cell that showed
    /// chords becomes a lane of chords, its parts going on no lane, where they sound as they did.
    /// Gives each part's own Mute. The layout is left empty, for [`Lanes::sync_layout`] to give
    /// the lanes the default shape: the old shape is not kept.
    #[must_use]
    pub fn from_old(cells: &[u8], roles: &[OldRole], lanes: &[(u8, Lane)]) -> (Self, Vec<bool>) {
        Self::from_old_with_max(cells, roles, lanes, Letter::COUNT)
    }

    /// [`Lanes::from_old`] for lanes capped at `max` ([`Lanes::with_max`]): past the cap's
    /// lanes, the cells' parts go on no lane.
    #[must_use]
    pub fn from_old_with_max(
        cells: &[u8],
        roles: &[OldRole],
        lanes: &[(u8, Lane)],
        max: usize,
    ) -> (Self, Vec<bool>) {
        let count = roles.len();
        let mut out = Self::with_max(count, max);
        let mut muted = vec![false; count];
        let played = |part: usize| matches!(roles.get(part), Some(OldRole::Play | OldRole::View));
        let mut used: Vec<u8> = (0..count)
            .filter(|&part| played(part))
            .filter_map(|part| cells.get(part).copied())
            .chain(
                lanes
                    .iter()
                    .filter(|(_, lane)| lane.shows != LaneShows::Notes)
                    .map(|&(cell, _)| cell),
            )
            .collect();
        used.sort_unstable();
        used.dedup();
        for (&cell, letter) in used.iter().zip(out.letters()) {
            let settings = lanes
                .iter()
                .find(|(c, _)| *c == cell)
                .map_or_else(|| Lane::new(LaneShows::Notes), |(_, lane)| lane.clone());
            let on: Vec<usize> = (0..count)
                .filter(|&part| played(part) && cells.get(part) == Some(&cell))
                .collect();
            let i_play = settings.sounds()
                && !on.is_empty()
                && on.iter().all(|&part| roles[part] == OldRole::Play);
            out.lanes[letter.index()] = Some(Lane {
                i_play,
                solo: false,
                ..settings
            });
            if out.lanes[letter.index()].as_ref().is_some_and(Lane::sounds) {
                for &part in &on {
                    out.part[part] = Some(letter);
                    out.last[part] = Some(letter);
                }
            }
        }
        for (part, role) in roles.iter().enumerate() {
            muted[part] = match role {
                OldRole::Off => true,
                // Silent as before: by its lane's I play, or by its own Mute beside parts that sound.
                OldRole::Play => !out
                    .part_lane(part)
                    .and_then(|letter| out.lane(letter))
                    .is_some_and(|lane| lane.i_play),
                OldRole::View | OldRole::Hear => false,
            };
        }
        // A lane of notes none of whose parts came over is not kept.
        for letter in Letter::ALL {
            if out.lane(letter).is_some_and(Lane::goes_when_empty)
                && out.parts_on(letter).is_empty()
            {
                out.lanes[letter.index()] = None;
            }
        }
        out.hold_wait();
        (out, muted)
    }

    /// Puts lanes and parts back as saved: `lanes` by letter, and each part's lane. A part on a
    /// lane there is not, or one that holds no parts, goes on none, and a lane of notes with no
    /// part is not made; nor is a lane past the cap ([`Lanes::with_max`]), its parts going on
    /// none. The layout is left empty: [`Lanes::set_layout`] puts a saved one back, and
    /// [`Lanes::sync_layout`] gives the lanes the default shape. The wait lane is the lowest letter
    /// that can wait: [`Lanes::set_wait`] puts a saved one back.
    pub fn restore(&mut self, lanes: Vec<(Letter, Lane)>, part: &[Option<Letter>]) {
        self.reset();
        for (letter, lane) in lanes {
            if letter.index() < self.max {
                self.lanes[letter.index()] = Some(lane);
            }
        }
        for (slot, &on) in self.part.iter_mut().zip(part) {
            *slot = on.filter(|&letter| {
                self.lanes[letter.index()]
                    .as_ref()
                    .is_some_and(Lane::sounds)
            });
        }
        self.last.clone_from(&self.part);
        for letter in Letter::ALL {
            self.close_if_empty(letter);
        }
        self.hold_wait();
    }

    /// Where the lanes stand.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Where the lanes stand, to arrange them: a divider dragged, a lane docked or swapped, a shape
    /// picked. A letter put in it that is not a lane's is taken out at the next
    /// [`Lanes::sync_layout`].
    pub fn layout_mut(&mut self) -> &mut Layout {
        &mut self.layout
    }

    /// Whether lane `letter` stands on the stage: it exists and is not hidden. What
    /// [`Layout::rects`] takes, so a hidden lane's box and a gone lane's close up.
    #[must_use]
    pub fn shown(&self, letter: Letter) -> bool {
        self.lane(letter).is_some_and(|lane| !lane.hidden)
    }

    /// Whether the layout keeps a box for `letter`: a lane's, or the gone lane's kept for its
    /// comeback.
    fn keeps(&self, letter: Letter) -> bool {
        self.lane(letter).is_some() || self.gone[letter.index()].is_some()
    }

    /// Puts the layout in step with the lanes, on a stage `size` wide and tall: every lane with no
    /// box gets one, in letter order, halving the largest ([`Layout::add`]), and a box whose lane
    /// is neither there nor kept to come back goes. After every change of the lanes, and when they
    /// are put back.
    pub fn sync_layout(&mut self, size: (f32, f32)) {
        for letter in self.layout.letters() {
            if !self.keeps(letter) {
                self.layout.remove(letter);
            }
        }
        for letter in Letter::ALL {
            if self.lane(letter).is_some() {
                self.layout.add(letter, size);
            }
        }
    }

    /// Puts the lanes in `layout`, as a view or the command line saved it: only the letters of the
    /// lanes there are (and of those kept to come back) stay. The lanes it leaves out get their
    /// boxes at the next [`Lanes::sync_layout`], which knows the stage's size.
    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        for letter in self.layout.letters() {
            if !self.keeps(letter) {
                self.layout.remove(letter);
            }
        }
    }

    /// Lets lane `letter` go when it is a lane of notes with no part on it, keeping it to come back.
    fn close_if_empty(&mut self, letter: Letter) {
        if self.lane(letter).is_some_and(Lane::goes_when_empty) && self.parts_on(letter).is_empty()
        {
            self.gone[letter.index()] = self.lanes[letter.index()].take().map(|lane| (lane, true));
        }
    }
}

/// The lanes as the screen's per-lane lists take them, by letter from A: see [`Lanes::by_letter`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ByLetter {
    /// What each lane is drawn as.
    pub types: [LaneType; Letter::COUNT],
    /// Whether each lane is hidden.
    pub hidden: [bool; Letter::COUNT],
    /// Each lane of chords' bass.
    pub bass: [LaneBass; Letter::COUNT],
    /// What each lane is drawn as.
    pub instruments: [LaneInstrument; Letter::COUNT],
    /// Each staff lane's clef.
    pub clefs: [LaneClef; Letter::COUNT],
    /// Each lane's capo.
    pub capos: [LaneCapo; Letter::COUNT],
    /// How each lane of drums splits its hits.
    pub drums: [LaneDrums; Letter::COUNT],
    /// Whether each lane of notes draws them simplified.
    pub simplify: [LaneSimplify; Letter::COUNT],
    /// Each lane's name, as the player gave it: empty for none.
    pub names: [String; Letter::COUNT],
    /// The families of each lane's parts ([`Lanes::families`]): what it is called while it has
    /// no name.
    pub families: [Vec<PartKind>; Letter::COUNT],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letter(c: &str) -> Letter {
        Letter::parse(c).unwrap()
    }

    #[test]
    fn a_lane_s_families_are_its_parts_each_once_in_part_order() {
        use PartKind::{Bass, Keys, Strings};
        let kinds = [Keys, Bass, Keys, Strings];
        let mut lanes = Lanes::new(4);
        let a = lanes.put_on_new(0).unwrap();
        assert_eq!(lanes.families(a, &kinds), [Keys]);
        lanes.put(2, Some(a));
        assert_eq!(lanes.families(a, &kinds), [Keys], "two pianos");
        lanes.put(1, Some(a));
        assert_eq!(lanes.families(a, &kinds), [Keys, Bass], "pianos and a bass");
        lanes.put(3, Some(a));
        assert_eq!(
            lanes.by_letter(&kinds).families[a.index()],
            [Keys, Bass, Strings]
        );
        lanes.put(0, None);
        lanes.put(2, None);
        assert_eq!(lanes.by_letter(&kinds).families[a.index()], [Bass, Strings]);
        let chords = lanes.add(LaneShows::Chords).unwrap();
        assert!(
            lanes.families(chords, &kinds).is_empty(),
            "a lane with no part"
        );
        assert!(
            lanes.families(a, &[]).is_empty(),
            "a part of no known family"
        );
    }

    #[test]
    fn a_new_lane_takes_the_lowest_free_letter() {
        let mut lanes = Lanes::new(4);
        assert_eq!(lanes.put_on_new(0), Ok(letter("A")));
        assert_eq!(lanes.put_on_new(1), Ok(letter("B")));
        assert_eq!(lanes.put_on_new(2), Ok(letter("C")));
        // B empties and goes; the next new lane takes B, not D.
        assert!(lanes.put(1, None));
        assert!(lanes.lane(letter("B")).is_none());
        assert_eq!(lanes.free(), Some(letter("B")));
        assert_eq!(lanes.put_on_new(3), Ok(letter("B")));
    }

    #[test]
    fn the_lanes_after_one_that_went_never_renumber() {
        let mut lanes = Lanes::new(3);
        for part in 0..3 {
            lanes.put_on_new(part).unwrap();
        }
        lanes.put(0, None);
        assert_eq!(lanes.part_lane(1), Some(letter("B")));
        assert_eq!(lanes.part_lane(2), Some(letter("C")));
        let letters: Vec<Letter> = lanes.iter().map(|(l, _)| l).collect();
        assert_eq!(letters, [letter("B"), letter("C")]);
    }

    #[test]
    fn a_lane_that_went_comes_back_with_its_name_and_settings() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        lanes.edit(a, |lane| {
            lane.name = "Right hand".into();
            lane.i_play = true;
            lane.hidden = true;
            lane.solo = true;
        });
        lanes.put(0, None);
        assert!(lanes.lane(a).is_none());
        assert_eq!(lanes.put_on_new(1), Ok(a));
        let back = lanes.lane(a).unwrap();
        assert_eq!(back.name, "Right hand");
        assert!(back.i_play);
        assert!(!back.hidden, "a lane comes back shown");
        assert!(!back.solo, "and not soloed");
        // Not for another kind of lane: a lane of chords on A starts fresh.
        lanes.put(1, None);
        assert_eq!(lanes.add(LaneShows::Chords), Some(a));
        assert_eq!(lanes.lane(a).unwrap().name, "");
        // Reset forgets it.
        lanes.remove(a);
        lanes.reset();
        assert_eq!(lanes.put_on_new(0), Ok(a));
        assert_eq!(lanes.lane(a).unwrap().name, "");
    }

    #[test]
    fn six_lanes_at_most() {
        let mut lanes = Lanes::new(7);
        for part in 0..6 {
            assert!(lanes.put_on_new(part).is_ok());
        }
        assert_eq!(lanes.put_on_new(6), Err(NewLaneRefused::Full));
        assert_eq!(lanes.add(LaneShows::Chords), None);
        assert_eq!(lanes.free(), None);
    }

    #[test]
    fn a_cap_keeps_the_lanes_to_its_first_letters() {
        assert_eq!(Lanes::new(1).max(), Letter::COUNT);
        assert_eq!(Lanes::with_max(1, 0).max(), 1);
        assert_eq!(Lanes::with_max(1, 9).max(), Letter::COUNT);
        let mut lanes = Lanes::with_max(5, 3);
        assert_eq!(lanes.max(), 3);
        for part in 0..3 {
            assert!(lanes.put_on_new(part).is_ok());
        }
        assert_eq!(lanes.put_on_new(3), Err(NewLaneRefused::Full));
        assert_eq!(lanes.add(LaneShows::Chords), None);
        assert!(!lanes.can_add(LaneShows::Lyrics));
        assert_eq!(lanes.free(), None);
        // Step offers no new lane past the cap, and the number key puts a part nowhere.
        lanes.put(3, Some(letter("A")));
        assert!(lanes.step(3, false));
        assert_eq!(lanes.part_lane(3), Some(letter("B")));
        assert!(lanes.step(3, false));
        assert_eq!(lanes.part_lane(3), Some(letter("C")));
        assert!(lanes.step(3, false));
        assert_eq!(
            lanes.part_lane(3),
            Some(letter("A")),
            "round, with no new lane"
        );
        assert!(!lanes.toggle(4));
        assert_eq!(lanes.part_lane(4), None);
        // A lane that goes frees its letter below the cap; reset keeps the cap.
        lanes.put(1, None);
        assert_eq!(lanes.free(), Some(letter("B")));
        lanes.reset();
        assert_eq!(lanes.max(), 3);
        assert_eq!(Lanes::default().max(), Letter::COUNT);
    }

    #[test]
    fn restore_drops_the_lanes_past_the_cap() {
        let mut lanes = Lanes::with_max(4, 3);
        lanes.restore(
            vec![
                (letter("A"), Lane::new(LaneShows::Notes)),
                (letter("C"), Lane::new(LaneShows::Notes)),
                (letter("D"), Lane::new(LaneShows::Notes)),
                (letter("E"), Lane::new(LaneShows::Chords)),
            ],
            &[
                Some(letter("A")),
                Some(letter("C")),
                Some(letter("D")),
                Some(letter("D")),
            ],
        );
        let letters: Vec<Letter> = lanes.iter().map(|(l, _)| l).collect();
        assert_eq!(letters, [letter("A"), letter("C")]);
        assert_eq!(lanes.part_lane(2), None);
        assert_eq!(lanes.part_lane(3), None);
        assert_eq!(lanes.free(), Some(letter("B")));
    }

    #[test]
    fn from_old_with_a_cap_lets_the_cells_past_it_go() {
        let roles = [OldRole::View; 4];
        let (lanes, _) = Lanes::from_old_with_max(&[0, 1, 2, 3], &roles, &[], 3);
        assert_eq!(lanes.max(), 3);
        assert_eq!(lanes.part_lane(2), Some(letter("C")));
        assert_eq!(lanes.part_lane(3), None);
        assert_eq!(lanes.count(), 3);
    }

    #[test]
    fn a_part_alone_on_its_lane_takes_no_new_one() {
        let mut lanes = Lanes::new(2);
        lanes.put_on_new(0).unwrap();
        assert_eq!(lanes.put_on_new(0), Err(NewLaneRefused::Alone));
        lanes.put(1, Some(letter("A")));
        assert_eq!(lanes.put_on_new(0), Ok(letter("B")));
    }

    #[test]
    fn parts_go_only_on_lanes_of_notes_or_chords() {
        let mut lanes = Lanes::new(1);
        let lyrics = lanes.add(LaneShows::Lyrics).unwrap();
        assert!(!lanes.put(0, Some(lyrics)));
        assert!(!lanes.put(0, Some(letter("E"))), "no lane E");
        assert_eq!(lanes.part_lane(0), None);
    }

    #[test]
    fn lanes_of_chords_and_lyrics_last_until_removed() {
        let mut lanes = Lanes::new(1);
        let chords = lanes.add(LaneShows::Chords).unwrap();
        let lyrics = lanes.add(LaneShows::Lyrics).unwrap();
        assert_eq!(lanes.lyrics_lane(), Some(lyrics));
        assert!(!lanes.can_add(LaneShows::Lyrics), "one lane of lyrics");
        lanes.put_on_new(0).unwrap();
        lanes.put(0, None);
        assert!(lanes.lane(chords).is_some() && lanes.lane(lyrics).is_some());
        lanes.remove(chords);
        assert!(lanes.lane(chords).is_none());
    }

    #[test]
    fn a_lane_turned_to_chords_keeps_its_parts_and_back() {
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.put(1, Some(a));
        lanes.edit(a, |lane| lane.i_play = true);
        assert!(lanes.set_shows(a, LaneShows::Chords));
        assert_eq!(lanes.parts_on(a), vec![0, 1]);
        assert!(
            lanes.lane(a).unwrap().i_play,
            "its parts still sound, or not"
        );
        assert!(lanes.takes_parts(a) && !lanes.dedicated(a));
        // Lyrics would take the parts off: refused.
        assert!(!lanes.set_shows(a, LaneShows::Lyrics));
        // A part goes on it as on a lane of notes, and back to notes it keeps them.
        assert!(lanes.put(2, Some(a)));
        assert!(lanes.set_shows(a, LaneShows::Notes));
        assert_eq!(lanes.parts_on(a), vec![0, 1, 2]);
        assert!(lanes.set_shows(a, LaneShows::Chords));
        lanes.edit(a, |lane| lane.drawn = LaneInstrument::Guitar);
        // Its last part leaving, it goes, as a lane of notes does: kept with none it would turn
        // into the song's chords, another kind of lane.
        for part in [0, 1, 2] {
            lanes.put(part, None);
        }
        assert!(lanes.lane(a).is_none());
        // The number key brings it back, drawing its part's chords as it did.
        assert!(lanes.toggle(2));
        assert_eq!(lanes.part_lane(2), Some(a));
        let back = lanes.lane(a).unwrap();
        assert_eq!(
            (back.shows, back.drawn),
            (LaneShows::Chords, LaneInstrument::Guitar)
        );
        assert!(lanes.takes_parts(a));
    }

    #[test]
    fn a_dedicated_lane_takes_no_part_and_keeps_what_it_shows() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        let chords = lanes.add(LaneShows::Chords).unwrap();
        let lyrics = lanes.add(LaneShows::Lyrics).unwrap();
        for letter in [chords, lyrics] {
            assert!(lanes.dedicated(letter) && !lanes.takes_parts(letter));
            // No part goes on it, by its chip or Add a part.
            assert!(!lanes.put(1, Some(letter)), "{letter}");
            // Nor does what it shows change, not even to lyrics or chords.
            for shows in LaneShows::ALL {
                assert!(!lanes.set_shows(letter, shows), "{letter} to {shows:?}");
            }
        }
        assert!(lanes.takes_parts(a) && !lanes.dedicated(a));
        assert!(!lanes.dedicated(letter("F")), "no lane F");
        assert_eq!(lanes.lane(chords).unwrap().shows, LaneShows::Chords);
        assert_eq!(lanes.lane(lyrics).unwrap().shows, LaneShows::Lyrics);
        // Alt with a number passes it over: part 0, alone on A, has nowhere to go.
        assert!(!lanes.step(0, false));
        assert!(!lanes.step(0, true));
        // Part 1, on none, goes on A, the one lane taking parts, and back to a new lane after it.
        assert!(lanes.step(1, false));
        assert_eq!(lanes.part_lane(1), Some(a));
        assert!(lanes.step(1, false));
        assert_eq!(lanes.part_lane(1), Some(letter("D")));
        // Alt+Shift and the number key make a lane of notes, never using it.
        lanes.put(1, None);
        assert_eq!(lanes.put_on_new(1), Ok(letter("D")));
        assert!(lanes.toggle(1) && lanes.toggle(1));
        assert_eq!(lanes.part_lane(1), Some(letter("D")));
        assert!(lanes.parts_on(chords).is_empty() && lanes.parts_on(lyrics).is_empty());
    }

    #[test]
    fn a_dedicated_lane_removed_comes_back_only_as_itself() {
        let mut lanes = Lanes::new(1);
        let chords = lanes.add(LaneShows::Chords).unwrap();
        lanes.edit(chords, |lane| lane.drawn = LaneInstrument::Ukulele);
        lanes.remove(chords);
        // A part's new lane on its letter is a lane of notes, fresh.
        assert_eq!(lanes.put_on_new(0), Ok(chords));
        let notes = lanes.lane(chords).unwrap();
        assert_eq!(
            (notes.shows, notes.drawn),
            (LaneShows::Notes, LaneInstrument::Keys)
        );
        // The song's chords again on a letter it went from bring it back.
        lanes.remove(chords);
        assert_eq!(lanes.add(LaneShows::Chords), Some(chords));
        assert_eq!(lanes.lane(chords).unwrap().drawn, LaneInstrument::Keys);
        lanes.edit(chords, |lane| lane.drawn = LaneInstrument::Ukulele);
        lanes.remove(chords);
        assert_eq!(lanes.add(LaneShows::Chords), Some(chords));
        assert_eq!(lanes.lane(chords).unwrap().drawn, LaneInstrument::Ukulele);
    }

    #[test]
    fn restore_keeps_a_saved_lane_of_chords_with_no_part_as_the_song_s() {
        let mut lanes = Lanes::new(2);
        lanes.restore(
            vec![
                (letter("A"), Lane::new(LaneShows::Chords)),
                (letter("B"), Lane::new(LaneShows::Chords)),
            ],
            &[None, Some(letter("B"))],
        );
        assert!(lanes.dedicated(letter("A")), "the song's chords");
        assert!(lanes.takes_parts(letter("B")), "its part's chords");
        assert!(!lanes.put(0, Some(letter("A"))));
        assert!(lanes.put(0, Some(letter("B"))));
    }

    #[test]
    fn two_lanes_swap_letters_with_their_settings_and_parts() {
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.put(1, Some(a));
        let b = lanes.put_on_new(2).unwrap();
        lanes.edit(a, |lane| {
            lane.name = "Melody".into();
            lane.i_play = true;
        });
        lanes.sync_layout((1200.0, 600.0));
        let layout = lanes.layout().to_text();
        assert!(lanes.swap(a, b));
        let now_b = lanes.lane(b).unwrap();
        assert_eq!((now_b.name.as_str(), now_b.i_play), ("Melody", true));
        assert_eq!(lanes.parts_on(b), vec![0, 1]);
        assert_eq!(lanes.parts_on(a), vec![2]);
        // The number key puts a part back on its lane's new letter.
        lanes.toggle(2);
        lanes.toggle(2);
        assert_eq!(lanes.part_lane(2), Some(a));
        // The boxes stay by letter: each lane now stands where the other stood.
        assert_eq!(lanes.layout().to_text(), layout);
        assert!(!lanes.swap(a, a));
        assert!(!lanes.swap(a, letter("D")), "no lane D");
    }

    #[test]
    fn the_number_key_takes_a_part_off_and_puts_it_back() {
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.put(1, Some(a));
        let b = lanes.put_on_new(2).unwrap();
        lanes.put(1, Some(b));
        assert!(lanes.toggle(1));
        assert_eq!(lanes.part_lane(1), None);
        assert!(lanes.toggle(1));
        assert_eq!(
            lanes.part_lane(1),
            Some(b),
            "back on the lane it was last on"
        );
        // A part never on a lane goes on a new one.
        let mut fresh = Lanes::new(1);
        assert!(fresh.toggle(0));
        assert_eq!(fresh.part_lane(0), Some(letter("A")));
    }

    #[test]
    fn alt_steps_a_part_through_the_lanes_and_a_new_one() {
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.put(1, Some(a));
        let b = lanes.put_on_new(2).unwrap();
        // Part 1 shares A: A → B → new (C) → A.
        assert!(lanes.step(1, false));
        assert_eq!(lanes.part_lane(1), Some(b));
        assert!(lanes.step(1, false));
        assert_eq!(lanes.part_lane(1), Some(letter("C")));
        // Alone on C, no new lane is offered: C → A.
        assert!(lanes.step(1, false));
        assert_eq!(lanes.part_lane(1), Some(a));
        assert!(lanes.lane(letter("C")).is_none());
        // Back from A: the new lane, the stop before A.
        assert!(lanes.step(1, true));
        assert_eq!(lanes.part_lane(1), Some(letter("C")));
    }

    #[test]
    fn i_play_and_solo_belong_to_the_lane() {
        let mut lanes = Lanes::new(4);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        lanes.edit(a, |lane| lane.i_play = true);
        let own = [false, false, false, true];
        assert_eq!(lanes.muted(&own), [true, false, false, true]);
        lanes.edit(b, |lane| lane.solo = true);
        assert_eq!(
            lanes.soloed(&[false, false, true, false]),
            [false, true, true, false]
        );
        assert_eq!(lanes.played(), [true, true, false, false]);
        assert_eq!(lanes.lane_numbers(), [0, 1, 0, 0]);
        // The lane of lyrics has neither.
        let c = lanes.add(LaneShows::Lyrics).unwrap();
        lanes.edit(c, |lane| {
            lane.i_play = true;
            lane.solo = true;
            lane.shows = LaneShows::Notes;
        });
        let lyrics = lanes.lane(c).unwrap();
        assert!(!lyrics.i_play && !lyrics.solo);
        assert_eq!(lyrics.shows, LaneShows::Lyrics);
    }

    #[test]
    fn the_roles_map_onto_lanes() {
        // Play, View, Hear, Off; parts 0 and 1 on cell 2, part 4 Play alone on cell 5.
        let roles = [
            OldRole::Play,
            OldRole::View,
            OldRole::Hear,
            OldRole::Off,
            OldRole::Play,
        ];
        let cells = [2, 2, 0, 7, 5];
        let (lanes, muted) = Lanes::from_old(&cells, &roles, &[]);
        assert_eq!(lanes.part_lane(0), Some(letter("A")));
        assert_eq!(lanes.part_lane(1), Some(letter("A")));
        assert_eq!(lanes.part_lane(2), None);
        assert_eq!(lanes.part_lane(3), None);
        assert_eq!(lanes.part_lane(4), Some(letter("B")));
        assert!(
            !lanes.lane(letter("A")).unwrap().i_play,
            "shared with a part heard"
        );
        assert!(lanes.lane(letter("B")).unwrap().i_play);
        // Part 0 stays silent by its own Mute; part 3 (Off) is muted; part 4 by its lane.
        assert_eq!(muted, [true, false, false, true, false]);
        assert_eq!(lanes.muted(&muted), [true, false, false, true, true]);
    }

    #[test]
    fn an_old_lane_of_chords_keeps_its_settings_and_its_parts() {
        let chart = Lane {
            name: "Chart".into(),
            shows: LaneShows::Chords,
            drawn: LaneInstrument::Guitar,
            ..Lane::default()
        };
        let roles = [OldRole::View, OldRole::View];
        let (lanes, _) = Lanes::from_old(&[0, 3], &roles, &[(3, chart.clone())]);
        assert_eq!(lanes.lane(letter("B")), Some(&chart));
        assert_eq!(lanes.part_lane(1), Some(letter("B")));
        assert_eq!(lanes.part_lane(0), Some(letter("A")));
    }

    #[test]
    fn restore_drops_what_cannot_stand() {
        let mut lanes = Lanes::new(3);
        lanes.restore(
            vec![
                (letter("A"), Lane::new(LaneShows::Notes)),
                (letter("C"), Lane::new(LaneShows::Notes)),
                (letter("D"), Lane::new(LaneShows::Lyrics)),
            ],
            &[Some(letter("A")), Some(letter("D")), Some(letter("F"))],
        );
        assert_eq!(lanes.part_lane(0), Some(letter("A")));
        assert_eq!(lanes.part_lane(1), None);
        assert_eq!(lanes.part_lane(2), None);
        assert!(
            lanes.lane(letter("C")).is_none(),
            "a lane of notes with no part"
        );
        assert!(lanes.lane(letter("D")).is_some());
    }

    /// The stage the layout tests sync on: wider than tall.
    const STAGE: (f32, f32) = (1200.0, 600.0);

    #[test]
    fn sync_gives_every_lane_a_box_in_letter_order() {
        let mut lanes = Lanes::new(3);
        // Made out of order: C's chords first, then parts on A and B.
        lanes.lanes[2] = Some(Lane::new(LaneShows::Chords));
        lanes.put_on_new(0).unwrap();
        lanes.put_on_new(1).unwrap();
        assert!(lanes.layout().is_empty(), "nothing until it syncs");
        lanes.sync_layout(STAGE);
        // A is the stage, B halves it across, C halves B (of the two equal boxes, the one just
        // before C's place; as wide as it is tall, so across too).
        assert_eq!(lanes.layout().to_text(), "A:50|(B|C)");
        // In step: a second sync changes nothing.
        let before = lanes.layout().clone();
        lanes.sync_layout(STAGE);
        assert_eq!(lanes.layout(), &before);
    }

    #[test]
    fn a_hidden_lane_keeps_its_box() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        lanes.sync_layout(STAGE);
        lanes.edit(a, |lane| lane.hidden = true);
        lanes.sync_layout(STAGE);
        assert_eq!(lanes.layout().letters(), [a, b]);
        assert!(!lanes.shown(a) && lanes.shown(b));
        assert!(!lanes.shown(letter("C")), "no lane C");
    }

    #[test]
    fn a_lane_that_comes_back_stands_where_it_stood() {
        let mut lanes = Lanes::new(3);
        for part in 0..3 {
            lanes.put_on_new(part).unwrap();
        }
        lanes.sync_layout(STAGE);
        // Arranged: A full height on the left, B over C on the right.
        lanes.set_layout(Layout::parse("A|(B/C)").unwrap());
        lanes.put(0, None);
        lanes.sync_layout(STAGE);
        assert!(lanes.lane(letter("A")).is_none());
        assert_eq!(
            lanes.layout().to_text(),
            "A|(B/C)",
            "its box is kept, closed up"
        );
        assert!(!lanes.shown(letter("A")));
        lanes.toggle(0);
        lanes.sync_layout(STAGE);
        assert_eq!(lanes.part_lane(0), Some(letter("A")));
        assert_eq!(lanes.layout().to_text(), "A|(B/C)");
    }

    #[test]
    fn another_kind_of_lane_on_the_letter_is_added_afresh() {
        let mut lanes = Lanes::new(3);
        for part in 0..3 {
            lanes.put_on_new(part).unwrap();
        }
        lanes.set_layout(Layout::parse("A|(B/C)").unwrap());
        lanes.put(0, None);
        lanes.sync_layout(STAGE);
        // A lane of chords takes A: the old box goes, and the new lane halves the largest box,
        // B over C taking the whole stage once A's box is gone. Of the two, B is just after A's
        // place, so A takes its first half.
        assert_eq!(lanes.add(LaneShows::Chords), Some(letter("A")));
        assert!(!lanes.layout().contains(letter("A")));
        lanes.sync_layout(STAGE);
        assert_eq!(lanes.layout().to_text(), "(A|B)/C");
    }

    #[test]
    fn reset_clears_the_layout_and_restore_leaves_it_empty() {
        let mut lanes = Lanes::new(2);
        lanes.put_on_new(0).unwrap();
        lanes.sync_layout(STAGE);
        assert!(!lanes.layout().is_empty());
        lanes.reset();
        assert!(lanes.layout().is_empty());
        lanes.put_on_new(0).unwrap();
        lanes.sync_layout(STAGE);
        lanes.restore(
            vec![(letter("B"), Lane::new(LaneShows::Notes))],
            &[Some(letter("B")), None],
        );
        assert!(lanes.layout().is_empty());
    }

    #[test]
    fn set_layout_keeps_only_the_lanes_there_are() {
        let mut lanes = Lanes::new(2);
        lanes.put_on_new(0).unwrap();
        lanes.put_on_new(1).unwrap();
        lanes.set_layout(Layout::parse("A:30|(C/B)").unwrap());
        assert_eq!(lanes.layout().letters(), [letter("A"), letter("B")]);
        assert_eq!(lanes.layout().to_text(), "A:30|B");
        // Letters put in by hand that are no lane's go at the next sync.
        lanes.layout_mut().add(letter("F"), STAGE);
        lanes.sync_layout(STAGE);
        assert!(!lanes.layout().contains(letter("F")));
    }

    #[test]
    fn the_first_lane_of_notes_made_is_the_wait_lane() {
        let mut lanes = Lanes::new(3);
        assert_eq!(lanes.wait(), None, "no lane");
        lanes.add(LaneShows::Chords).unwrap();
        lanes.add(LaneShows::Lyrics).unwrap();
        assert_eq!(lanes.wait(), None, "chords and lyrics never wait");
        let c = lanes.put_on_new(0).unwrap();
        assert_eq!(lanes.wait(), Some(c));
        let d = lanes.put_on_new(1).unwrap();
        assert_eq!(lanes.wait(), Some(c), "a later lane does not take it");
        assert!(lanes.can_wait(d) && !lanes.can_wait(letter("A")) && !lanes.can_wait(letter("F")));
    }

    #[test]
    fn the_wait_lane_is_set_only_on_a_lane_that_can_wait() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        let chords = lanes.add(LaneShows::Chords).unwrap();
        assert!(lanes.set_wait(b));
        assert_eq!(lanes.wait(), Some(b));
        assert!(!lanes.set_wait(chords));
        assert!(!lanes.set_wait(letter("F")), "no lane F");
        assert_eq!(lanes.wait(), Some(b));
        assert!(lanes.set_wait(a));
        assert_eq!(lanes.wait(), Some(a));
    }

    #[test]
    fn when_the_wait_lane_goes_the_lowest_letter_that_can_wait_takes_over() {
        let mut lanes = Lanes::new(4);
        let chords = lanes.add(LaneShows::Chords).unwrap();
        let b = lanes.put_on_new(0).unwrap();
        let c = lanes.put_on_new(1).unwrap();
        let d = lanes.put_on_new(2).unwrap();
        assert!(lanes.set_wait(d));
        // Emptied, it goes: B, the lowest that can wait, not the chords on A.
        lanes.put(2, None);
        assert_eq!(lanes.wait(), Some(b));
        // Coming back, it does not take it back.
        assert!(lanes.toggle(2));
        assert_eq!(lanes.part_lane(2), Some(d));
        assert_eq!(lanes.wait(), Some(b));
        // Removed.
        lanes.remove(b);
        assert_eq!(lanes.wait(), Some(c));
        // Turned to chords: it can wait no more.
        assert!(lanes.set_shows(c, LaneShows::Chords));
        assert_eq!(lanes.wait(), Some(d));
        // Back to notes, it waits again only when chosen.
        assert!(lanes.set_shows(c, LaneShows::Notes));
        assert_eq!(lanes.wait(), Some(d));
        // C's part moved to D: C goes, and D keeps the wait.
        lanes.put(1, Some(d));
        assert!(lanes.lane(c).is_none());
        assert_eq!(lanes.wait(), Some(d));
        // The last lane that can wait goes: none, whatever chords stay.
        lanes.put(1, None);
        lanes.put(2, None);
        assert!(lanes.lane(chords).is_some());
        assert_eq!(lanes.wait(), None);
        // The next lane of notes made takes it.
        assert_eq!(lanes.put_on_new(3), Ok(b));
        assert_eq!(lanes.wait(), Some(b));
    }

    #[test]
    fn both_hands_wait_on_a_second_lane_never_the_first() {
        let mut lanes = Lanes::new(4);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        let c = lanes.put_on_new(2).unwrap();
        let chords = lanes.add(LaneShows::Chords).unwrap();
        assert_eq!(lanes.second_wait(), None, "one hand at first");
        assert!(!lanes.set_second_wait(b), "no second with one hand");
        lanes.set_both_hands(true);
        assert!(lanes.both_hands());
        assert_eq!(lanes.waits(), [Some(a), Some(b)], "the lowest other letter");
        assert!(lanes.is_wait(b) && !lanes.is_wait(c));
        assert!(!lanes.set_second_wait(chords));
        assert!(lanes.set_second_wait(c));
        assert_eq!(lanes.waits(), [Some(a), Some(c)]);
        // Choosing the first as the second swaps them.
        assert!(lanes.set_second_wait(a));
        assert_eq!(lanes.waits(), [Some(c), Some(a)]);
        assert!(lanes.set_wait(a));
        assert_eq!(lanes.waits(), [Some(a), Some(c)]);
        // The second goes: the lowest other letter takes over.
        lanes.put(2, None);
        assert_eq!(lanes.waits(), [Some(a), Some(b)]);
        // The first goes, and only the second can wait: it is the first.
        lanes.put(0, None);
        assert_eq!(lanes.waits(), [Some(b), None]);
        // One hand again: the first alone.
        let d = lanes.put_on_new(3).unwrap();
        assert_eq!(lanes.waits(), [Some(b), Some(d)]);
        lanes.set_both_hands(false);
        assert_eq!(lanes.waits(), [Some(b), None]);
    }

    #[test]
    fn with_one_lane_that_can_wait_both_hands_wait_on_it_alone() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        lanes.set_both_hands(true);
        assert_eq!(lanes.waits(), [Some(a), None]);
        // A second lane of notes made takes the second wait.
        let b = lanes.put_on_new(1).unwrap();
        assert_eq!(lanes.waits(), [Some(a), Some(b)]);
        // Letters swapped, each wait stays with its lane.
        assert!(lanes.swap(a, b));
        assert_eq!(lanes.waits(), [Some(b), Some(a)]);
    }

    #[test]
    fn a_lane_chosen_with_both_lit_takes_the_place_of_the_one_chosen_longer_ago() {
        let mut lanes = Lanes::new(4);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        let c = lanes.put_on_new(2).unwrap();
        let d = lanes.put_on_new(3).unwrap();
        // One hand: the lane chosen is the wait lane.
        assert!(lanes.choose_wait(b));
        assert_eq!(lanes.waits(), [Some(b), None]);
        lanes.set_both_hands(true);
        assert_eq!(lanes.waits(), [Some(b), Some(a)]);
        // B was chosen last: A makes way.
        assert!(lanes.choose_wait(c));
        assert_eq!(lanes.waits(), [Some(b), Some(c)]);
        // Now C was: B makes way.
        assert!(lanes.choose_wait(d));
        assert_eq!(lanes.waits(), [Some(d), Some(c)]);
        // A lane already waited on stays as it is.
        assert!(lanes.choose_wait(c));
        assert_eq!(lanes.waits(), [Some(d), Some(c)]);
    }

    #[test]
    fn the_wait_stays_with_its_lane_when_letters_swap() {
        let mut lanes = Lanes::new(2);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        assert_eq!(lanes.wait(), Some(a));
        assert!(lanes.swap(a, b));
        assert_eq!(lanes.parts_on(b), [0]);
        assert_eq!(lanes.wait(), Some(b), "part 0's lane, now B");
    }

    #[test]
    fn reset_restore_and_old_views_hold_the_wait_lane() {
        let mut lanes = Lanes::new(3);
        lanes.put_on_new(0).unwrap();
        lanes.reset();
        assert_eq!(lanes.wait(), None);
        // Restored, the lowest letter that can wait; a saved one is set after.
        lanes.restore(
            vec![
                (letter("A"), Lane::new(LaneShows::Chords)),
                (letter("B"), Lane::new(LaneShows::Notes)),
                (letter("C"), Lane::new(LaneShows::Notes)),
                (letter("D"), Lane::new(LaneShows::Notes)),
            ],
            &[Some(letter("B")), Some(letter("C")), None],
        );
        assert_eq!(lanes.wait(), Some(letter("B")), "D, empty, is not made");
        assert!(lanes.set_wait(letter("C")));
        assert!(!lanes.set_wait(letter("D")));
        // Capped: the lanes past the cap are not made, nor wait.
        let mut capped = Lanes::with_max(2, 1);
        capped.restore(
            vec![(letter("B"), Lane::new(LaneShows::Notes))],
            &[Some(letter("B")), None],
        );
        assert_eq!(capped.wait(), None);
        // An old view's lanes.
        let roles = [OldRole::View, OldRole::View];
        let chart = Lane::new(LaneShows::Chords);
        let (old, _) = Lanes::from_old(&[0, 3], &roles, &[(0, chart)]);
        assert_eq!(old.wait(), Some(letter("B")));
    }
}
