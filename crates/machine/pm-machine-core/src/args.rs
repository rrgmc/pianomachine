//! Pieces of the command line read the same way wherever they are given: lists of keys and of
//! parts (the app reads its many lane options in its own `lane_args`). These, the window's
//! ([`crate::form::Form::option`]) and the practice aids' ([`crate::practice::Practice::option`])
//! live here so a switch means the same wherever it is read.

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
    fn keys_and_parts_read_as_given() {
        assert_eq!(
            held_keys("--held", Some("60,64".into())).unwrap(),
            (1 << 60) | (1 << 64)
        );
        assert!(held_keys("--held", Some("128".into())).is_err());
        assert_eq!(part_numbers("--mute", Some("1,3".into())).unwrap(), [0, 2]);
        assert!(part_numbers("--mute", Some("0".into())).is_err());
    }
}
