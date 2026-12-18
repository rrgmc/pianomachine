//! The card that says how to reach the app from the home network: the page's address, its QR code
//! for a phone's camera, the code the page asks for once, and beside the page's code a second one
//! for the app on a phone or a tablet to control this one as a remote ([`share::remote_link`]).
//!
//! One card, opened from Settings' *Playing from outside* and, on a television, from the song
//! list; drawn as a list is drawn over either screen ([`pm_display::ChoiceList`], whose QR codes it
//! fills): its lines the address, the code, and [`NEW_CODE`], the only one to pick, which makes a
//! new code, a password the person chose dropped with it. See `The app has an API on the home
//! network`, `The app is its own remote` and `A password of one's own, set on the admin page` in
//! `docs/decisions/interface.md`.

use std::sync::Arc;

use pm_display::{ChoiceList, QrBeside, QrMatrix};

use crate::share::{self, RemoteLink};
use crate::words::{say, say_with};

/// The card's line that makes a new code: the third.
pub const NEW_CODE: usize = 2;

/// The card for the page at `address`, asked for with `code`, a password the person chose when
/// `chosen`, which is never shown; and the app's own link for a remote at `remote`: none when the
/// app has no home network address, the page's being the loopback's then, which no other device
/// reaches, nor while a password is chosen, which a remote's link cannot carry.
#[must_use]
pub fn card(address: &str, code: &str, chosen: bool, remote: Option<&RemoteLink>) -> ChoiceList {
    let qr = QrMatrix::encode(address).map(Arc::new);
    if qr.is_none() {
        tracing::warn!(address, "the address does not fit a QR code");
    }
    let beside = remote
        .filter(|_| !chosen)
        .and_then(|remote| share::remote_link(remote).ok())
        .and_then(|link| QrMatrix::encode(&link))
        .map(|qr| {
            Arc::new(QrBeside {
                qr,
                captions: [say("api-card-for-browser"), say("api-card-for-app")],
            })
        });
    ChoiceList {
        title: say("api-card-title"),
        items: vec![
            address.to_owned(),
            if chosen {
                say("api-card-password")
            } else {
                say_with("api-card-code", &[("code", spaced(code).into())])
            },
            say("api-card-new-code"),
        ],
        // Nothing selected until Down or Up reaches New code, so Enter alone still closes it.
        selected: usize::MAX,
        current: None,
        marked: Vec::new(),
        hint: say("api-card-hint"),
        separators: Vec::new(),
        headings: Vec::new(),
        qr,
        picture: None,
        beside,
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
        let card = card("http://192.168.1.40:7370", "482913", false, None);
        assert_eq!(card.items[0], "http://192.168.1.40:7370");
        assert!(card.items[1].contains("482 913"), "{}", card.items[1]);
        assert!(card.qr.is_some());
        assert!(
            card.beside.is_none(),
            "no home network address, no remote's code"
        );
        assert_eq!(card.current, None);
        assert!(card.selected >= card.items.len(), "nothing selected");
        assert!(!card.items[NEW_CODE].is_empty());
    }

    #[test]
    fn a_password_chosen_is_never_shown_nor_given_to_a_remote() {
        let remote = RemoteLink {
            host: [192, 168, 1, 40].into(),
            port: 7370,
            code: "482913".into(),
        };
        let card = card("http://192.168.1.40:7370", "Fur;Elise", true, Some(&remote));
        assert!(
            card.items.iter().all(|line| !line.contains("Fur")),
            "{:?}",
            card.items
        );
        assert!(card.beside.is_none(), "no remote's code");
        assert!(card.qr.is_some(), "the page's still");
    }

    #[test]
    fn the_card_holds_a_remotes_code_beside_the_pages() {
        let remote = RemoteLink {
            host: [192, 168, 1, 40].into(),
            port: 7370,
            code: "482913".into(),
        };
        let card = card("http://192.168.1.40:7370", "482913", false, Some(&remote));
        let beside = card.beside.expect("the remote's code");
        assert!(card.qr.is_some());
        assert!(beside.captions.iter().all(|c| !c.is_empty()));
        let nowhere = RemoteLink { port: 0, ..remote };
        let card = super::card("http://192.168.1.40:7370", "482913", false, Some(&nowhere));
        assert!(card.beside.is_none(), "no app at port 0");
    }

    #[test]
    fn a_code_is_read_in_two_threes() {
        assert_eq!(spaced("482913"), "482 913");
        assert_eq!(spaced("48"), "48");
    }
}
