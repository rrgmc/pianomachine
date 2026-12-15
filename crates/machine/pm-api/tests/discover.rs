//! An app announced and found again over the real network's multicast, in one process.
//!
//! Ignored by default: it needs mDNS, which a checkout declines (`PM_NO_MDNS` in
//! `.cargo/config.toml`) and a CI runner may not route. `task test-mdns` runs it.

use std::time::{Duration, Instant};

use pm_api::discover::{Advert, Announcement, Finder, mdns_declined, new_id};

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
    let mut finder = Finder::start(&new_id()).expect("looking");
    let mut own = Finder::start(&what.id).expect("looking as the app itself");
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
