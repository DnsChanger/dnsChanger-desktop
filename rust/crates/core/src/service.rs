use std::net::Ipv4Addr;

use crate::error::{DnsError, ServiceError};
use crate::model::{Adapter, AdapterKind, AppData, InterfaceChoice, Server};
use crate::ports::{AppDataRepository, DnsGateway};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Disconnected,
    DefaultServer,
    Connected(Server),
    Unknown(Vec<Ipv4Addr>),
}

pub struct DnsService<G, R> {
    gateway: G,
    repository: R,
}

impl<G: DnsGateway, R: AppDataRepository> DnsService<G, R> {
    pub fn new(gateway: G, repository: R) -> Self {
        Self {
            gateway,
            repository,
        }
    }

    pub fn connect(&self, key: &str) -> Result<(), ServiceError> {
        let mut data = self.repository.load()?;

        let server = data
            .servers
            .iter()
            .find(|server| server.key == key)
            .ok_or(DnsError::UnknownServer)?;

        if server.ipv4.is_empty() {
            return Err(DnsError::NoAddress.into());
        }

        let adapter = chosen(self.gateway.adapters()?, &data.settings.network_interface)?;

        self.gateway.set_dns(&adapter.id, &server.ipv4)?;
        data.connected_adapter = Some(adapter.id);
        self.repository.save(&data)?;

        Ok(())
    }

    pub fn disconnect(&self) -> Result<(), ServiceError> {
        let mut data = self.repository.load()?;
        let adapter = self.current_adapter(&data)?;

        self.gateway.reset_dns(&adapter.id)?;

        if let Some(server) = data
            .default_server
            .as_ref()
            .filter(|server| !server.ipv4.is_empty())
        {
            self.gateway.set_dns(&adapter.id, &server.ipv4)?;
        }

        data.connected_adapter = None;
        self.repository.save(&data)?;

        Ok(())
    }

    pub fn status(&self) -> Result<Status, ServiceError> {
        let data = self.repository.load()?;
        let adapter = self.current_adapter(&data)?;
        let active = self.gateway.static_dns(&adapter.id)?;

        if active.is_empty() {
            return Ok(Status::Disconnected);
        }

        if data
            .default_server
            .is_some_and(|server| server.ipv4 == active)
        {
            return Ok(Status::DefaultServer);
        }

        let known = data
            .servers
            .into_iter()
            .find(|server| server.ipv4 == active);

        Ok(known.map_or(Status::Unknown(active), Status::Connected))
    }

    pub fn flush(&self) -> Result<(), ServiceError> {
        Ok(self.gateway.flush()?)
    }

    /// The adapter that was last changed while it still exists, else the current choice.
    fn current_adapter(&self, data: &AppData) -> Result<Adapter, ServiceError> {
        let mut adapters = self.gateway.adapters()?;

        if let Some(index) = adapters
            .iter()
            .position(|adapter| data.connected_adapter.as_ref() == Some(&adapter.id))
        {
            return Ok(adapters.swap_remove(index));
        }

        Ok(chosen(adapters, &data.settings.network_interface)?)
    }
}

fn chosen(adapters: Vec<Adapter>, choice: &InterfaceChoice) -> Result<Adapter, DnsError> {
    let mut adapters = adapters.into_iter();

    match choice {
        InterfaceChoice::Named(name) => adapters
            .find(|adapter| &adapter.name == name)
            .ok_or(DnsError::AdapterNotFound),
        InterfaceChoice::Auto => adapters
            .filter(|adapter| adapter.up && adapter.has_gateway)
            .min_by_key(|adapter| (adapter.kind == AdapterKind::Other, adapter.metric))
            .ok_or(DnsError::NoActiveAdapter),
    }
}
