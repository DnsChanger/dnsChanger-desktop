mod common;

use std::fs;
use std::path::Path;

use common::scratch;
use dnsc_core::model::{Adapter, AdapterKind};
use dnsc_infrastructure::linux::adapters;

const HEADER: &str = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\n";

/// An entry of `/sys/class/net`, with the folders that exist only for some kinds.
fn device(sys: &Path, name: &str, state: &str, folders: &[&str]) {
    let path = sys.join(name);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("operstate"), format!("{state}\n")).unwrap();

    for folder in folders {
        fs::create_dir_all(path.join(folder)).unwrap();
    }
}

fn list(build: impl FnOnce(&Path), routes: &str) -> Vec<Adapter> {
    let root = scratch("adapters");
    let sys = root.join("net");
    fs::create_dir_all(&sys).unwrap();
    build(&sys);
    let route = root.join("route");
    fs::write(&route, format!("{HEADER}{routes}")).unwrap();

    adapters::list(&sys, &route).unwrap()
}

#[test]
fn only_hardware_is_wired_or_wireless() {
    let found = list(
        |sys| {
            device(sys, "lo", "unknown", &[]);
            device(sys, "enp3s0", "up", &["device"]);
            device(sys, "wlan0", "down", &["device", "wireless"]);
            device(sys, "docker0", "up", &["bridge"]);
            device(sys, "tun0", "unknown", &[]);
        },
        "",
    );
    let kinds: Vec<(&str, AdapterKind, bool)> = found
        .iter()
        .map(|adapter| (adapter.name.as_str(), adapter.kind, adapter.up))
        .collect();

    assert_eq!(
        kinds,
        [
            ("docker0", AdapterKind::Other, true),
            ("enp3s0", AdapterKind::Wired, true),
            ("tun0", AdapterKind::Other, true),
            ("wlan0", AdapterKind::Wireless, false),
        ]
    );
    assert!(found.iter().all(|adapter| adapter.id == adapter.name));
}

#[test]
fn gateway_and_metric_come_from_the_route_table() {
    let found = list(
        |sys| {
            device(sys, "enp3s0", "up", &["device"]);
            device(sys, "wlan0", "up", &["device", "wireless"]);
        },
        "wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\n\
         enp3s0\t0001A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\n",
    );

    assert_eq!((found[0].has_gateway, found[0].metric), (false, u32::MAX));
    assert_eq!((found[1].has_gateway, found[1].metric), (true, 600));
}
