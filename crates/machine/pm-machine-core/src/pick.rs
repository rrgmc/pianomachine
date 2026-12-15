//! A MIDI or KAR file picked with the system's file dialog from the song list, shown with its scores
//! before it is opened: how well it suits playing along, and how well its words suit singing along,
//! scored with the parts it opens with, the Package Builder's suggested ones
//! ([`pm_pkg::spec::suggested_entry`]), and no curator's rating.

use std::path::{Path, PathBuf};

use pm_display::ChoiceList;
use pm_song::Song;

use crate::words::{say, say_hint, say_with};

/// The extensions the file dialog offers, as its filter pattern.
pub const PATTERN: &str = "mid;midi;kar";

/// What a line of the preview does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Opens the file.
    Open,
    /// Shows the file dialog again.
    Another,
}

/// The lines that can be chosen, after the two lines of scores.
const CHOICES: [Choice; 2] = [Choice::Open, Choice::Another];
/// The lines of scores, which only inform.
const SCORES: usize = 2;

/// A picked file, read and scored, while its preview is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// Where the file is.
    pub path: PathBuf,
    /// Its name, as the heading says it.
    name: String,
    /// How well it suits playing along, 0 to 10, scored with no curator's rating.
    play: u8,
    /// How well its words suit singing along, 0 to 10, or `None` when it has no words.
    sing: Option<u8>,
    /// The line the arrows are on, among the choices.
    selected: usize,
}

impl Preview {
    /// Reads and scores the file at `path`; the error is what to tell the person.
    pub fn read(path: &Path) -> Result<Self, String> {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let bytes = std::fs::read(path).map_err(|e| cannot(&name, &e))?;
        let song = Song::from_bytes(&bytes).map_err(|e| cannot(&name, &e))?;
        let words = !song.lyrics.is_empty();
        let entry = pm_pkg::spec::suggested_entry(song, String::new());
        let play = pm_pkg::spec::score(&entry, &bytes)
            .map_err(|e| cannot(&name, &e))?
            .value;
        let sing = match words {
            true => Some(
                pm_pkg::spec::score_lyrics(&entry, &bytes)
                    .map_err(|e| cannot(&name, &e))?
                    .value,
            ),
            false => None,
        };
        Ok(Self {
            path: path.to_path_buf(),
            name,
            play,
            sing,
            selected: 0,
        })
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(CHOICES.len() - 1);
    }

    /// The line the arrows are on, as the list numbers its lines.
    pub fn selected(&self) -> usize {
        SCORES + self.selected
    }

    /// What line `line` of the list does; the lines of scores do nothing.
    pub fn choice(line: usize) -> Option<Choice> {
        line.checked_sub(SCORES)
            .and_then(|i| CHOICES.get(i))
            .copied()
    }

    /// The preview as the screen draws it: the scores, dim, then what can be done.
    pub fn view(&self) -> ChoiceList {
        let play = say_with("pick-play", &[("score", self.play.into())]);
        let sing = match self.sing {
            Some(score) => say_with("pick-sing", &[("score", score.into())]),
            None => say("pick-sing-none"),
        };
        let mut items = vec![play, sing];
        items.extend(CHOICES.iter().map(|c| match c {
            Choice::Open => say("pick-open"),
            Choice::Another => say("pick-another"),
        }));
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            title: self.name.clone(),
            items,
            selected: self.selected(),
            current: None,
            marked: Vec::new(),
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: vec![SCORES],
            headings: (0..SCORES).collect(),
        }
    }
}

/// What to say when the file named `name` cannot be read.
fn cannot(name: &str, error: &dyn std::fmt::Display) -> String {
    say_with(
        "songs-cannot-play",
        &[("name", name.into()), ("error", error.to_string().into())],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_after_the_scores_choose() {
        assert_eq!(Preview::choice(0), None);
        assert_eq!(Preview::choice(1), None);
        assert_eq!(Preview::choice(2), Some(Choice::Open));
        assert_eq!(Preview::choice(3), Some(Choice::Another));
        assert_eq!(Preview::choice(4), None);
    }

    #[test]
    fn the_selection_stays_on_the_choices() {
        let mut preview = Preview {
            path: PathBuf::from("song.mid"),
            name: "song.mid".into(),
            play: 7,
            sing: None,
            selected: 0,
        };
        preview.move_by(-5);
        assert_eq!(preview.selected(), 2);
        preview.move_by(9);
        assert_eq!(preview.selected(), 3);
        let view = preview.view();
        assert_eq!(view.items.len(), 4);
        assert_eq!(view.headings, [0, 1]);
    }

    #[test]
    fn a_file_that_is_not_midi_is_refused() {
        let dir = std::env::temp_dir().join(format!("pm-pick-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("not.mid");
        std::fs::write(&path, b"not a song").unwrap();
        assert!(Preview::read(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
