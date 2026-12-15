//! The address the app listens on, and the one the home network reaches it at.

use std::net::{IpAddr, Ipv4Addr};

/// The port the app listens on, unless told another.
///
/// **PianoMachine's ports are 7370–7379, and never one of KaraokeMachine's** (8177–8182, and
/// x77–x81 in every hundred from 8200 up, which its checkouts take), so both apps run on one
/// computer and a Builder pointed at one can never reach the other. See `PianoMachine never uses
/// KaraokeMachine's ports` in `docs/decisions/repository.md`.
pub const DEFAULT_PORT: u16 = 7370;

/// Where the API lives, under the base URL.
pub const API_PATH: &str = "/api/v1";

/// Who the app listens to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Programs on this device only: the loopback address, as the Package Builder's ▶ needs.
    ThisDevice,
    /// The home network too: every address, a phone's or a television's way in, behind the code.
    HomeNetwork,
}

impl Reach {
    /// The address the listener binds.
    #[must_use]
    pub fn bind_address(self) -> Ipv4Addr {
        match self {
            Self::ThisDevice => Ipv4Addr::LOCALHOST,
            Self::HomeNetwork => Ipv4Addr::UNSPECIFIED,
        }
    }
}

/// The base URL of an app on this computer at `port`, as a client is given it.
#[must_use]
pub fn loopback_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

/// The page's address for a person to type or a camera to read: the machine's home network
/// address when it listens there and has one, else the loopback's.
#[must_use]
pub fn page_url(reach: Reach, port: u16) -> String {
    match reach {
        Reach::HomeNetwork => lan_address().map_or_else(
            || loopback_url(port),
            |ip| format!("http://{}", with_port(IpAddr::V4(ip), port)),
        ),
        Reach::ThisDevice => loopback_url(port),
    }
}

/// `ip:port`, the port left out when it is HTTP's own.
fn with_port(ip: IpAddr, port: u16) -> String {
    if port == 80 {
        ip.to_string()
    } else {
        format!("{ip}:{port}")
    }
}

/// The address a phone on the home network most likely reaches this machine at, if it has one.
#[must_use]
pub fn lan_address() -> Option<Ipv4Addr> {
    rank(&interfaces()).into_iter().next()
}

/// One IPv4 address of this machine, with what is known of its interface: copied from
/// KaraokeMachine's `km_api::connect::Candidate`, so the awkward configurations (a Hyper-V switch,
/// a VPN tunnel) can be tested without having them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The address.
    pub ip: Ipv4Addr,
    /// The interface's name, used to demote the obvious virtual adapters.
    pub interface: String,
    /// Whether it is point-to-point: a tunnel rather than a network.
    pub p2p: bool,
    /// Whether the interface is up.
    pub up: bool,
}

impl Candidate {
    /// A plain, up, non-tunnel interface.
    pub fn new(ip: Ipv4Addr, interface: impl Into<String>) -> Self {
        Self {
            ip,
            interface: interface.into(),
            p2p: false,
            up: true,
        }
    }
}

/// Pieces of an interface's name that mark it virtual, matched case aside: up, with a valid private
/// address, and never where the phone is. KaraokeMachine's list.
const VIRTUAL_MARKERS: &[&str] = &[
    "vethernet",
    "hyper-v",
    "virtualbox",
    "vmware",
    "vmnet",
    "docker",
    "wsl",
    "tailscale",
    "zerotier",
    "utun",
    "tun",
    "tap",
    "bridge",
    "loopback",
    "pseudo-interface",
];

/// Whether an interface's name looks like a virtual adapter's.
#[must_use]
pub fn looks_virtual(interface: &str) -> bool {
    let lowered = interface.to_ascii_lowercase();
    VIRTUAL_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
}

/// How good an address is on its number alone, lower better: a home router's 192.168 first, then
/// 10, then 172.16–31, where Docker and Hyper-V live, then anything else.
pub(crate) fn rank_of_address(ip: Ipv4Addr) -> u32 {
    match ip.octets() {
        [192, 168, _, _] => 0,
        [10, _, _, _] => 1,
        [172, second, _, _] if (16..=31).contains(&second) => 2,
        _ => 3,
    }
}

/// How good an address is to show, lower better: a tunnel or a virtual adapter loses to any real
/// interface, whatever its number.
fn rank_of(candidate: &Candidate) -> u32 {
    rank_of_address(candidate.ip)
        + if candidate.p2p { 100 } else { 0 }
        + if looks_virtual(&candidate.interface) {
            10
        } else {
            0
        }
}

/// The addresses best first, without those nothing else can reach: down, loopback, link-local
/// (DHCP failed) and unspecified. Ties go by address, so the order is the same every run.
#[must_use]
pub fn rank(candidates: &[Candidate]) -> Vec<Ipv4Addr> {
    let mut usable: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| c.up)
        .filter(|c| !c.ip.is_loopback() && !c.ip.is_link_local() && !c.ip.is_unspecified())
        .collect();
    usable.sort_by_key(|c| (rank_of(c), c.ip.octets()));
    usable.dedup_by_key(|c| c.ip);
    usable.into_iter().map(|c| c.ip).collect()
}

/// Every IPv4 address this machine holds; none when they cannot be listed, which to the person is
/// the same as no network.
#[must_use]
pub fn interfaces() -> Vec<Candidate> {
    let Ok(found) = if_addrs::get_if_addrs() else {
        return Vec::new();
    };
    found
        .into_iter()
        .filter_map(|interface| {
            let IpAddr::V4(ip) = interface.ip() else {
                return None;
            };
            Some(Candidate {
                ip,
                p2p: interface.is_p2p,
                up: interface.is_oper_up(),
                interface: interface.name,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_home_wifi_address_beats_a_virtual_adapters_and_a_tunnels() {
        let ranked = rank(&[
            Candidate::new(Ipv4Addr::new(172, 20, 0, 1), "vEthernet (WSL)"),
            Candidate::new(Ipv4Addr::new(10, 8, 0, 2), "tun0"),
            Candidate::new(Ipv4Addr::new(192, 168, 1, 40), "Wi-Fi"),
            Candidate {
                p2p: true,
                ..Candidate::new(Ipv4Addr::new(192, 168, 50, 1), "ppp0")
            },
        ]);
        assert_eq!(ranked[0], Ipv4Addr::new(192, 168, 1, 40));
        assert_eq!(
            *ranked.last().expect("some"),
            Ipv4Addr::new(192, 168, 50, 1)
        );
    }

    #[test]
    fn loopback_link_local_and_down_interfaces_are_never_shown() {
        let ranked = rank(&[
            Candidate::new(Ipv4Addr::LOCALHOST, "lo"),
            Candidate::new(Ipv4Addr::new(169, 254, 3, 4), "Ethernet"),
            Candidate {
                up: false,
                ..Candidate::new(Ipv4Addr::new(192, 168, 1, 2), "eth1")
            },
        ]);
        assert!(ranked.is_empty(), "{ranked:?}");
    }

    #[test]
    fn this_device_is_reached_at_the_loopback() {
        assert_eq!(page_url(Reach::ThisDevice, 7570), "http://127.0.0.1:7570");
        assert_eq!(Reach::ThisDevice.bind_address(), Ipv4Addr::LOCALHOST);
        assert_eq!(Reach::HomeNetwork.bind_address(), Ipv4Addr::UNSPECIFIED);
    }

    #[test]
    fn listing_this_machine_never_panics() {
        let _ = lan_address();
    }
}
