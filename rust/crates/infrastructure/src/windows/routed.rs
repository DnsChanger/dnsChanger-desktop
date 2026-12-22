use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::model::Adapter;
use dnsc_core::network::Interface;
use dnsc_core::ports::{DnsGateway, Network};
use dnsc_core::privileged::Operation;

use super::pipe::{SendError, send};

/// Reads directly; changes go through the service, or happen here when there is none.
pub struct Routed<G, N> {
    dns: G,
    network: N,
    pipe: String,
    trusted_session: Option<u32>,
}

impl<G: DnsGateway, N: Network> Routed<G, N> {
    pub fn new(dns: G, network: N, pipe: &str, trusted_session: Option<u32>) -> Self {
        Self {
            dns,
            network,
            pipe: pipe.into(),
            trusted_session,
        }
    }

    fn change(
        &self,
        operation: Operation,
        here: impl FnOnce() -> Result<(), DnsError>,
    ) -> Result<(), DnsError> {
        match send(&self.pipe, &operation, self.trusted_session) {
            Ok(()) => Ok(()),
            Err(SendError::NoService) => here(),
            Err(SendError::Dns(error)) => Err(error),
        }
    }
}

impl<G: DnsGateway, N: Network> DnsGateway for Routed<G, N> {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        self.dns.adapters()
    }

    fn static_dns(&self, id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        self.dns.static_dns(id)
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        let operation = Operation::SetDns {
            adapter: id.into(),
            servers: servers.to_vec(),
        };

        self.change(operation, || self.dns.set_dns(id, servers))
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        let operation = Operation::ResetDns { adapter: id.into() };

        self.change(operation, || self.dns.reset_dns(id))
    }

    fn flush(&self) -> Result<(), DnsError> {
        self.change(Operation::Flush, || self.dns.flush())
    }
}

impl<G: DnsGateway, N: Network> Network for Routed<G, N> {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        self.network.interfaces()
    }

    fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), DnsError> {
        let operation = Operation::SetInterface {
            name: name.into(),
            enabled,
        };

        self.change(operation, || self.network.set_enabled(name, enabled))
    }
}
