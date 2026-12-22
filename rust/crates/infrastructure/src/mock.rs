//! A computer that exists only in memory, for trying the app without changing this one.

use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use dnsc_core::error::DnsError;
use dnsc_core::model::{Adapter, AdapterKind};
use dnsc_core::network::Interface;
use dnsc_core::ports::{DnsGateway, Network};

use crate::JsonAppDataRepository;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Normal,
    /// A VPN adapter with its own gateway, preferred by Windows.
    Vpn,
    NoNetwork,
    /// Every change is refused, as without the service and without elevation.
    AccessDenied,
}

impl Scenario {
    pub fn named(name: &str) -> Self {
        match name {
            "vpn" => Self::Vpn,
            "no-network" => Self::NoNetwork,
            "access-denied" => Self::AccessDenied,
            _ => Self::Normal,
        }
    }
}

struct Device {
    name: &'static str,
    kind: AdapterKind,
    enabled: bool,
    plugged: bool,
    metric: u32,
    address: Ipv4Addr,
    dns: Vec<Ipv4Addr>,
}

impl Device {
    fn id(&self) -> String {
        format!("mock-{}", self.name.to_lowercase())
    }

    fn up(&self) -> bool {
        self.enabled && self.plugged
    }
}

#[derive(Clone)]
pub struct MockSystem {
    devices: Arc<Mutex<Vec<Device>>>,
    scenario: Scenario,
}

impl MockSystem {
    pub fn new(scenario: Scenario) -> Self {
        let online = scenario != Scenario::NoNetwork;
        let device = |name, kind, plugged, metric, last| Device {
            name,
            kind,
            enabled: true,
            plugged,
            metric,
            address: Ipv4Addr::new(192, 168, 1, last),
            dns: Vec::new(),
        };

        let mut devices = vec![
            device("Ethernet", AdapterKind::Wired, online, 25, 10),
            device("Wi-Fi", AdapterKind::Wireless, false, 35, 11),
        ];

        if scenario == Scenario::Vpn {
            devices.push(device("VPN", AdapterKind::Other, true, 1, 12));
        }

        Self {
            devices: Arc::new(Mutex::new(devices)),
            scenario,
        }
    }

    fn devices(&self) -> MutexGuard<'_, Vec<Device>> {
        self.devices.lock().unwrap_or_else(|held| held.into_inner())
    }

    fn allowed(&self) -> Result<(), DnsError> {
        if self.scenario == Scenario::AccessDenied {
            Err(DnsError::AccessDenied)
        } else {
            Ok(())
        }
    }

    fn change_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        self.allowed()?;

        let mut devices = self.devices();
        let device = devices
            .iter_mut()
            .find(|device| device.id() == id)
            .ok_or(DnsError::AdapterNotFound)?;
        device.dns = servers.to_vec();

        Ok(())
    }
}

impl DnsGateway for MockSystem {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        Ok(self
            .devices()
            .iter()
            .map(|device| Adapter {
                id: device.id(),
                name: device.name.into(),
                kind: device.kind,
                up: device.up(),
                has_gateway: device.up(),
                metric: device.metric,
                ipv4: device.up().then_some(device.address),
            })
            .collect())
    }

    fn static_dns(&self, id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        self.devices()
            .iter()
            .find(|device| device.id() == id)
            .map(|device| device.dns.clone())
            .ok_or(DnsError::AdapterNotFound)
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        self.change_dns(id, servers)
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        self.change_dns(id, &[])
    }

    fn flush(&self) -> Result<(), DnsError> {
        self.allowed()
    }
}

impl Network for MockSystem {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        Ok(self
            .devices()
            .iter()
            .map(|device| Interface {
                name: device.name.into(),
                kind: device.kind,
                enabled: device.enabled,
                connected: device.up(),
                ipv4: device.up().then_some(device.address),
                mac: None,
            })
            .collect())
    }

    fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), DnsError> {
        self.allowed()?;

        let mut devices = self.devices();
        let device = devices
            .iter_mut()
            .find(|device| device.name == name)
            .ok_or(DnsError::AdapterNotFound)?;
        device.enabled = enabled;

        Ok(())
    }
}

/// App data that starts empty on every run and never reads the user's own.
pub fn fresh_repository(folder: &Path) -> JsonAppDataRepository {
    let file = folder.join("app-data.json");
    let _ = std::fs::remove_file(&file);

    JsonAppDataRepository::new(file, folder.join("no-legacy.json"))
}
