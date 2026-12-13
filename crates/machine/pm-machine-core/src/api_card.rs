//! The card that says how to reach the app from the home network: the page's address, its QR code
//! for a phone's camera, and the code the page asks for once.
//!
//! One card, opened from Settings' *Playing from outside* and, on a television, from the song
//! list; drawn as a list is drawn over either screen ([`pm_display::ChoiceList`], whose QR code it
//! fills), its two lines the address and the code, and nothing to pick. See `The app has an API on
//! the home network` in `docs/decisions/interface.md`.

use std::sync::Arc;

use pm_display::{ChoiceList, QrMatrix};

use crate::words::{say, say_with};

/// The card for the page at `address`, asked for with `code`.
#[must_use]
pub fn card(address: &str, code: &str) -> ChoiceList {
    let qr = QrMatrix::encode(address).map(Arc::new);
    if qr.is_none() {
        tracing::warn!(address, "the address does not fit a QR code");
    }
    ChoiceList {
        title: say("api-card-title"),
        items: vec![
            address.to_owned(),
            say_with("api-card-code", &[("code", spaced(code).into())]),
        ],
        // Nothing to pick: no line is marked or selected.
        selected: usize::MAX,
        current: None,
        marked: Vec::new(),
        hint: say("api-card-hint"),
        separators: Vec::new(),
        headings: Vec::new(),
        qr,
        picture: None,
    }
}

/// The code in two groups of three, as it is read aloud and typed: `482 913`.
#[must_use]
pub fn spaced(code: &str) -> String {
    if code.len() == 6 && code.is_ascii() {
        format!("{} {}", &code[..3], &code[3..])
    } else {
        code.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_holds_the_address_its_code_and_the_code() {
        let card = card("http://192.168.1.40:7370", "482913");
        assert_eq!(card.items[0], "http://192.168.1.40:7370");
        assert!(card.items[1].contains("482 913"), "{}", card.items[1]);
        assert!(card.qr.is_some());
        assert_eq!(card.current, None);
        assert!(card.selected >= card.items.len(), "nothing selected");
    }

    #[test]
    fn a_code_is_read_in_two_threes() {
        assert_eq!(spaced("482913"), "482 913");
        assert_eq!(spaced("48"), "48");
    }
}
