//! The device's name, which the app announces itself by on the home network
//! (`pm_api::discover`), so a remote's list says which app is which: a computer's name, or a
//! phone's or a television's model.

// What only Android compiles is `device_name/android.rs`, and every other platform's
// `device_name/other.rs`, so CI can tell the two apart from a path.
#[cfg(target_os = "android")]
#[path = "device_name/android.rs"]
mod platform;
#[cfg(not(target_os = "android"))]
#[path = "device_name/other.rs"]
mod platform;

/// The device's name, tidied ([`tidy`]); `PianoMachine` when it has none worth showing.
#[must_use]
pub fn device_name() -> String {
    tidy(&platform::raw_name()).unwrap_or_else(|| "PianoMachine".to_owned())
}

/// A name as a list shows it: without a `.local` or other domain after the host's name, and none
/// for an empty one or `localhost`, which says nothing.
fn tidy(raw: &str) -> Option<String> {
    let name = raw.trim();
    let name = name.strip_suffix(".local").unwrap_or(name);
    let name = match name.split_once('.') {
        // A host's name with a domain after it; a name with a dot in it and spaces is a model's.
        Some((host, _)) if !name.contains(' ') => host,
        _ => name,
    };
    (!name.is_empty() && !name.eq_ignore_ascii_case("localhost")).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_shown_without_its_domain() {
        assert_eq!(tidy("Studio-PC").as_deref(), Some("Studio-PC"));
        assert_eq!(tidy("studio-mac.local").as_deref(), Some("studio-mac"));
        assert_eq!(tidy("box.example.net").as_deref(), Some("box"));
        assert_eq!(
            tidy(" Google TV Streamer ").as_deref(),
            Some("Google TV Streamer")
        );
        assert_eq!(tidy("localhost"), None);
        assert_eq!(tidy(""), None);
    }

    #[test]
    fn this_device_has_a_name() {
        assert!(!device_name().is_empty());
    }
}
