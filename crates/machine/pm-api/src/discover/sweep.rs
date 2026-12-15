//! The sweep: asking every address of this machine's network for `/api/v1/discover`, at the
//! API's own port, for the apps mDNS does not find. An app on an iPad or an iPhone announces
//! nothing (iOS drops multicast), and a network may block multicast altogether; a plain HTTP
//! request reaches either. KaraokeMachine's remote's `Sweep`, on threads rather than `tokio`,
//! since its caller is a frame that never waits.
//!
//! **Only this machine's own networks, nearest first, a /22 at most**: a home network is a /24,
//! an app is usually a handful of addresses away, and a wider one (a carrier's, a VPN's all-zero
//! mask) is not walked. **A few at a time**: a burst of connects looks like a port scan to an
//! access point, and each is a socket held until its timeout. **An answer is an app only when it
//! says so**: `app` is `pianomachine` and `id` an id, so a router's page on the same port is not
//! taken for one.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::{APP_SERVICE, NAME_CHARS, Service, Sighting, is_id};
use crate::connect::{self, API_PATH};
use crate::dto::DiscoveryDto;

/// The most hosts a network may have to be walked: a /22.
pub const MAX_HOSTS: u32 = 1022;

/// How many probes are on their way at once.
const IN_FLIGHT: usize = 32;

/// How long a probe waits for a connection: a live host on a home network answers in a few
/// milliseconds, and an empty address is silence.
const CONNECT: Duration = Duration::from_millis(300);

/// How long a probe waits for the answer, once connected.
const ANSWER: Duration = Duration::from_millis(800);

/// How long a sweep takes at most: a /22 at [`IN_FLIGHT`] a time, with room.
pub const BUDGET: Duration = Duration::from_secs(10);

/// The most of an answer read: a discovery answer is a hundred bytes or so.
const ANSWER_MOST: u64 = 16 * 1024;

/// One of this machine's IPv4 networks, as much as a sweep needs to judge it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Net {
    /// This machine's address on it.
    pub ip: Ipv4Addr,
    /// The prefix's length.
    pub prefix: u8,
    /// The interface's name, which says whether it is a virtual adapter.
    pub interface: String,
    /// Whether the interface is up.
    pub up: bool,
    /// Whether it is point-to-point: a tunnel, with no one else on it.
    pub p2p: bool,
}

/// This machine's IPv4 networks; none when they cannot be listed.
#[must_use]
pub fn nets() -> Vec<Net> {
    let Ok(found) = if_addrs::get_if_addrs() else {
        return Vec::new();
    };
    found
        .into_iter()
        .filter_map(|interface| {
            let if_addrs::IfAddr::V4(v4) = &interface.addr else {
                return None;
            };
            Some(Net {
                ip: v4.ip,
                prefix: v4.prefixlen,
                up: interface.is_oper_up(),
                p2p: interface.is_p2p,
                interface: interface.name,
            })
        })
        .collect()
}

/// How many hosts a network of `prefix` holds, when it is one to walk: none for a /31 or a /32
/// (no one else), an all-zero mask or one wider than [`MAX_HOSTS`].
#[must_use]
pub fn hosts(prefix: u8) -> Option<u32> {
    if prefix == 0 || prefix >= 31 {
        return None;
    }
    let hosts = (1_u32 << (32 - prefix)) - 2;
    (hosts <= MAX_HOSTS).then_some(hosts)
}

/// The networks to walk, best first, at most two: up, not a tunnel, a loopback, a link-local
/// address or a virtual adapter (a Hyper-V switch, WSL, Docker), and not too wide. Ordered as the
/// address card's (a home router's numbers first).
#[must_use]
pub fn networks(nets: &[Net]) -> Vec<Net> {
    let mut usable: Vec<Net> = nets
        .iter()
        .filter(|n| n.up && !n.p2p)
        .filter(|n| !n.ip.is_loopback() && !n.ip.is_link_local() && !n.ip.is_unspecified())
        .filter(|n| !connect::looks_virtual(&n.interface))
        .filter(|n| hosts(n.prefix).is_some())
        .cloned()
        .collect();
    usable.sort_by_key(|n| (connect::rank_of_address(n.ip), n.ip.octets()));
    usable.dedup_by_key(|n| (u32::from(n.ip) >> (32 - n.prefix), n.prefix));
    usable.truncate(2);
    usable
}

