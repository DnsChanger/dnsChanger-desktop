use std::net::Ipv4Addr;

use crate::error::{DnsError, StoreError};
use crate::model::{Adapter, AppData};
use crate::network::Interface;

pub trait DnsGateway {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError>;

    fn static_dns(&self, id: &str) -> Result<Vec<Ipv4Addr>, DnsError>;

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError>;

    fn reset_dns(&self, id: &str) -> Result<(), DnsError>;

    fn flush(&self) -> Result<(), DnsError>;
}

pub trait AppDataRepository {
    fn load(&self) -> Result<AppData, StoreError>;

    fn save(&self, data: &AppData) -> Result<(), StoreError>;
}

pub trait Network {
    /// Every adapter, disabled ones included.
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError>;

    fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), DnsError>;
}
