//! The metronome's click: a short tone, generated in the callback and mixed over the synthesizer.
//!
//! It is not a note of the synthesizer, so it sounds the same whatever the SoundFont, whatever the
//! song does to its drum channel, and whatever parts are muted; and it needs nothing but a few
//! numbers, so making it allocates nothing.

/// How long a click lasts, in seconds.
const LENGTH_S: f32 = 0.03;

/// The pitch of a click on the first beat of a bar, and of the others, in hertz.
const PITCH_HZ: (f32, f32) = (1_760.0, 1_320.0);

/// How loud a click on the first beat of a bar is, and the others, in full scale.
const GAIN: (f32, f32) = (0.45, 0.3);

/// A click being played, or silence.
#[derive(Debug, Clone)]
pub struct Click {
    sample_rate: f32,
    /// Frames left to play; 0 is silence.
    left: u32,
    /// Frames the click lasts.
    length: u32,
    /// Where the tone is in its cycle, in radians.
    phase: f32,
    /// How far the phase moves per frame.
    step: f32,
    gain: f32,
}

impl Click {
    /// Silence, at `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let sample_rate = sample_rate.max(1) as f32;
        Self {
            sample_rate,
            left: 0,
            length: (sample_rate * LENGTH_S) as u32,
            phase: 0.0,
            step: 0.0,
            gain: 0.0,
        }
    }

    /// Starts a click, `accent` for the first beat of a bar, cutting off one still sounding.
    pub fn start(&mut self, accent: bool) {
        let (pitch, gain) = if accent {
            (PITCH_HZ.0, GAIN.0)
        } else {
            (PITCH_HZ.1, GAIN.1)
        };
        self.left = self.length;
        self.phase = 0.0;
        self.step = std::f32::consts::TAU * pitch / self.sample_rate;
        self.gain = gain;
    }

    /// Adds the click to `left` and `right`, from their first frame.
    pub fn mix(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            if self.left == 0 {
                return;
            }
            // A quick fall, squared, so it ticks rather than beeps.
            let fall = self.left as f32 / self.length.max(1) as f32;
            let sample = self.phase.sin() * self.gain * fall * fall;
            *l += sample;
            *r += sample;
            self.phase = (self.phase + self.step) % std::f32::consts::TAU;
            self.left -= 1;
        }
    }

    /// Whether a click is sounding.
    pub fn sounding(&self) -> bool {
        self.left > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_sounds_briefly_and_then_is_silent() {
        let mut click = Click::new(48_000);
        let (mut left, mut right) = (vec![0.0; 2_000], vec![0.0; 2_000]);
        click.mix(&mut left, &mut right);
        assert!(left.iter().all(|s| *s == 0.0), "silent until started");
        click.start(true);
        click.mix(&mut left, &mut right);
        let loud = left.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(loud > 0.2 && loud <= 0.45);
        assert_eq!(left, right);
        assert!(left[1_440..].iter().all(|s| *s == 0.0), "30 ms at 48 kHz");
        assert!(!click.sounding());
    }
}
