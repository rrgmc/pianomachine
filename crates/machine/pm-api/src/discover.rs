//! Being found on the home network, and finding the apps there: mDNS (DNS-SD), as
//! KaraokeMachine's `km_api::discover`, cut to what the remote needs.
//!
//! An app listening on the home network announces itself ([`Advert`]): its id, its name and its
//! version, never its code, which stays on its screen. The song list's *Remote* looks for the
//! others while its form is open ([`Finder`]), so a person picks the app from a list instead of
//! reading its address off a QR code; the code is typed once and kept by the app's id.
//!
//! **Only while needed.** The finder opens its socket when the form opens and closes it with the
//! form, and the advert lives as long as the API listens on the home network: nothing multicasts
//! for an app that listens to no one.
//!
//! **Not on iOS**: raw multicast there needs an entitlement Apple grants only after review, and
//! without it the packets are dropped without a word. An iPhone or an iPad reads the QR code with
//! its camera, or the address is typed ([`platform::MULTICAST`]).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use crate::connect;

// What only iOS compiles is `discover/ios.rs`, and every other platform's `discover/other.rs`, so
// CI can tell the two apart from a path.
#[cfg(target_os = "ios")]
#[path = "discover/ios.rs"]
mod platform;
#[cfg(not(target_os = "ios"))]
#[path = "discover/other.rs"]
mod platform;

/// The DNS-SD service type the app announces itself as.
pub const SERVICE_TYPE: &str = "_pianomachine._tcp.local.";

/// The announcement's own version, so a later app can tell what it reads.
pub const PROTOCOL_VERSION: u32 = 1;

/// The environment variable that declines the multicast socket, as KaraokeMachine's `KM_NO_MDNS`:
/// any value but `0` declines. A checkout sets it for its runs and tests, whose builds would each
/// ask the system's firewall again (`.cargo/config.toml`).
pub const NO_MDNS_ENV_VAR: &str = "PM_NO_MDNS";

/// The longest name announced, in characters: a DNS label holds 63 bytes, and the id goes beside
/// the name in the instance's.
const NAME_CHARS: usize = 40;

/// What the variable's value means, apart from the process it is read from, so the rule is a test.
fn declined_by(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value != "0")
}

/// Whether this process opens no mDNS socket: told so by [`NO_MDNS_ENV_VAR`], or on a platform
/// that drops multicast. Read once and held.
#[must_use]
pub fn mdns_declined() -> bool {
    static DECLINED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DECLINED.get_or_init(|| {
        !platform::MULTICAST || declined_by(std::env::var_os(NO_MDNS_ENV_VAR).as_deref())
    })
}

/// The one place that opens an mDNS daemon, so the switch holds for every caller. `None` where
/// there is no mDNS: declined, or a network that would not open one, which are one state to the
/// person (nothing found).
fn daemon() -> Option<mdns_sd::ServiceDaemon> {
    if mdns_declined() {
        tracing::debug!("not opening an mDNS daemon");
        return None;
    }
    match mdns_sd::ServiceDaemon::new() {
        Ok(daemon) => {
            // The API listens on IPv4 only, so IPv6 would only announce addresses that refuse.
            let _ = daemon.disable_interface(mdns_sd::IfKind::IPv6);
            Some(daemon)
        }
        Err(error) => {
            tracing::info!(%error, "no mDNS on this network");
            None
        }
    }
}

/// A new id for this app: sixteen hex digits, made at the first start and kept, so a remote knows
/// the app again at another address.
#[must_use]
pub fn new_id() -> String {
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether `id` reads as one [`new_id`] makes.
#[must_use]
pub fn is_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// What an app says of itself on the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    /// Its id ([`new_id`]).
    pub id: String,
    /// What a list calls it: the device's name.
    pub name: String,
    /// The build's version.
    pub version: String,
    /// The port its API listens on.
    pub port: u16,
}

impl Announcement {
    /// The name, cut to what a record holds.
    fn short_name(&self) -> String {
        let name: String = self.name.trim().chars().take(NAME_CHARS).collect();
        if name.is_empty() {
            "PianoMachine".to_owned()
        } else {
            name
        }
    }

    /// The instance's name: the device's, with the id's start, so two devices of one model are
    /// two instances.
    fn instance(&self) -> String {
        format!(
            "{} ({})",
            self.short_name(),
            self.id.get(..6).unwrap_or(&self.id)
        )
    }

