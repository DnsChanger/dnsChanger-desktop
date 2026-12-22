use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::ports::{AppDataRepository, DnsGateway, Network};
use dnsc_core::service::{DnsService, Status};
use dnsc_infrastructure::mock::{MockSystem, Scenario, fresh_repository};

fn repository(tag: &str) -> impl AppDataRepository {
    fresh_repository(&std::env::temp_dir().join(format!("dnsc-mock-{tag}-{}", std::process::id())))
}

#[test]
fn connecting_and_disconnecting_work_like_a_real_computer() {
    let system = MockSystem::new(Scenario::Normal);
    let service = DnsService::new(system.clone(), repository("connect"));

    service.connect("SHECAN").unwrap();
    assert!(
        matches!(service.status().unwrap(), Status::Connected(server) if server.key == "SHECAN")
    );

    // Clones are the same computer.
    assert_eq!(system.static_dns("mock-ethernet").unwrap().len(), 2);

    service.disconnect().unwrap();
    assert_eq!(service.status().unwrap(), Status::Disconnected);
}

#[test]
fn a_disabled_adapter_has_no_connection() {
    let system = MockSystem::new(Scenario::Normal);

    system.set_enabled("Ethernet", false).unwrap();

    let ethernet = &system.adapters().unwrap()[0];
    assert!(!ethernet.up && !ethernet.has_gateway);
    assert!(!system.interfaces().unwrap()[0].enabled);
    assert_eq!(
        system.set_enabled("nothing", true),
        Err(DnsError::AdapterNotFound)
    );
}

#[test]
fn scenarios_stage_the_hard_cases() {
    let no_network = DnsService::new(MockSystem::new(Scenario::NoNetwork), repository("none"));
    assert!(no_network.connect("SHECAN").is_err());

    let denied = MockSystem::new(Scenario::AccessDenied);
    assert_eq!(
        denied.set_dns("mock-ethernet", &[Ipv4Addr::LOCALHOST]),
        Err(DnsError::AccessDenied)
    );
    assert_eq!(denied.flush(), Err(DnsError::AccessDenied));

    let vpn = MockSystem::new(Scenario::Vpn);
    assert_eq!(vpn.adapters().unwrap().len(), 3);
}

#[test]
fn scenario_names() {
    assert_eq!(Scenario::named("vpn"), Scenario::Vpn);
    assert_eq!(Scenario::named("no-network"), Scenario::NoNetwork);
    assert_eq!(Scenario::named("access-denied"), Scenario::AccessDenied);
    assert_eq!(Scenario::named(""), Scenario::Normal);
}
