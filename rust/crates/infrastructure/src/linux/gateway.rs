//! The DNS gateway: NetworkManager where it runs the device, else systemd-resolved.

use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use dnsc_core::error::DnsError;
use dnsc_core::model::Adapter;
use dnsc_core::ports::DnsGateway;

use super::nmcli::NetworkManager;
use super::resolved::Resolved;
use super::state::SavedProfiles;
use super::tool::Tools;

/// NetworkManager hands the change to the resolver a moment after it returns.
const ATTEMPTS: u32 = 20;

const PAUSE: Duration = Duration::from_millis(100);

pub struct Paths {
    pub sys: PathBuf,
    pub route: PathBuf,
    pub drop_in: PathBuf,
    pub resolv_conf: PathBuf,
    pub state: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            sys: "/sys/class/net".into(),
            route: "/proc/net/route".into(),
            drop_in: "/etc/systemd/resolved.conf.d/dnschanger.conf".into(),
            resolv_conf: "/etc/resolv.conf".into(),
            state: "/var/lib/dnschanger/profiles.json".into(),
        }
    }
}

enum Backend {
    NetworkManager,
    Resolved,
}

pub struct LinuxDnsGateway<T> {
    tools: T,
    network_manager: NetworkManager<T>,
    resolved: Resolved<T>,
    paths: Paths,
}

impl<T: Tools + Copy> LinuxDnsGateway<T> {
    pub fn new(tools: T, paths: Paths) -> Self {
        Self {
            tools,
            network_manager: NetworkManager::new(tools, SavedProfiles::new(paths.state.clone())),
            resolved: Resolved::new(tools, paths.drop_in.clone()),
            paths,
        }
    }

    /// Undoes every change this app made, for removing it.
    pub fn restore(&self) -> Result<(), DnsError> {
        if self.has_network_manager() {
            self.network_manager.restore_all()?;
        }

        self.resolved.reset_dns()
    }

    fn has_network_manager(&self) -> bool {
        self.tools
            .run("nmcli", &["-g", "RUNNING", "general"])
            .is_ok_and(|output| output.trim() == "running")
    }

    fn has_resolved(&self) -> bool {
        self.tools
            .run("systemctl", &["is-active", "systemd-resolved"])
            .is_ok_and(|output| output.trim() == "active")
    }

    fn backend(&self, device: &str) -> Result<Backend, DnsError> {
        if self.has_network_manager() && self.network_manager.active_profile(device)?.is_some() {
            Ok(Backend::NetworkManager)
        } else if self.has_resolved() {
            Ok(Backend::Resolved)
        } else {
            Err(DnsError::Unsupported)
        }
    }

    /// Whether the resolver the system really uses has picked up `server`.
    fn applied(&self, server: Ipv4Addr) -> bool {
        if self.has_resolved() {
            let server = server.to_string();

            return self.tools.run("resolvectl", &["dns"]).is_ok_and(|output| {
                output
                    .split_whitespace()
                    .any(|word| word.split(['#', ':']).next() == Some(server.as_str()))
            });
        }

        let content = fs::read_to_string(&self.paths.resolv_conf).unwrap_or_default();
        let listed: Vec<IpAddr> = content
            .lines()
            .filter_map(|line| line.strip_prefix("nameserver"))
            .filter_map(|address| address.trim().parse().ok())
            .collect();

        listed.contains(&IpAddr::V4(server))
            || (!listed.is_empty() && listed.iter().all(IpAddr::is_loopback))
    }

    fn wait_until_applied(&self, server: Ipv4Addr) -> bool {
        (0..ATTEMPTS).any(|attempt| {
            if attempt > 0 {
                sleep(PAUSE);
            }

            self.applied(server)
        })
    }
}

impl<T: Tools + Copy> DnsGateway for LinuxDnsGateway<T> {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        super::adapters::list(&self.paths.sys, &self.paths.route)
    }

    fn static_dns(&self, id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        match self.backend(id) {
            Ok(Backend::NetworkManager) => self.network_manager.static_dns(id),
            Ok(Backend::Resolved) | Err(DnsError::Unsupported) => self.resolved.static_dns(),
            Err(error) => Err(error),
        }
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        let first = *servers.first().ok_or(DnsError::NoAddress)?;

        match self.backend(id)? {
            Backend::NetworkManager => self.network_manager.set_dns(id, servers)?,
            Backend::Resolved => self.resolved.set_dns(servers)?,
        }

        if self.wait_until_applied(first) {
            return Ok(());
        }

        self.reset_dns(id)?;

        Err(DnsError::NotApplied)
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        if self.has_network_manager() {
            self.network_manager.reset_dns(id)?;
        }

        self.resolved.reset_dns()
    }

    fn flush(&self) -> Result<(), DnsError> {
        if self.has_resolved() {
            self.tools.run("resolvectl", &["flush-caches"])?;
        } else {
            // Without nscd there is no cache to clear.
            let _ = self.tools.run("nscd", &["-i", "hosts"]);
        }

        Ok(())
    }
}
