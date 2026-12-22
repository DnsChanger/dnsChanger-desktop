mod common;

use std::fs;
use std::net::Ipv4Addr;
use std::path::PathBuf;

use common::{FakeTools, scratch};
use dnsc_core::error::DnsError;
use dnsc_core::ports::DnsGateway;
use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};

const ONE: [Ipv4Addr; 2] = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

fn paths() -> Paths {
    let root = scratch("gateway");

    Paths {
        sys: root.join("net"),
        route: root.join("route"),
        drop_in: root.join("dnschanger.conf"),
        resolv_conf: root.join("resolv.conf"),
        state: root.join("profiles.json"),
    }
}

fn network_manager(tools: &FakeTools, state: &str) {
    tools.answer("nmcli -g RUNNING general", "running\n");
    tools.answer(
        "nmcli -g GENERAL.STATE,GENERAL.CON-UUID device show eth0",
        state,
    );
}

fn resolved(tools: &FakeTools, seen: &str) {
    tools.answer("systemctl is-active systemd-resolved", "active\n");
    tools.answer("resolvectl dns", seen);
}

fn set(tools: &FakeTools, paths: Paths) -> Result<(), DnsError> {
    LinuxDnsGateway::new(tools, paths).set_dns("eth0", &ONE)
}

#[test]
fn network_manager_is_preferred() {
    let tools = FakeTools::default();
    network_manager(&tools, "100 (connected)\nhome\n");
    resolved(&tools, "Global:\nLink 2 (eth0): 1.1.1.1 1.0.0.1\n");
    let paths = paths();
    let drop_in = paths.drop_in.clone();

    set(&tools, paths).unwrap();

    assert!(
        tools
            .changes()
            .contains(&"nmcli device reapply eth0".into())
    );
    assert!(!drop_in.exists());
}

#[test]
fn resolved_is_used_when_network_manager_does_not_manage_the_device() {
    let tools = FakeTools::default();
    network_manager(&tools, "10 (unmanaged)\n\n");
    resolved(&tools, "Global: 1.1.1.1 1.0.0.1\nLink 2 (eth0):\n");
    let paths = paths();
    let drop_in = paths.drop_in.clone();

    set(&tools, paths).unwrap();

    assert!(drop_in.exists());
    assert_eq!(tools.changes(), ["systemctl restart systemd-resolved"]);
}

#[test]
fn neither_is_unsupported_and_writes_nothing() {
    let tools = FakeTools::default();
    let paths = paths();
    let drop_in = paths.drop_in.clone();

    assert_eq!(set(&tools, paths), Err(DnsError::Unsupported));
    assert!(!drop_in.exists());
    assert!(tools.changes().is_empty());
}

#[test]
fn a_change_the_resolver_ignores_is_undone() {
    let tools = FakeTools::default();
    network_manager(&tools, "100 (connected)\nhome\n");
    resolved(&tools, "Link 2 (eth0): 11.1.1.11 192.168.1.1\n");
    tools.answer(
        "nmcli -g GENERAL.DEVICES connection show uuid home",
        "eth0\n",
    );

    assert_eq!(set(&tools, paths()), Err(DnsError::NotApplied));

    assert_eq!(tools.changes().last().unwrap(), "nmcli device reapply eth0");
    assert_eq!(
        tools
            .changes()
            .iter()
            .filter(|call| call.contains(" modify "))
            .count(),
        2,
        "one to set, one to restore"
    );
}

#[test]
fn without_resolved_the_check_reads_resolv_conf() {
    let cases: [(&str, Result<(), DnsError>); 3] = [
        ("nameserver 1.1.1.1\n", Ok(())),
        ("nameserver 192.168.1.1\n", Err(DnsError::NotApplied)),
        // A local resolver in front: what it forwards to cannot be seen.
        ("nameserver 127.0.0.1\n", Ok(())),
    ];

    for (content, expected) in cases {
        let tools = FakeTools::default();
        network_manager(&tools, "100 (connected)\nhome\n");
        let paths = paths();
        fs::write(&paths.resolv_conf, content).unwrap();

        assert_eq!(set(&tools, paths), expected, "{content}");
    }
}

#[test]
fn flush_without_a_cache_succeeds() {
    let tools = FakeTools::default();
    tools.fail("nscd -i hosts", DnsError::Unsupported);

    assert_eq!(LinuxDnsGateway::new(&tools, paths()).flush(), Ok(()));
}

#[test]
fn a_system_without_a_backend_reads_as_disconnected() {
    let tools = FakeTools::default();
    let gateway = LinuxDnsGateway::new(&tools, paths());

    assert_eq!(gateway.static_dns("eth0"), Ok(Vec::new()));
    assert_eq!(gateway.reset_dns("eth0"), Ok(()));
}

#[test]
fn the_system_paths() {
    let paths = Paths::default();

    assert_eq!(
        paths.state,
        PathBuf::from("/var/lib/dnschanger/profiles.json")
    );
    assert_eq!(
        paths.drop_in,
        PathBuf::from("/etc/systemd/resolved.conf.d/dnschanger.conf")
    );
}
