//! JSON helpers for [`Fix`], delegating to `sm-fixes`'s wire format.

use pm_song::Fix;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A fix as JSON.
pub fn to_json(fix: &Fix) -> serde_json::Value {
    serde_json::to_value(fix).expect("a fix always serializes")
}

/// A fix from JSON: a known one checked, anything else kept as [`Fix::Unknown`].
pub fn from_json(value: serde_json::Value) -> Result<Fix, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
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
