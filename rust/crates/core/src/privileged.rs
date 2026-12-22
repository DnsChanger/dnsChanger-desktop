//! The operations that need administrator rights, and the rules each must pass.
//! The service runs them for any signed-in user, so nothing is taken on trust.

use std::net::Ipv4Addr;

use crate::error::DnsError;
use crate::ports::{DnsGateway, Network};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    SetDns {
        adapter: String,
        servers: Vec<Ipv4Addr>,
    },
    ResetDns {
        adapter: String,
    },
    Flush,
    SetInterface {
        name: String,
        enabled: bool,
    },
}

pub fn execute(
    operation: &Operation,
    dns: &impl DnsGateway,
    network: &impl Network,
) -> Result<(), DnsError> {
    let adapter_exists = |id: &str| -> Result<(), DnsError> {
        if dns.adapters()?.iter().any(|adapter| adapter.id == id) {
            Ok(())
        } else {
            Err(DnsError::AdapterNotFound)
        }
    };

    match operation {
        Operation::SetDns { adapter, servers } => {
            let usable =
                |ip: &Ipv4Addr| !ip.is_unspecified() && !ip.is_broadcast() && !ip.is_multicast();

            if !(1..=2).contains(&servers.len()) || !servers.iter().all(usable) {
                return Err(DnsError::NoAddress);
            }

            adapter_exists(adapter)?;
            dns.set_dns(adapter, servers)
        }
        Operation::ResetDns { adapter } => {
            adapter_exists(adapter)?;
            dns.reset_dns(adapter)
        }
        Operation::Flush => dns.flush(),
        Operation::SetInterface { name, enabled } => {
            if !network
                .interfaces()?
                .iter()
                .any(|known| known.name == *name)
            {
                return Err(DnsError::AdapterNotFound);
            }

            network.set_enabled(name, *enabled)
        }
    }
}
