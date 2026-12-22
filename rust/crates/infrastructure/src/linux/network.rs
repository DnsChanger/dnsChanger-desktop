//! The adapter switch is a Windows-only screen, so Linux has nothing behind it.

use dnsc_core::error::DnsError;
use dnsc_core::network::Interface;
use dnsc_core::ports::Network;

pub struct LinuxNetwork;

impl Network for LinuxNetwork {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        Err(DnsError::Unsupported)
    }

    fn set_enabled(&self, _name: &str, _enabled: bool) -> Result<(), DnsError> {
        Err(DnsError::Unsupported)
    }
}
