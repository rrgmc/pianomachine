//! Laying the keys of a keyboard out across a width.

/// Whether a MIDI key is a black key.
pub fn is_black(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

/// The name of a MIDI key's pitch class, without the octave: `C`, `C#`, `D` and so on.
pub fn note_name(key: u8) -> &'static str {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    NAMES[usize::from(key % 12)]
}

/// The keys shown, from `first` to `last` inclusive, both white keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRange {
    /// Lowest key shown.
    pub first: u8,
    /// Highest key shown.
    pub last: u8,
}

impl KeyRange {
    /// The 88 keys of a piano, A0 to C8.
    pub const PIANO: Self = Self {
        first: 21,
        last: 108,
    };

    /// Fewest keys shown before the closing C, so a song in a narrow range still reads as a
    /// keyboard: three octaves.
    const MIN_KEYS: u8 = 36;

    /// Whole octaves (C to B) around the keys a song plays, at least three octaves wide.
    pub fn around(lowest: u8, highest: u8) -> Self {
        let (lowest, highest) = (lowest.min(highest), highest.max(lowest).min(127));
        let mut first = lowest - lowest % 12;
        let mut last = (highest - highest % 12).saturating_add(11).min(127);
        while last - first + 1 < Self::MIN_KEYS {
            if first >= 12 && (first + last) / 2 > 60 {
                first -= 12;
            } else if last <= 127 - 12 {
                last += 12;
            } else {
                first = first.saturating_sub(12);
            }
        }
        // End on a C, as a real keyboard does.
        if last < 127 {
            last += 1;
        }
        Self { first, last }
    }

    /// The C at or below `lowest` to the C above `highest`: no wider than the keys need, at least
    /// one octave. The second roll's keys, which take only the width of the parts on it.
    pub fn fitting(lowest: u8, highest: u8) -> Self {
        let (lowest, highest) = (lowest.min(highest), highest.max(lowest).min(127));
        let first = lowest - lowest % 12;
        let last = (highest - highest % 12).saturating_add(12).min(127);
        Self { first, last }
    }

    /// Whether `key` is shown.
    pub fn contains(&self, key: u8) -> bool {
        (self.first..=self.last).contains(&key)
    }

    /// How many white keys are shown.
    pub fn white_keys(&self) -> u16 {
        (self.first..=self.last).filter(|k| !is_black(*k)).count() as u16
    }
}

/// Where a key is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeySpan {
    /// Left edge.
    pub x: f32,
    /// Width.
    pub w: f32,
    /// Whether it is a black key, drawn shorter and over the white keys.
    pub black: bool,
}

/// A key range laid out across a width.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyboard {
    range: KeyRange,
    /// Left edge of the lowest key.
    left: f32,
    white_width: f32,
    /// Index of each key's white key (for a black key, the white key to its right).
    white_index: Vec<u16>,
}

impl Keyboard {
    /// Width of a black key, against a white key's.
    pub(crate) const BLACK_WIDTH: f32 = 0.6;

    /// Lays `range` out across `width`, from the left edge.
    pub fn new(range: KeyRange, width: f32) -> Self {
        Self::within(range, 0.0, width)
    }

    /// Lays `range` out across `width`, starting `left` pixels from the left edge.
    pub fn within(range: KeyRange, left: f32, width: f32) -> Self {
        let mut white_index = Vec::with_capacity(usize::from(range.last - range.first) + 1);
        let mut whites: u16 = 0;
        for key in range.first..=range.last {
            white_index.push(whites);
            if !is_black(key) {
                whites += 1;
            }
        }
        Self {
            range,
            left,
            white_width: width / f32::from(whites.max(1)),
            white_index,
        }
    }

    /// Lays `range` out in the `width` pixels from `left`, its white keys no wider than
    /// `max_white`, centered when that leaves room on either side.
    pub fn centered(range: KeyRange, left: f32, width: f32, max_white: f32) -> Self {
        let mut keyboard = Self::within(range, left, width);
        if keyboard.white_width > max_white {
            let whites = width / keyboard.white_width;
            keyboard.white_width = max_white;
            keyboard.left = left + (width - whites * max_white) / 2.0;
        }
        keyboard
    }

    /// The keys laid out.
    pub fn range(&self) -> KeyRange {
        self.range
    }

