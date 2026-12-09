//! What Backspace does to a line of text being typed: the song list's search, or a name (a
//! favorites folder's, a lane's, a view's).
//!
//! **Backspace takes the last letter; Ctrl, Alt or Command with it takes the whole text.** A text
//! field elsewhere takes a word or a line with those keys; a search or a name here is short
//! enough that starting over is what is wanted.

use sdl3::keyboard::Mod;

/// Whether Backspace pressed with `keymod` held takes the whole text rather than its last letter:
/// Ctrl, Alt or the Command (GUI) key is held.
pub fn erases_all(keymod: Mod) -> bool {
    keymod.intersects(
        Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LALTMOD | Mod::RALTMOD | Mod::LGUIMOD | Mod::RGUIMOD,
    )
}

/// Backspace on `text`: takes its last character, or with `all` every character.
pub fn backspace(text: &mut String, all: bool) {
    if all {
        text.clear();
    } else {
        text.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_modifier_takes_the_whole_text() {
        assert!(!erases_all(Mod::NOMOD));
        assert!(!erases_all(Mod::LSHIFTMOD));
        for held in [
            Mod::LCTRLMOD,
            Mod::RCTRLMOD,
            Mod::LALTMOD,
            Mod::RALTMOD,
            Mod::LGUIMOD,
        ] {
            assert!(erases_all(held), "{held:?}");
        }
        let mut text = String::from("Ação");
        backspace(&mut text, false);
        backspace(&mut text, false);
        assert_eq!(text, "Aç", "a letter, not a byte");
        backspace(&mut text, true);
        assert_eq!(text, "");
        backspace(&mut text, false);
        assert_eq!(text, "", "nothing left to take");
    }
}
