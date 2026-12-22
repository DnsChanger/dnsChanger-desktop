use dnsc_core::error::DnsError;
use dnsc_core::network::Interface;
use dnsc_core::ports::Network;

use super::{interfaces, set_interface_enabled};

pub struct WindowsNetwork;

impl Network for WindowsNetwork {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        interfaces()
    }

    fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), DnsError> {
        set_interface_enabled(name, enabled)
    }
}
