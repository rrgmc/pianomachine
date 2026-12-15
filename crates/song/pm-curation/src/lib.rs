//! The Package Builder's curation database, its corpus scan and its package writer.
//!
//! **This is `pm-package-builder` without its pages**, as KaraokeMachine's `km-curation` is
//! `km-package-builder` without its: the tool's server, handlers, templates and binary live in
//! `tools/cmd/pm-package-builder`, and everything they show comes from here. Nothing in this crate
//! renders markup or answers a request.
//!
//! A root folder of MIDI and KAR files is curated through `pm-package-builder.pmbuild`, an SQLite
//! database in that folder ([`workspace`]). The [`scan`] reads every file once (again only when it
//! changes), and records each song with its suggested parts and its suitability; the [`db`] holds
//! what a person decided about it (title, artist, rating, its parts, fixes and transpose,
//! favorites, packages); [`parts`] are the operations on a song's parts and [`inspect`] what its
//! page shows of them; [`build`] writes a package from it. The module names are KaraokeMachine's, so code can move between the two.

pub mod build;
pub mod chosen;
pub mod db;
pub mod dupes;
pub mod inspect;
pub mod model;
pub mod parts;
pub mod recent;
pub mod scan;
pub mod settings;
pub mod words;
pub mod workspace;

/// The time now, as `YYYY-MM-DDTHH:MM:SSZ` in UTC: the shape every timestamp in the database has,
/// the same as SQLite's `strftime('%Y-%m-%dT%H:%M:%SZ', 'now')`.
pub fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    timestamp_of(i64::try_from(secs).unwrap_or(0))
}

/// `secs` since the Unix epoch as a timestamp in the database's shape.
pub fn timestamp_of(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Howard Hinnant's days-to-civil: the proleptic Gregorian date `days` after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_are_utc_and_zero_padded() {
        assert_eq!(timestamp_of(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp_of(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(timestamp_of(1_796_083_199), "2026-11-30T23:59:59Z");
    }
}
