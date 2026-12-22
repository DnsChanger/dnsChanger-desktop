use dnsc_core::model::AdapterKind::{self, *};
use dnsc_core::network::{Interface, NetworkTarget, NoSuchAdapter, switch_plan};

fn interface(name: &str, kind: AdapterKind) -> Interface {
    Interface {
        name: name.into(),
        kind,
        enabled: true,
        connected: true,
        ipv4: None,
        mac: None,
    }
}

fn pc() -> Vec<Interface> {
    vec![
        interface("eth", Wired),
        interface("wifi", Wireless),
        interface("vpn", Other),
    ]
}

fn step(name: &str, enable: bool) -> (String, bool) {
    (name.into(), enable)
}

#[test]
fn the_target_is_enabled_before_the_other_is_disabled() {
    let plan = switch_plan(&pc(), NetworkTarget::Wifi).unwrap();

    assert_eq!(plan, [step("wifi", true), step("eth", false)]);
}

#[test]
fn both_enables_everything() {
    let plan = switch_plan(&pc(), NetworkTarget::Both).unwrap();

    assert_eq!(
        plan,
        [step("eth", true), step("wifi", true), step("vpn", true)]
    );
}

#[test]
fn a_missing_target_disables_nothing() {
    let wired_only = [interface("eth", Wired)];

    assert_eq!(
        switch_plan(&wired_only, NetworkTarget::Wifi),
        Err(NoSuchAdapter)
    );
}
