//! Finding an app: by the discovery route a sweep asks, open to the network without the code, and
//! over the real network's multicast.
//!
//! The mDNS test is ignored by default: it needs multicast, which a checkout declines
//! (`PM_NO_MDNS` in `.cargo/config.toml`) and a CI runner may not route. `task test-mdns` runs it.

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pm_api::Controller;
use pm_api::discover::{Advert, Announcement, Finder, mdns_declined, new_id, sweep};
use pm_api::testing::{Peer, TestMachine};

#[test]
fn a_sweep_finds_an_app_from_the_home_network_without_its_code() {
    let machine = Arc::new(TestMachine::default());
    let peer = Peer::new([192, 168, 1, 23]);
    let server = pm_api::Server::start_seen_from(
        &peer,
        "482913",
        Arc::clone(&machine) as Arc<dyn Controller>,
        Arc::clone(&machine.live),
    )
    .expect("served");
    let seen = sweep::probe(Ipv4Addr::LOCALHOST, server.port()).expect("an app answers");
    assert_eq!(seen.id, "0123456789abcdef");
    assert_eq!(seen.name, "Test room");
    assert_eq!(seen.port, server.port());
    assert_eq!(sweep::probe(Ipv4Addr::LOCALHOST, 1), None, "nothing there");
}

#[test]
#[ignore = "needs multicast on this machine's network; task test-mdns"]
fn an_app_announced_is_found_and_never_its_own_finder() {
    assert!(!mdns_declined(), "run with PM_NO_MDNS=0");
    let what = Announcement {
        id: new_id(),
        name: "Trial room".into(),
        version: "0.0.0-test".into(),
        port: 7579,
    };
    let _advert = Advert::start(&what).expect("announced");
    let mut finder = Finder::start(&new_id(), 7579);
    let mut own = Finder::start(&what.id, 7579);
    let deadline = Instant::now() + Duration::from_secs(10);
    let found = loop {
        finder.poll();
        own.poll();
        if let Some(found) = finder.found().into_iter().find(|f| f.id == what.id) {
            break found;
        }
        assert!(Instant::now() < deadline, "not found in 10 s");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(found.name, "Trial room");
    assert_eq!(found.port, 7579);
    assert_eq!(found.version, "0.0.0-test");
    assert!(!found.host.is_loopback(), "{found:?}");
    assert!(
        !own.found().iter().any(|f| f.id == what.id),
        "an app never lists itself"
    );
}
