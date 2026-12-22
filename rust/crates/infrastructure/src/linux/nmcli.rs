//! DNS through NetworkManager. Profiles are addressed by UUID and devices by interface
//! name, so no user-chosen name is ever parsed.

use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;

use super::state::{Previous, SavedProfiles};
use super::tool::Tools;

/// nmcli's exit code for a connection or device that does not exist.
const NOT_FOUND: u32 = 10;

pub struct NetworkManager<T> {
    tools: T,
    saved: SavedProfiles,
}

impl<T: Tools> NetworkManager<T> {
    pub fn new(tools: T, saved: SavedProfiles) -> Self {
        Self { tools, saved }
    }

    /// The profile NetworkManager runs on `device`, if it manages the device itself.
    pub fn active_profile(&self, device: &str) -> Result<Option<String>, DnsError> {
        let output = self.nmcli(&[
            "-g",
            "GENERAL.STATE,GENERAL.CON-UUID",
            "device",
            "show",
            device,
        ])?;
        let mut lines = output.lines();
        let state = lines.next().unwrap_or_default();
        let profile = lines.next().unwrap_or_default().trim();
        let ours = state.starts_with("100") && !state.contains("externally");

        Ok((ours && !profile.is_empty()).then(|| profile.to_string()))
    }

    pub fn static_dns(&self, device: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        let Some(profile) = self.active_profile(device)? else {
            return Ok(Vec::new());
        };

        let output = self.nmcli(&["-g", "ipv4.dns", "connection", "show", "uuid", &profile])?;

        Ok(output
            .split([',', '|', ' ', ';', '\n'])
            .filter_map(|part| part.parse().ok())
            .collect())
    }

    pub fn set_dns(&self, device: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        let profile = self
            .active_profile(device)?
            .ok_or(DnsError::AdapterNotFound)?;

        // Saved first: without the right to save it, nothing is changed.
        self.saved.keep(&profile, self.values(&profile)?)?;

        let dns: Vec<String> = servers.iter().map(Ipv4Addr::to_string).collect();
        self.modify(
            &profile,
            &Previous {
                dns: dns.join(","),
                ignore_v4: true,
                ignore_v6: true,
            },
        )?;

        self.reapply(device)
    }

    /// Restores every profile that was changed, on whichever network it was. With none,
    /// the DNS was not set by this app, and the device goes back to automatic.
    pub fn reset_dns(&self, device: &str) -> Result<(), DnsError> {
        if !self.saved.uuids()?.is_empty() {
            return self.restore_all();
        }

        let Some(profile) = self.active_profile(device)? else {
            return Ok(());
        };

        self.modify(
            &profile,
            &Previous {
                dns: String::new(),
                ignore_v4: false,
                ignore_v6: false,
            },
        )?;

        self.reapply(device)
    }

    pub fn restore_all(&self) -> Result<(), DnsError> {
        for profile in self.saved.uuids()? {
            let Some(previous) = self.saved.get(&profile)? else {
                continue;
            };

            match self.values(&profile) {
                Err(DnsError::Os(NOT_FOUND)) => {}
                Err(error) => return Err(error),
                Ok(_) => {
                    self.modify(&profile, &previous)?;

                    let devices = self.nmcli(&[
                        "-g",
                        "GENERAL.DEVICES",
                        "connection",
                        "show",
                        "uuid",
                        &profile,
                    ])?;

                    if let Some(device) = devices.lines().next().filter(|line| !line.is_empty()) {
                        self.reapply(device)?;
                    }
                }
            }

            self.saved.remove(&profile)?;
        }

        Ok(())
    }

    fn values(&self, profile: &str) -> Result<Previous, DnsError> {
        let output = self.nmcli(&[
            "-g",
            "ipv4.dns,ipv4.ignore-auto-dns,ipv6.ignore-auto-dns",
            "connection",
            "show",
            "uuid",
            profile,
        ])?;
        let mut lines = output.lines().map(str::trim);

        Ok(Previous {
            dns: lines.next().unwrap_or_default().to_string(),
            ignore_v4: lines.next() == Some("yes"),
            ignore_v6: lines.next() == Some("yes"),
        })
    }

    fn modify(&self, profile: &str, values: &Previous) -> Result<(), DnsError> {
        let answer = |ignore: bool| if ignore { "yes" } else { "no" };

        self.nmcli(&[
            "connection",
            "modify",
            "uuid",
            profile,
            "ipv4.dns",
            &values.dns,
            "ipv4.ignore-auto-dns",
            answer(values.ignore_v4),
            "ipv6.ignore-auto-dns",
            answer(values.ignore_v6),
        ])?;

        Ok(())
    }

    /// Applies the profile without dropping the link.
    fn reapply(&self, device: &str) -> Result<(), DnsError> {
        self.nmcli(&["device", "reapply", device])?;

        Ok(())
    }

    fn nmcli(&self, arguments: &[&str]) -> Result<String, DnsError> {
        self.tools.run("nmcli", arguments)
    }
}