    /// The TXT records: the protocol's version, the id, the name and the build's version.
    fn records(&self) -> [(&'static str, String); 4] {
        [
            ("v", PROTOCOL_VERSION.to_string()),
            ("id", self.id.clone()),
            ("name", self.short_name()),
            ("version", self.version.clone()),
        ]
    }
}

/// The app announced on the network, withdrawn when dropped.
pub struct Advert {
    daemon: mdns_sd::ServiceDaemon,
    fullname: String,
}

impl std::fmt::Debug for Advert {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Advert")
            .field("fullname", &self.fullname)
            .finish_non_exhaustive()
    }
}

impl Advert {
    /// Announces `what`; `None` where there is no mDNS, which leaves the QR code and the address
    /// typed. The addresses are the machine's own, followed as they change (a new lease, another
    /// network), each sent on its own interface.
    #[must_use]
    pub fn start(what: &Announcement) -> Option<Self> {
        let daemon = daemon()?;
        let host = format!("pm-{}.local.", what.id);
        let records = what.records();
        let info = match mdns_sd::ServiceInfo::new(
            SERVICE_TYPE,
            &what.instance(),
            &host,
            "",
            what.port,
            &records[..],
        ) {
            Ok(info) => info.enable_addr_auto(),
            Err(error) => {
                tracing::warn!(%error, "cannot describe the app for mDNS");
                let _ = daemon.shutdown();
                return None;
            }
        };
        let fullname = info.get_fullname().to_owned();
        if let Err(error) = daemon.register(info) {
            tracing::warn!(%error, "cannot announce the app over mDNS");
            let _ = daemon.shutdown();
            return None;
        }
        tracing::info!(service = %fullname, "announced on the home network");
        Some(Self { daemon, fullname })
    }
}

impl Drop for Advert {
    fn drop(&mut self) {
        // Not waited on: a goodbye is best effort, and a stop never waits on the network.
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}

/// An app seen on the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sighting {
    /// Its id, which outlives a new address.
    pub id: String,
    /// What it calls itself.
    pub name: String,
    /// Its build's version.
    pub version: String,
    /// The address to reach it at.
    pub host: Ipv4Addr,
    /// The port its API listens on.
    pub port: u16,
}

impl Sighting {
    /// The sighting an answer makes, with `mine` this machine's addresses to choose its address
    /// by; `None` for an answer with no id or no address.
    fn from_resolved(info: &mdns_sd::ResolvedService, mine: &[Ipv4Addr]) -> Option<Self> {
        let id = info.get_property_val_str("id").filter(|id| is_id(id))?;
        let addresses: Vec<Ipv4Addr> = info.get_addresses_v4().into_iter().collect();
        let host = best_address(&addresses, mine)?;
        let name = info
            .get_property_val_str("name")
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or("PianoMachine");
        Some(Self {
            id: id.to_owned(),
            name: name.chars().take(NAME_CHARS).collect(),
            version: info
                .get_property_val_str("version")
                .unwrap_or_default()
                .to_owned(),
            host,
            port: info.get_port(),
        })
    }
}

/// The address to reach an app at, of those it announced: one on a network this machine is on
/// first (the same first three numbers as one of `mine`), then as a home router's numbers rank
/// ([`connect`]'s ranking), ties by the numbers, so two looks agree. Never the loopback, a
/// link-local or the unspecified.
#[must_use]
pub fn best_address(addresses: &[Ipv4Addr], mine: &[Ipv4Addr]) -> Option<Ipv4Addr> {
    let near = |ip: &Ipv4Addr| {
        mine.iter()
            .any(|m| m.octets()[..3] == ip.octets()[..3] && m != ip)
    };
    addresses
        .iter()
        .filter(|ip| !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified())
        .min_by_key(|ip| (!near(ip), connect::rank_of_address(**ip), ip.octets()))
        .copied()
}

/// Looks for the apps on the network, while held: [`Finder::poll`] takes what was heard since,
/// [`Finder::found`] lists them.
pub struct Finder {
    daemon: mdns_sd::ServiceDaemon,
    heard: mdns_sd::Receiver<mdns_sd::ServiceEvent>,
    own: String,
    mine: Vec<Ipv4Addr>,
    seen: BTreeMap<String, Sighting>,
}