/// The addresses of `ip`'s network of `prefix` to ask, nearest first, alternating up and down;
/// never the network's own address, its broadcast or `ip` itself. Empty for a network not walked.
#[must_use]
pub fn order(ip: Ipv4Addr, prefix: u8) -> Vec<Ipv4Addr> {
    let Some(hosts) = hosts(prefix) else {
        return Vec::new();
    };
    let mine = u32::from(ip);
    let mask = u32::MAX << (32 - prefix);
    let (network, broadcast) = (mine & mask, (mine & mask) | !mask);
    let mut out = Vec::with_capacity(hosts as usize);
    for step in 1.. {
        // Checked: the first or last usable address must not wrap.
        let up = mine.checked_add(step).filter(|n| *n < broadcast);
        let down = mine.checked_sub(step).filter(|n| *n > network);
        if up.is_none() && down.is_none() {
            break;
        }
        out.extend(up.map(Ipv4Addr::from));
        out.extend(down.map(Ipv4Addr::from));
    }
    out
}

/// What an HTTP answer says, when it is a PianoMachine's discovery answer.
#[cfg(test)]
fn read_answer(answer: &[u8], host: Ipv4Addr, port: u16) -> Option<Sighting> {
    read_answer_for(&APP_SERVICE, answer, host, port)
}

/// What an HTTP answer says, when it is `service`'s discovery answer.
fn read_answer_for(
    service: &Service,
    answer: &[u8],
    host: Ipv4Addr,
    port: u16,
) -> Option<Sighting> {
    let text = std::str::from_utf8(answer).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    let status = head.lines().next()?;
    if status.split_whitespace().nth(1) != Some("200") {
        return None;
    }
    let found: DiscoveryDto = serde_json::from_str(body.trim()).ok()?;
    if found.app != service.app || !is_id(&found.id) {
        return None;
    }
    let name = found.name.trim();
    Some(Sighting {
        id: found.id,
        name: if name.is_empty() {
            service.fallback_name.to_owned()
        } else {
            name.chars().take(NAME_CHARS).collect()
        },
        version: found.version,
        host,
        port,
        auth: found.auth == Some(true),
    })
}

/// Asks `host` at `port` what it is: the app found there, or `None` for an address with nothing
/// at it, something else, or an answer too slow.
#[must_use]
pub fn probe(host: Ipv4Addr, port: u16) -> Option<Sighting> {
    probe_for(&APP_SERVICE, host, port)
}

