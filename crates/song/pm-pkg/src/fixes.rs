//! The JSON form of a [`Fix`]: KaraokeMachine's `{"fix":"mute_channel","channel":3}`.
//!
//! A fix this build does not know is kept whole, as the JSON it was read from, so a manifest
//! rewritten by an older build loses nothing. A known fix with a channel past 15 or a program past
//! 127 is refused: the shape is understood and the argument is wrong, which is a corrupt manifest
//! rather than a newer one. Keys of an unknown fix come back sorted.

use pm_song::{CHANNELS, Fix};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The known shapes, from which the wire format is derived.
#[derive(Serialize, Deserialize)]
#[serde(tag = "fix", rename_all = "snake_case", deny_unknown_fields)]
enum Known {
    IgnoreBankSelect {
        channel: u8,
    },
    MuteChannel {
        channel: u8,
    },
    ForceProgram {
        channel: u8,
        program: u8,
    },
    // KaraokeMachine's wire name, in its UK spelling: packages are shared with it.
    #[serde(rename = "recentre_bend")]
    RecenterBend {
        channel: u8,
    },
}

/// A fix as JSON.
pub fn to_json(fix: &Fix) -> serde_json::Value {
    let known = match *fix {
        Fix::IgnoreBankSelect { channel } => Known::IgnoreBankSelect { channel },
        Fix::MuteChannel { channel } => Known::MuteChannel { channel },
        Fix::ForceProgram { channel, program } => Known::ForceProgram { channel, program },
        Fix::RecenterBend { channel } => Known::RecenterBend { channel },
        Fix::Unknown(ref text) => {
            return serde_json::from_str(text)
                .unwrap_or_else(|_| serde_json::Value::String(text.clone()));
        }
    };
    serde_json::to_value(known).expect("a known fix always serializes")
}

/// A fix from JSON: a known one checked, anything else kept as [`Fix::Unknown`].
pub fn from_json(value: serde_json::Value) -> Result<Fix, String> {
    let channel = |channel: u8| {
        if usize::from(channel) < CHANNELS {
            Ok(channel)
        } else {
            Err(format!("fix channel {channel} is not 0-15"))
        }
    };
    Ok(match Known::deserialize(&value) {
        Ok(Known::IgnoreBankSelect { channel: c }) => Fix::IgnoreBankSelect {
            channel: channel(c)?,
        },
        Ok(Known::MuteChannel { channel: c }) => Fix::MuteChannel {
            channel: channel(c)?,
        },
        Ok(Known::ForceProgram {
            channel: c,
            program,
        }) => {
            if program > 127 {
                return Err(format!("fix program {program} is not 0-127"));
            }
            Fix::ForceProgram {
                channel: channel(c)?,
                program,
            }
        }
        Ok(Known::RecenterBend { channel: c }) => Fix::RecenterBend {
            channel: channel(c)?,
        },
        Err(_) => Fix::Unknown(value.to_string()),
    })
}

/// `#[serde(with)]` for a `Vec<Fix>`.
pub(crate) mod list {
    use super::*;

    pub fn serialize<S: Serializer>(fixes: &[Fix], serializer: S) -> Result<S::Ok, S::Error> {
        let values: Vec<serde_json::Value> = fixes.iter().map(to_json).collect();
        values.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Fix>, D::Error> {
        Vec::<serde_json::Value>::deserialize(deserializer)?
            .into_iter()
            .map(|v| from_json(v).map_err(D::Error::custom))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Result<Fix, String> {
        from_json(serde_json::from_str(json).unwrap())
    }

    #[test]
    fn a_known_fix_round_trips_by_name() {
        let fix = Fix::ForceProgram {
            channel: 4,
            program: 52,
        };
        let json = to_json(&fix).to_string();
        assert_eq!(json, r#"{"channel":4,"fix":"force_program","program":52}"#);
        assert_eq!(read(&json), Ok(fix));
        assert_eq!(
            read(r#"{"fix":"mute_channel","channel":3}"#),
            Ok(Fix::MuteChannel { channel: 3 })
        );
    }

    #[test]
    fn a_recentered_bend_keeps_karaokemachines_name() {
        let fix = Fix::RecenterBend { channel: 2 };
        let json = to_json(&fix).to_string();
        assert_eq!(json, r#"{"channel":2,"fix":"recentre_bend"}"#);
        assert_eq!(read(&json), Ok(fix));
    }

    #[test]
    fn an_unknown_fix_keeps_every_argument() {
        let json = r#"{"fix":"swap_channels","from":3,"to":11}"#;
        let fix = read(json).unwrap();
        assert!(matches!(fix, Fix::Unknown(_)));
        assert_eq!(
            to_json(&fix),
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
    }

    #[test]
    fn a_bad_channel_or_program_is_refused() {
        assert!(read(r#"{"fix":"mute_channel","channel":16}"#).is_err());
        assert!(read(r#"{"fix":"force_program","channel":1,"program":128}"#).is_err());
    }
}
