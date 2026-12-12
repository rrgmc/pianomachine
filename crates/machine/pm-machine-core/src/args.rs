//! Pieces of the command line both apps read the same way: lists of keys and of parts, and
//! Pocket's lane's parts (the full app reads its many lane options in its own `lane_args`, in the
//! same letters and with the same messages). Each app's own switches are its own; these, and the window's
//! ([`crate::form::Form::option`]) and the practice aids' ([`crate::practice::Practice::option`]),
//! are shared so a switch means the same in both.

use std::ffi::OsString;

use anyhow::{Context, Result, bail};
use pm_display::Letter;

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

/// The parts a `--lane` puts on a lane, `L:N,N` such as `B:3,4` (parts 3 and 4 on lane B), as
/// (part, lane), the part numbered from 0; the lane a letter from A up to the `lanes`th (Pocket's
/// three, A to C), upper or lower case. A number for the lane, as lanes were given before they
/// were lettered, is refused with the letter form, as the full app's `--lane` refuses it.
pub fn lane_parts(given: Option<OsString>, lanes: usize) -> Result<Vec<(usize, Letter)>> {
    const EXAMPLE: &str = "B:3,4";
    let last = Letter::ALL[lanes.clamp(1, Letter::COUNT) - 1].char();
    let wrong = || format!("--lane needs a lane and part numbers, such as {EXAMPLE}");
    let given = given.with_context(wrong)?;
    let given = given.to_string_lossy();
    let (lane, parts) = given.split_once(':').with_context(wrong)?;
    let lane = lane.trim();
    let letter = match Letter::parse(lane) {
        Some(letter) if letter.index() < lanes => letter,
        Some(_) => bail!("--lane: {lane} is not a lane from A to {last}"),
        None if lane.parse::<u32>().is_ok() => {
            bail!("--lane: lanes are lettered A to {last} now, such as {EXAMPLE}")
        }
        None => bail!("--lane: {lane} is not a lane from A to {last}"),
    };
    let parts = part_numbers("--lane", Some(parts.into()))?;
    if parts.is_empty() {
        bail!(wrong());
    }
    Ok(parts.into_iter().map(|part| (part, letter)).collect())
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
        let b = Letter::parse("B").unwrap();
        assert_eq!(
            lane_parts(Some("b:3,4".into()), 3).unwrap(),
            [(2, b), (3, b)]
        );
        let past = lane_parts(Some("D:1".into()), 3).unwrap_err().to_string();
        assert!(past.contains("from A to C"), "{past}");
        let number = lane_parts(Some("2:1".into()), 3).unwrap_err().to_string();
        assert!(
            number.contains("lettered A to C now, such as B:3,4"),
            "{number}"
        );
        assert!(lane_parts(Some("A".into()), 3).is_err());
        assert!(lane_parts(Some("A:".into()), 3).is_err());
    }
}