/// Asks `host` at `port` what it is, as [`probe`], taking only an answer from `service`.
#[must_use]
pub fn probe_for(service: &Service, host: Ipv4Addr, port: u16) -> Option<Sighting> {
    let at = SocketAddr::new(IpAddr::V4(host), port);
    let mut stream = TcpStream::connect_timeout(&at, CONNECT).ok()?;
    stream.set_read_timeout(Some(ANSWER)).ok()?;
    stream.set_write_timeout(Some(ANSWER)).ok()?;
    let ask = format!(
        "GET {API_PATH}/discover HTTP/1.1\r\nHost: {host}:{port}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(ask.as_bytes()).ok()?;
    let mut answer = Vec::new();
    // An answer cut short by the timeout is read as far as it came; a whole one ends the stream.
    let _ = stream.take(ANSWER_MOST).read_to_end(&mut answer);
    read_answer_for(service, &answer, host, port)
}

/// The addresses to ask on `walked`, this machine's networks to walk: each network's own address
/// first (another app on this computer), then the network's others, nearest first.
#[must_use]
pub fn targets(walked: &[Net]) -> Vec<Ipv4Addr> {
    let mut targets: Vec<Ipv4Addr> = walked.iter().map(|n| n.ip).collect();
    for net in walked {
        for ip in order(net.ip, net.prefix) {
            if !targets.contains(&ip) {
                targets.push(ip);
            }
        }
    }
    targets
}

/// Walks this machine's networks on threads of their own, sending each app found to `found`,
/// leaving out the one whose id is `own` (this app, which answers on this machine's address),
/// until done, [`BUDGET`] has passed or `stop` is set.
pub fn start(port: u16, own: String, found: Sender<Sighting>, stop: Arc<AtomicBool>) {
    start_for(APP_SERVICE, port, own, found, stop);
}

/// Walks this machine's networks for `service`, as [`start`] does for the app.
pub fn start_for(
    service: Service,
    port: u16,
    own: String,
    found: Sender<Sighting>,
    stop: Arc<AtomicBool>,
) {
    let targets = targets(&networks(&nets()));
    if targets.is_empty() {
        return;
    }
    tracing::debug!(addresses = targets.len(), "sweeping the home network");
    let deadline = Instant::now() + BUDGET;
    let queue = Arc::new(Mutex::new(VecDeque::from(targets)));
    for _ in 0..IN_FLIGHT {
        let (queue, found, stop, own) = (
            Arc::clone(&queue),
            found.clone(),
            Arc::clone(&stop),
            own.clone(),
        );
        let spawned = std::thread::Builder::new()
            .name("pm-sweep".into())
            .spawn(move || {
                while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                    let Some(next) = queue.lock().ok().and_then(|mut q| q.pop_front()) else {
                        return;
                    };
                    if let Some(seen) = probe_for(&service, next, port)
                        && seen.id != own
                        && found.send(seen).is_err()
                    {
                        return;
                    }
                }
            });
        if spawned.is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(ip: [u8; 4], prefix: u8, interface: &str) -> Net {
        Net {
            ip: Ipv4Addr::from(ip),
            prefix,
            interface: interface.into(),
            up: true,
            p2p: false,
        }
    }

    #[test]
    fn a_home_network_is_walked_nearest_first() {
        let walk = order(Ipv4Addr::new(192, 168, 1, 10), 24);
        assert_eq!(walk.len(), 253, "a /24, less this machine");
        assert_eq!(
            walk[..4],
            [
                Ipv4Addr::new(192, 168, 1, 11),
                Ipv4Addr::new(192, 168, 1, 9),
                Ipv4Addr::new(192, 168, 1, 12),
                Ipv4Addr::new(192, 168, 1, 8),
            ]
        );
        assert!(!walk.contains(&Ipv4Addr::new(192, 168, 1, 0)));
        assert!(!walk.contains(&Ipv4Addr::new(192, 168, 1, 255)));
        let first = order(Ipv4Addr::new(10, 0, 0, 1), 24);
        assert_eq!(first[0], Ipv4Addr::new(10, 0, 0, 2), "no wrapping below");
        assert_eq!(first.len(), 253);
    }

    #[test]
    fn this_machine_is_asked_first_and_once() {
        let walked = [net([192, 168, 1, 10], 24, "Wi-Fi")];
        let asked = targets(&walked);
        assert_eq!(asked[0], Ipv4Addr::new(192, 168, 1, 10));
        assert_eq!(asked[1], Ipv4Addr::new(192, 168, 1, 11));
        assert_eq!(asked.len(), 254);
    }

    #[test]
    fn a_network_too_wide_or_alone_is_not_walked() {
        assert_eq!(hosts(22), Some(1022));
        assert_eq!(hosts(21), None, "a /21 is too wide");
        assert_eq!(hosts(0), None, "an all-zero mask");
        assert_eq!(hosts(31), None);
        assert!(order(Ipv4Addr::new(10, 1, 2, 3), 16).is_empty());
    }

    #[test]
    fn the_home_network_is_walked_and_never_a_virtual_one() {
        let walked = networks(&[
            net([172, 24, 96, 1], 20, "vEthernet (WSL)"),
            net([10, 8, 0, 2], 24, "tun0"),
            net([192, 168, 68, 52], 22, "Wi-Fi"),
            Net {
                up: false,
                ..net([192, 168, 5, 2], 24, "Ethernet 2")
            },
            net([127, 0, 0, 1], 8, "Loopback"),
        ]);
        let ips: Vec<Ipv4Addr> = walked.iter().map(|n| n.ip).collect();
        assert_eq!(ips, vec![Ipv4Addr::new(192, 168, 68, 52)]);
    }

    #[test]
    fn only_a_pianomachines_answer_is_an_app() {
        let host = Ipv4Addr::new(192, 168, 1, 5);
        let ok = b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n{\"v\":1,\"app\":\"pianomachine\",\"id\":\"0123456789abcdef\",\"name\":\"Living room\",\"version\":\"1.24.0\"}";
        let seen = read_answer(ok, host, 7370).expect("an app");
        assert_eq!(seen.name, "Living room");
        assert_eq!((seen.host, seen.port), (host, 7370));
        let other = b"HTTP/1.1 200 OK\r\n\r\n{\"v\":1,\"app\":\"router\",\"id\":\"0123456789abcdef\",\"name\":\"x\",\"version\":\"1\"}";
        assert_eq!(read_answer(other, host, 7370), None);
        let refused = b"HTTP/1.1 401 Unauthorized\r\n\r\n{}";
        assert_eq!(read_answer(refused, host, 7370), None);
        assert_eq!(read_answer(b"garbage", host, 7370), None);
    }

    #[test]
    fn a_library_is_never_an_app_and_an_app_never_a_library() {
        use crate::discover::LIBRARY_SERVICE;
        let host = Ipv4Addr::new(192, 168, 1, 5);
        let library = b"HTTP/1.1 200 OK\r\n\r\n{\"v\":1,\"app\":\"pm-library\",\"id\":\"0123456789abcdef\",\"name\":\"\",\"version\":\"1.26.0\",\"auth\":true}";
        assert_eq!(read_answer(library, host, 7372), None, "not an app");
        let seen = read_answer_for(&LIBRARY_SERVICE, library, host, 7372).expect("a library");
        assert_eq!(
            seen.name, "Song library",
            "the library's name for a nameless one"
        );
        let app = b"HTTP/1.1 200 OK\r\n\r\n{\"v\":1,\"app\":\"pianomachine\",\"id\":\"0123456789abcdef\",\"name\":\"x\",\"version\":\"1\"}";
        assert_eq!(read_answer_for(&LIBRARY_SERVICE, app, host, 7372), None);
    }
}