impl std::fmt::Debug for Finder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Finder")
            .field("seen", &self.seen)
            .finish_non_exhaustive()
    }
}

impl Finder {
    /// Starts looking, leaving out the app whose id is `own` (this one, announcing itself);
    /// `None` where there is no mDNS.
    #[must_use]
    pub fn start(own: &str) -> Option<Self> {
        let daemon = daemon()?;
        let heard = match daemon.browse(SERVICE_TYPE) {
            Ok(heard) => heard,
            Err(error) => {
                tracing::info!(%error, "cannot look for apps over mDNS");
                let _ = daemon.shutdown();
                return None;
            }
        };
        let mine = connect::interfaces().into_iter().map(|c| c.ip).collect();
        Some(Self {
            daemon,
            heard,
            own: own.to_owned(),
            mine,
            seen: BTreeMap::new(),
        })
    }

    /// Takes what was heard since the last call, without waiting; whether the apps found changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.heard.try_recv() {
            match event {
                mdns_sd::ServiceEvent::ServiceResolved(info) => {
                    let Some(seen) = Sighting::from_resolved(&info, &self.mine) else {
                        continue;
                    };
                    if seen.id == self.own {
                        continue;
                    }
                    if self.seen.get(info.get_fullname()) != Some(&seen) {
                        tracing::info!(name = %seen.name, host = %seen.host, port = seen.port, "found an app");
                        self.seen.insert(info.get_fullname().to_owned(), seen);
                        changed = true;
                    }
                }
                mdns_sd::ServiceEvent::ServiceRemoved(_, fullname) => {
                    changed |= self.seen.remove(&fullname).is_some();
                }
                _ => {}
            }
        }
        changed
    }

    /// The apps found, by name, one for each id.
    #[must_use]
    pub fn found(&self) -> Vec<Sighting> {
        let mut found: Vec<Sighting> = self.seen.values().cloned().collect();
        found.sort_by(|a, b| {
            (a.name.to_lowercase(), a.host.octets(), &a.id).cmp(&(
                b.name.to_lowercase(),
                b.host.octets(),
                &b.id,
            ))
        });
        found.dedup_by(|a, b| a.id == b.id);
        found
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn the_variable_declines_unless_it_is_zero() {
        assert!(!declined_by(None));
        assert!(declined_by(Some(OsStr::new("1"))));
        assert!(declined_by(Some(OsStr::new(""))));
        assert!(!declined_by(Some(OsStr::new("0"))));
    }

    #[test]
    fn an_id_is_sixteen_hex_digits() {
        let id = new_id();
        assert!(is_id(&id), "{id}");
        assert_ne!(id, new_id());
        assert!(!is_id("12345"));
        assert!(!is_id("zzzzzzzzzzzzzzzz"));
    }

    #[test]
    fn the_announcement_names_the_device_and_never_the_code() {
        let what = Announcement {
            id: "0123456789abcdef".into(),
            name: "  Google TV Streamer ".into(),
            version: "1.24.0".into(),
            port: 7370,
        };
        assert_eq!(what.instance(), "Google TV Streamer (012345)");
        let records = what.records();
        assert!(records.contains(&("name", "Google TV Streamer".into())));
        assert!(records.contains(&("id", "0123456789abcdef".into())));
        assert_eq!(records.len(), 4, "the code is never announced");
        let nameless = Announcement {
            name: String::new(),
            ..what
        };
        assert_eq!(nameless.short_name(), "PianoMachine");
    }

    #[test]
    fn the_address_on_this_machines_network_wins() {
        let ip = Ipv4Addr::new;
        let mine = [ip(10, 0, 0, 7)];
        assert_eq!(
            best_address(&[ip(192, 168, 1, 5), ip(10, 0, 0, 9)], &mine),
            Some(ip(10, 0, 0, 9)),
            "the network this machine is on, over a home router's numbers"
        );
        assert_eq!(
            best_address(&[ip(172, 20, 0, 1), ip(192, 168, 1, 5)], &[]),
            Some(ip(192, 168, 1, 5)),
            "else a home router's numbers first"
        );
        assert_eq!(
            best_address(&[Ipv4Addr::LOCALHOST, ip(169, 254, 1, 1)], &[]),
            None
        );
    }
}
