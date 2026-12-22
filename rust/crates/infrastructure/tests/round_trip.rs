#![cfg(windows)]

use std::net::Ipv4Addr;

use dnsc_core::ports::DnsGateway;
use dnsc_infrastructure::windows::WindowsDnsGateway;

#[test]
#[ignore = "changes real DNS: CI runner or VM only"]
fn dns_round_trip() {
    let gateway = WindowsDnsGateway::new();
    let adapter = gateway
        .adapters()
        .unwrap()
        .into_iter()
        .find(|adapter| adapter.up && adapter.has_gateway)
        .unwrap();
    let before = gateway.static_dns(&adapter.id).unwrap();
    let wanted = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

    gateway.set_dns(&adapter.id, &wanted).unwrap();
    assert_eq!(gateway.static_dns(&adapter.id).unwrap(), wanted);

    gateway.reset_dns(&adapter.id).unwrap();
    assert!(gateway.static_dns(&adapter.id).unwrap().is_empty());

    if !before.is_empty() {
        gateway.set_dns(&adapter.id, &before).unwrap();
    }
}