    /// Width of a white key.
    pub fn white_width(&self) -> f32 {
        self.white_width
    }

    /// Where `key` is drawn, if it is shown.
    pub fn span(&self, key: u8) -> Option<KeySpan> {
        if !self.range.contains(key) {
            return None;
        }
        let index = f32::from(self.white_index[usize::from(key - self.range.first)]);
        let left = self.left;
        Some(if is_black(key) {
            let w = self.white_width * Self::BLACK_WIDTH;
            KeySpan {
                x: left + index * self.white_width - w / 2.0,
                w,
                black: true,
            }
        } else {
            KeySpan {
                x: left + index * self.white_width,
                w: self.white_width,
                black: false,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names_follow_the_octave() {
        assert_eq!(note_name(60), "C");
        assert_eq!(note_name(61), "C#");
        assert_eq!(note_name(69), "A");
        assert_eq!(note_name(71), "B");
        assert_eq!(note_name(72), "C");
        assert!((0..128).all(|k| is_black(k) == note_name(k).ends_with('#')));
    }

    #[test]
    fn range_covers_whole_octaves_and_ends_on_c() {
        let range = KeyRange::around(50, 75);
        assert_eq!(
            range,
            KeyRange {
                first: 48,
                last: 84
            }
        );
        assert_eq!(range.first % 12, 0);
        assert_eq!(range.last % 12, 0);
    }

    #[test]
    fn a_narrow_song_still_shows_three_octaves() {
        let range = KeyRange::around(60, 64);
        assert!(range.last - range.first + 1 >= 37);
        assert!(range.contains(60) && range.contains(64));
    }

    #[test]
    fn a_fitting_range_is_no_wider_than_its_keys_need() {
        let range = KeyRange::fitting(62, 67);
        assert_eq!((range.first, range.last), (60, 72), "one octave");
        assert_eq!(range.white_keys(), 8);
        let range = KeyRange::fitting(55, 74);
        assert_eq!((range.first, range.last), (48, 84));
        let top = KeyRange::fitting(120, 127);
        assert_eq!((top.first, top.last), (120, 127));
    }

    #[test]
    fn extreme_keys_stay_in_midi_range() {
        let range = KeyRange::around(0, 127);
        assert_eq!(range.first, 0);
        assert_eq!(range.last, 127);
        let low = KeyRange::around(0, 2);
        assert_eq!(low.first, 0);
        let high = KeyRange::around(125, 127);
        assert_eq!(high.last, 127);
    }

    #[test]
    fn white_keys_tile_the_width_and_black_keys_sit_on_their_border() {
        // One octave C4..C5: eight white keys.
        let keyboard = Keyboard::new(
            KeyRange {
                first: 60,
                last: 72,
            },
            800.0,
        );
        assert_eq!(keyboard.white_width(), 100.0);
        let c = keyboard.span(60).expect("C");
        let c_sharp = keyboard.span(61).expect("C#");
        let d = keyboard.span(62).expect("D");
        let top_c = keyboard.span(72).expect("C5");
        assert_eq!((c.x, c.w, c.black), (0.0, 100.0, false));
        assert_eq!(d.x, 100.0);
        assert!(c_sharp.black);
        assert_eq!(c_sharp.x + c_sharp.w / 2.0, 100.0);
        assert_eq!(top_c.x + top_c.w, 800.0);
        assert_eq!(keyboard.span(73), None);
        let moved = Keyboard::within(keyboard.range(), 50.0, 800.0);
        assert_eq!(moved.span(60).expect("C").x, 50.0);
        assert_eq!(moved.span(72).map(|s| s.x + s.w), Some(850.0));
    }

    #[test]
    fn a_wide_window_caps_the_keys_and_centers_them() {
        let range = KeyRange {
            first: 60,
            last: 72,
        };
        let capped = Keyboard::centered(range, 50.0, 800.0, 40.0);
        assert_eq!(capped.white_width(), 40.0);
        // Eight keys of 40 leave 480 pixels, 240 on each side.
        assert_eq!(capped.span(60).expect("C").x, 290.0);
        assert_eq!(capped.span(72).map(|s| s.x + s.w), Some(610.0));
        // Narrow enough already: laid out as before.
        assert_eq!(
            Keyboard::centered(range, 50.0, 800.0, 200.0),
            Keyboard::within(range, 50.0, 800.0)
        );
    }
}
