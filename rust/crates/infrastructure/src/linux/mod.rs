//! The Linux side. Everything here reaches the system through `Tools` and paths it is
//! given, so it also builds, and is tested, on other systems.

pub mod adapters;
pub mod gateway;
pub mod network;
pub mod nmcli;
pub mod resolved;
pub mod service_install;
pub mod session;
#[cfg(target_os = "linux")]
pub mod socket;
pub mod state;
pub mod tool;

use dnsc_core::error::DnsError;

pub(crate) fn io_error(error: std::io::Error) -> DnsError {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => DnsError::AccessDenied,
        _ => DnsError::Os(error.raw_os_error().unwrap_or_default() as u32),
    }
}
