#![cfg(target_os = "linux")]

use std::net::Ipv4Addr;

use dnsc_core::ports::DnsGateway;
use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};
use dnsc_infrastructure::linux::tool::SystemTools;

/// `dnsc0` is a NetworkManager dummy connection and `dnsc1` a link only resolved sees.
fn round_trip(device: &str) {
    let gateway = LinuxDnsGateway::new(SystemTools, Paths::default());
    let wanted = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

    assert!(gateway.adapters().unwrap().iter().any(|a| a.id == device));

    gateway.set_dns(device, &wanted).unwrap();
    assert_eq!(gateway.static_dns(device).unwrap(), wanted);

    gateway.flush().unwrap();

    gateway.reset_dns(device).unwrap();
    assert!(gateway.static_dns(device).unwrap().is_empty());
}

#[test]
#[ignore = "changes real DNS: CI runner or VM only"]
fn network_manager_round_trip() {
    round_trip("dnsc0");
}

#[test]
#[ignore = "changes real DNS: CI runner or VM only"]
fn resolved_round_trip() {
    round_trip("dnsc1");
}
