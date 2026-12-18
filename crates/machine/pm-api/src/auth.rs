//! The code the home network is asked for: made at the first start, kept in the settings, and
//! checked on every request that does not come from this device.
//!
//! KaraokeMachine's admin password, cut to one secret and nothing more: there are no levels and no
//! tokens (see `The app has an API on the home network` in `docs/decisions/interface.md`). The app
//! makes six digits at its first start and shows them on its own screen, so reading them means
//! being in the room; the person may replace them with a password of their own ([`is_password`]),
//! from the admin page, and the app's screen puts a made code back (`A password of one's own, set on
//! the admin page` in the same file). A browser gives it once, on the page, and keeps it in a
//! cookie ([`COOKIE`], [`set_cookie`]); a program sends it in a header ([`HEADER`]).
//!
//! **Wrong codes are counted**, as KaraokeMachine counts wrong passwords: five a minute from one
//! address and twenty from everywhere, since against six digits the budget is the whole of the
//! defense and addresses are free on a home network.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How many digits the code has.
pub const CODE_DIGITS: usize = 6;

/// The cookie the page keeps the code in.
pub const COOKIE: &str = "pm_code";

/// The header a program sends the code in.
pub const HEADER: &str = "x-pm-code";

/// The fewest characters a password of the person's own has: KaraokeMachine's floor.
pub const PASSWORD_MIN: usize = 4;

/// The most characters a password of the person's own has.
pub const PASSWORD_MAX: usize = 64;

/// How long a browser keeps the code: a year, as it never changes on its own.
pub const COOKIE_MAX_AGE: u32 = 60 * 60 * 24 * 365;

/// Wrong codes allowed from one address inside [`WINDOW`].
pub const MAX_WRONG_PER_ADDRESS: u32 = 5;

/// Wrong codes allowed from everywhere inside [`WINDOW`].
pub const MAX_WRONG: u32 = 20;

/// The time the wrong codes are counted over.
pub const WINDOW: Duration = Duration::from_secs(60);

/// A new code: six digits, never starting with zero, as KaraokeMachine's factory PIN, since a
/// code read as a number loses a leading zero.
///
/// # Panics
///
/// If the system gives no random bytes, which no system the app runs on does.
#[must_use]
pub fn new_code() -> String {
    let mut bytes = [0_u8; CODE_DIGITS];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    bytes
        .iter()
        .enumerate()
        .map(|(at, byte)| {
            // The bias of ten values out of 256 is a fraction of a percent, and worth nothing
            // against a counted guess.
            let digit = if at == 0 { 1 + byte % 9 } else { byte % 10 };
            char::from(b'0' + digit)
        })
        .collect()
}

/// Whether `code` reads as a code this app makes: six digits.
#[must_use]
pub fn is_code(code: &str) -> bool {
    code.len() == CODE_DIGITS && code.bytes().all(|b| b.is_ascii_digit())
}

/// Whether `password` may be the person's own: [`PASSWORD_MIN`] to [`PASSWORD_MAX`] letters,
/// digits and signs of plain ASCII, with no space, so it travels in a header as it is and is typed
/// the same on every keyboard. Six digits are one, as the code the app makes is.
#[must_use]
pub fn is_password(password: &str) -> bool {
    (PASSWORD_MIN..=PASSWORD_MAX).contains(&password.len())
        && password.bytes().all(|b| b.is_ascii_graphic())
}

/// Whether `given` is `code`, compared in the same time whatever matches.
#[must_use]
pub fn matches(code: &str, given: &str) -> bool {
    let (code, given) = (code.as_bytes(), given.trim().as_bytes());
    code.len() == given.len()
        && code
            .iter()
            .zip(given)
            .fold(0, |diff, (a, b)| diff | (a ^ b))
            == 0
}

/// The `Set-Cookie` value that keeps `code` in a browser.
///
/// `HttpOnly`, as no script needs it; `SameSite=Strict`, as no other site's page should send it.
/// A password's signs a cookie cannot hold (`;`, `,`, `"`, `\`) are percent-encoded, and `%`
/// with them, so [`read_cookie`] gives back what was set.
#[must_use]
pub fn set_cookie(code: &str) -> String {
    let value = encode_cookie(code);
    format!("{COOKIE}={value}; Path=/; Max-Age={COOKIE_MAX_AGE}; SameSite=Strict; HttpOnly")
}

