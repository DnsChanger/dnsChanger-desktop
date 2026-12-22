//! The network devices, read from `/sys/class/net` and the IPv4 routing table.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use dnsc_core::error::DnsError;
use dnsc_core::model::{Adapter, AdapterKind};

use super::io_error;

const HAS_GATEWAY: u32 = 0x2;

/// `sys` is `/sys/class/net` and `route` is `/proc/net/route`.
pub fn list(sys: &Path, route: &Path) -> Result<Vec<Adapter>, DnsError> {
    let gateways = default_routes(&fs::read_to_string(route).map_err(io_error)?);
    let mut adapters = Vec::new();

    for entry in fs::read_dir(sys).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();

        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        if name == "lo" {
            continue;
        }

        // Tunnels report "unknown" while they work.
        let state = fs::read_to_string(path.join("operstate")).unwrap_or_default();
        let metric = gateways.get(name).copied();

        adapters.push(Adapter {
            id: name.into(),
            name: name.into(),
            kind: kind_of(&path),
            up: matches!(state.trim(), "up" | "unknown"),
            has_gateway: metric.is_some(),
            metric: metric.unwrap_or(u32::MAX),
            ipv4: None,
        });
    }

    adapters.sort_by(|one, other| one.name.cmp(&other.name));

    Ok(adapters)
}

/// Only a device with hardware behind it counts; bridges and tunnels have none.
fn kind_of(path: &Path) -> AdapterKind {
    if !path.join("device").exists() {
        AdapterKind::Other
    } else if path.join("wireless").exists() || path.join("phy80211").exists() {
        AdapterKind::Wireless
    } else {
        AdapterKind::Wired
    }
}

/// The lowest metric of each device that has a default route.
fn default_routes(table: &str) -> HashMap<String, u32> {
    let mut routes = HashMap::new();

    for line in table.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();

        let [device, destination, _, flags, _, _, metric, ..] = fields[..] else {
            continue;
        };

        let flags = u32::from_str_radix(flags, 16).unwrap_or_default();

        if destination != "00000000" || flags & HAS_GATEWAY == 0 {
            continue;
        }

        let metric: u32 = metric.parse().unwrap_or(u32::MAX);
        let best = routes.entry(device.to_string()).or_insert(metric);
        *best = metric.min(*best);
    }

    routes
}
