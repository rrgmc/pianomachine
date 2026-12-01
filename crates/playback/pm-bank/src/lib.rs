//! The General MIDI SoundFont that comes with PianoMachine: **GeneralUser GS 2.0.3** by
//! S. Christian Collins, compiled into the program so a song always has a bank to play with.
//!
//! The apps load it when no SoundFont is set or the one set does not load, and say so; Colombo is
//! still the recommended bank. Its license allows bundling and asks for no attribution; it is
//! `assets/LICENSE-GeneralUser-GS.txt`, with where the file came from in `assets/README.md`.
//!
//! Parsing copies the samples out of the embedded bytes, so call [`load`] once, at startup, and
//! share the result; never from the audio callback.

use std::sync::Arc;

use rustysynth::{SoundFont, SoundFontError};

/// The bank's name and version, for notices and logs.
pub const NAME: &str = "GeneralUser GS 2.0.3";

/// The `.sf2` file, as distributed.
pub const BYTES: &[u8] = include_bytes!("../assets/GeneralUser-GS.sf2");

/// Parses the bundled bank.
pub fn load() -> Result<Arc<SoundFont>, SoundFontError> {
    SoundFont::new(&mut &BYTES[..]).map(Arc::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_bank_parses_and_has_general_midi_presets() {
        let bank = load().expect("the bundled bank parses");
        let has = |bank_number, patch| {
            bank.get_presets()
                .iter()
                .any(|p| p.get_bank_number() == bank_number && p.get_patch_number() == patch)
        };
        // Every melodic program of General MIDI, in bank 0.
        for program in 0..128 {
            assert!(has(0, program), "no preset for program {program} in bank 0");
        }
        // The standard drum kit, which General MIDI's channel 10 plays from bank 128.
        assert!(has(128, 0), "no standard drum kit in bank 128");
    }
}
