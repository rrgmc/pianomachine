//! Pieces of the command line both apps read the same way: lists of keys and of parts, and a
//! lane's parts. Each app's own switches are its own; these, and the window's
//! ([`crate::form::Form::option`]) and the practice aids' ([`crate::practice::Practice::option`]),
//! are shared so a switch means the same in both.

use std::ffi::OsString;

use anyhow::{Context, Result};

/// Keys from a `--held` list such as `60,64,67`, one bit per key.
pub fn held_keys(option: &str, list: Option<OsString>) -> Result<u128> {
    let list = list.with_context(|| format!("{option} needs key numbers"))?;
    list.to_string_lossy()
        .split(',')
        .filter(|k| !k.is_empty())
        .try_fold(0u128, |held, key| {
            let key: u8 = key
                .trim()
                .parse()
                .ok()
                .filter(|k| *k < 128)
                .with_context(|| format!("{option}: {key} is not a key from 0 to 127"))?;
            Ok(held | (1u128 << key))
        })
}

/// The parts a `--lane` puts on a lane, `C:N,N` such as `2:3,4` (parts 3 and 4 on lane 2), as
/// (part, lane), both numbered from 0; the lane from 1 to `lanes`.
pub fn lane_parts(given: Option<OsString>, lanes: u8) -> Result<Vec<(usize, u8)>> {
    let given = given.context("--lane needs a lane and part numbers, such as 2:3,4")?;
    let given = given.to_string_lossy();
    let (lane, parts) = given
        .split_once(':')
        .context("--lane needs a lane and part numbers, such as 2:3,4")?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=lanes).contains(r))
        .with_context(|| format!("--lane: {lane} is not a lane from 1 to {lanes}"))?;
    let parts = part_numbers("--lane", Some(parts.into()))?;
    Ok(parts.into_iter().map(|part| (part, lane - 1)).collect())
}

/// Part numbers from a `--part` or `--mute` list such as `1,3`, numbered from 0.
pub fn part_numbers(option: &str, list: Option<OsString>) -> Result<Vec<usize>> {
    let list = list.with_context(|| format!("{option} needs part numbers"))?;
    list.to_string_lossy()
        .split(',')
        .filter(|n| !n.is_empty())
        .map(|n| {
            n.trim()
                .parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .map(|n| n - 1)
                .with_context(|| format!("{option}: {n} is not a part number"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_parts_and_lanes_read_as_both_apps_give_them() {
        assert_eq!(
            held_keys("--held", Some("60,64".into())).unwrap(),
            (1 << 60) | (1 << 64)
        );
        assert!(held_keys("--held", Some("128".into())).is_err());
        assert_eq!(part_numbers("--mute", Some("1,3".into())).unwrap(), [0, 2]);
        assert!(part_numbers("--mute", Some("0".into())).is_err());
        assert_eq!(
            lane_parts(Some("2:3,4".into()), 2).unwrap(),
            [(2, 1), (3, 1)]
        );
        assert!(lane_parts(Some("3:1".into()), 2).is_err());
    }
}
