mod common;

use std::net::Ipv4Addr;

use common::{FakeTools, scratch};
use dnsc_core::error::DnsError;
use dnsc_infrastructure::linux::nmcli::NetworkManager;
use dnsc_infrastructure::linux::state::SavedProfiles;

const ONE: [Ipv4Addr; 2] = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

const DEVICE: &str = "nmcli -g GENERAL.STATE,GENERAL.CON-UUID device show eth0";

const HOME: &str =
    "nmcli -g ipv4.dns,ipv4.ignore-auto-dns,ipv6.ignore-auto-dns connection show uuid home";

const HOME_DEVICES: &str = "nmcli -g GENERAL.DEVICES connection show uuid home";

fn connected(tools: &FakeTools, profile: &str) {
    tools.answer(DEVICE, &format!("100 (connected)\n{profile}\n"));
}

fn manager(tools: &FakeTools) -> NetworkManager<&FakeTools> {
    NetworkManager::new(tools, SavedProfiles::new(scratch("nm").join("saved.json")))
}

fn restore(profile: &str, dns: &str, ignore: &str) -> String {
    format!(
        "nmcli connection modify uuid {profile} ipv4.dns {dns} \
         ipv4.ignore-auto-dns {ignore} ipv6.ignore-auto-dns {ignore}"
    )
}

#[test]
fn set_edits_the_profile_then_reapplies() {
    let tools = FakeTools::default();
    connected(&tools, "home");

    manager(&tools).set_dns("eth0", &ONE).unwrap();

    assert_eq!(
        tools.changes(),
        [
            restore("home", "1.1.1.1,1.0.0.1", "yes"),
            "nmcli device reapply eth0".into(),
        ]
    );
}

#[test]
fn a_second_set_keeps_the_first_saved_values() {
    let tools = FakeTools::default();
    let manager = manager(&tools);
    connected(&tools, "home");
    tools.answer(HOME, "9.9.9.9\nyes\nno\n");
    manager.set_dns("eth0", &ONE).unwrap();

    tools.answer(HOME, "1.1.1.1,1.0.0.1\nyes\nyes\n");
    manager.set_dns("eth0", &ONE).unwrap();
    tools.answer(HOME_DEVICES, "eth0\n");
    tools.calls.borrow_mut().clear();
    manager.reset_dns("eth0").unwrap();

    assert_eq!(
        tools.changes(),
        [
            "nmcli connection modify uuid home ipv4.dns 9.9.9.9 \
             ipv4.ignore-auto-dns yes ipv6.ignore-auto-dns no"
                .to_string(),
            "nmcli device reapply eth0".into(),
        ]
    );
}

#[test]
fn reset_without_saved_values_returns_to_automatic() {
    let tools = FakeTools::default();
    connected(&tools, "home");

    manager(&tools).reset_dns("eth0").unwrap();

    assert_eq!(
        tools.changes(),
        [
            restore("home", "", "no"),
            "nmcli device reapply eth0".into(),
        ]
    );
}

#[test]
fn reset_restores_a_network_left_behind() {
    let tools = FakeTools::default();
    let manager = manager(&tools);
    connected(&tools, "home");
    manager.set_dns("eth0", &ONE).unwrap();

    // The user has moved to another network, which was never changed.
    connected(&tools, "cafe");
    tools.calls.borrow_mut().clear();
    manager.reset_dns("eth0").unwrap();

    assert_eq!(tools.changes(), [restore("home", "", "no")]);
}

#[test]
fn a_deleted_profile_is_forgotten() {
    let tools = FakeTools::default();
    let manager = manager(&tools);
    connected(&tools, "home");
    manager.set_dns("eth0", &ONE).unwrap();
    tools.fail(HOME, DnsError::Os(10));
    tools.calls.borrow_mut().clear();

    manager.restore_all().unwrap();
    manager.restore_all().unwrap();

    assert!(tools.changes().is_empty());
}

#[test]
fn a_failed_restore_is_kept_for_next_time() {
    let tools = FakeTools::default();
    let manager = manager(&tools);
    connected(&tools, "home");
    manager.set_dns("eth0", &ONE).unwrap();
    tools.fail(&restore("home", "", "no"), DnsError::Os(1));

    assert_eq!(manager.restore_all(), Err(DnsError::Os(1)));

    tools.answer(&restore("home", "", "no"), "");
    tools.calls.borrow_mut().clear();
    manager.restore_all().unwrap();

    assert_eq!(tools.changes(), [restore("home", "", "no")]);
}

#[test]
fn only_a_profile_network_manager_owns_is_active() {
    let tools = FakeTools::default();
    let manager = manager(&tools);

    for (output, expected) in [
        ("100 (connected)\nhome\n", Some("home")),
        ("10 (unmanaged)\n\n", None),
        ("100 (connected (externally))\nx\n", None),
        ("30 (disconnected)\n\n", None),
    ] {
        tools.answer(DEVICE, output);

        assert_eq!(manager.active_profile("eth0").unwrap().as_deref(), expected);
    }
}

#[test]
fn static_dns_is_read_from_the_profile() {
    let tools = FakeTools::default();
    connected(&tools, "home");
    tools.answer(
        "nmcli -g ipv4.dns connection show uuid home",
        "1.1.1.1,1.0.0.1\n",
    );

    assert_eq!(manager(&tools).static_dns("eth0").unwrap(), ONE);
}

#[cfg(unix)]
#[test]
fn tools_run_with_a_cleared_environment() {
    use dnsc_infrastructure::linux::tool::{SystemTools, Tools};

    let output = SystemTools.run("env", &[]).unwrap();

    assert_eq!(output.trim(), "LC_ALL=C");
}
