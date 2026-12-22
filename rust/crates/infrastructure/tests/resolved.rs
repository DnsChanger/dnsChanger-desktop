mod common;

use std::fs;
use std::net::Ipv4Addr;

use common::{FakeTools, scratch};
use dnsc_infrastructure::linux::resolved::Resolved;

const ONE: [Ipv4Addr; 2] = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

const RESTART: &str = "systemctl restart systemd-resolved";

#[test]
fn the_drop_in_holds_the_dns_and_takes_every_domain() {
    let tools = FakeTools::default();
    let drop_in = scratch("resolved").join("resolved.conf.d/dnschanger.conf");
    let resolved = Resolved::new(&tools, drop_in.clone());

    resolved.set_dns(&ONE).unwrap();

    assert_eq!(
        fs::read_to_string(&drop_in).unwrap(),
        "[Resolve]\nDNS=1.1.1.1 1.0.0.1\nDomains=~.\n"
    );
    assert_eq!(resolved.static_dns().unwrap(), ONE);
    assert_eq!(tools.changes(), [RESTART]);
}

#[test]
fn reset_deletes_the_drop_in() {
    let tools = FakeTools::default();
    let drop_in = scratch("resolved").join("dnschanger.conf");
    let resolved = Resolved::new(&tools, drop_in.clone());
    resolved.set_dns(&ONE).unwrap();
    tools.calls.borrow_mut().clear();

    resolved.reset_dns().unwrap();

    assert!(!drop_in.exists());
    assert!(resolved.static_dns().unwrap().is_empty());
    assert_eq!(tools.changes(), [RESTART]);
}

#[test]
fn reset_without_a_drop_in_restarts_nothing() {
    let tools = FakeTools::default();
    let resolved = Resolved::new(&tools, scratch("resolved").join("dnschanger.conf"));

    resolved.reset_dns().unwrap();

    assert!(tools.calls.borrow().is_empty());
}