/// `value` with what a cookie's value cannot hold percent-encoded.
fn encode_cookie(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if matches!(c, ';' | ',' | '"' | '\\' | '%') || !c.is_ascii_graphic() {
            let mut bytes = [0; 4];
            for byte in c.encode_utf8(&mut bytes).bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `value` with its `%XX` decoded; one that does not decode is taken as it is.
fn decode_cookie(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| value.get(at + 1..at + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        if let Some(byte) = hex {
            out.push(byte);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_owned())
}

/// One cookie's value from a request's `Cookie` headers, every one of them read: KaraokeMachine's
/// `km_api::cookie::read`, its percent-encoding decoded ([`set_cookie`]).
#[must_use]
pub fn read_cookie(headers: &axum::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| decode_cookie(value.trim()))
}

/// Wrong codes in one window: from one address, or from everywhere.
#[derive(Debug, Clone, Copy)]
struct Wrong {
    count: u32,
    since: Instant,
}

impl Wrong {
    fn new(now: Instant) -> Self {
        Self {
            count: 0,
            since: now,
        }
    }

    fn closed(&self, now: Instant) -> bool {
        now.duration_since(self.since) >= WINDOW
    }

    fn spent(&self, budget: u32, now: Instant) -> bool {
        self.count >= budget && !self.closed(now)
    }

    fn record(&mut self, now: Instant) {
        if self.closed(now) {
            *self = Self::new(now);
        }
        self.count += 1;
    }
}

/// The wrong codes counted, by address and in all.
#[derive(Debug)]
pub struct Tries {
    by_address: Mutex<HashMap<IpAddr, Wrong>>,
    everywhere: Mutex<Wrong>,
}

impl Default for Tries {
    fn default() -> Self {
        Self {
            by_address: Mutex::new(HashMap::new()),
            everywhere: Mutex::new(Wrong::new(Instant::now())),
        }
    }
}

impl Tries {
    /// Whether `from` may try a code now: neither it nor everyone together has spent the budget.
    pub fn may_try(&self, from: IpAddr) -> bool {
        self.may_try_at(from, Instant::now())
    }

    fn may_try_at(&self, from: IpAddr, now: Instant) -> bool {
        let everywhere = self
            .everywhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if everywhere.spent(MAX_WRONG, now) {
            return false;
        }
        let by_address = self
            .by_address
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        !by_address
            .get(&from)
            .is_some_and(|wrong| wrong.spent(MAX_WRONG_PER_ADDRESS, now))
    }

    /// Counts a wrong code from `from`.
    pub fn wrong(&self, from: IpAddr) {
        self.wrong_at(from, Instant::now());
    }

    fn wrong_at(&self, from: IpAddr, now: Instant) {
        self.everywhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .record(now);
        let mut by_address = self
            .by_address
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Forget the windows gone by, so a network of addresses cannot grow this for ever.
        by_address.retain(|_, wrong| !wrong.closed(now));
        by_address
            .entry(from)
            .or_insert_with(|| Wrong::new(now))
            .record(now);
    }

    /// Forgives `from` after a right code. Not everyone's count: one right code does not vouch for
    /// the wrong ones from elsewhere.
    pub fn right(&self, from: IpAddr) {
        self.by_address
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_six_digits_never_starting_with_zero() {
        for _ in 0..200 {
            let code = new_code();
            assert!(is_code(&code), "{code}");
            assert_ne!(code.as_bytes()[0], b'0', "{code}");
        }
        assert!(!is_code("12345"));
        assert!(!is_code("12345a"));
    }

    #[test]
    fn a_password_is_four_to_sixty_four_signs_of_plain_ascii_with_no_space() {
        assert!(is_password("482913"));
        assert!(is_password("Fur;El,ise\\%\"1"));
        assert!(!is_password("abc"));
        assert!(!is_password(&"a".repeat(PASSWORD_MAX + 1)));
        assert!(is_password(&"a".repeat(PASSWORD_MAX)));
        assert!(!is_password("two words"));
        assert!(!is_password("café1"));
    }

    #[test]
    fn a_password_with_signs_a_cookie_cannot_hold_comes_back_as_set() {
        let password = "Fur;El,ise\\%\"1=";
        let set = set_cookie(password);
        let value = set.split("; ").next().expect("pair");
        assert!(
            !value[COOKIE.len() + 1..].contains([';', ',', '"', '\\']),
            "{set}"
        );
        let mut headers = axum::http::HeaderMap::new();
        headers.append(axum::http::header::COOKIE, value.parse().expect("header"));
        assert_eq!(read_cookie(&headers, COOKIE).as_deref(), Some(password));
        assert_eq!(decode_cookie("100%"), "100%", "a stray sign is kept");
    }

    #[test]
    fn only_the_code_matches() {
        assert!(matches("482913", "482913"));
        assert!(matches("482913", " 482913 "));
        assert!(!matches("482913", "482914"));
        assert!(!matches("482913", "48291"));
        assert!(!matches("482913", ""));
    }

    #[test]
    fn the_cookie_is_read_from_any_of_the_headers() {
        let mut headers = axum::http::HeaderMap::new();
        headers.append(
            axum::http::header::COOKIE,
            "other=1".parse().expect("header"),
        );
        headers.append(
            axum::http::header::COOKIE,
            "x=2; pm_code=482913".parse().expect("header"),
        );
        assert_eq!(
            read_cookie(&headers, COOKIE).as_deref(),
            Some("482913"),
            "{}",
            set_cookie("482913")
        );
        assert_eq!(read_cookie(&headers, "none"), None);
    }

    #[test]
    fn five_wrong_codes_stop_an_address_for_a_minute_and_twenty_stop_everyone() {
        let tries = Tries::default();
        let now = Instant::now();
        let one: IpAddr = [192, 168, 1, 9].into();
        for _ in 0..MAX_WRONG_PER_ADDRESS {
            assert!(tries.may_try_at(one, now));
            tries.wrong_at(one, now);
        }
        assert!(!tries.may_try_at(one, now));
        assert!(tries.may_try_at(one, now + WINDOW));

        let tries = Tries::default();
        for host in 0..u8::try_from(MAX_WRONG).expect("fits") {
            tries.wrong_at([10, 0, 0, host].into(), now);
        }
        assert!(!tries.may_try_at([10, 0, 1, 1].into(), now), "everyone");
    }

    #[test]
    fn a_right_code_forgives_its_address_only() {
        let tries = Tries::default();
        let one: IpAddr = [192, 168, 1, 9].into();
        for _ in 0..MAX_WRONG_PER_ADDRESS {
            tries.wrong(one);
        }
        assert!(!tries.may_try(one));
        tries.right(one);
        assert!(tries.may_try(one));
    }
}
