//! The Linux side. Everything here reaches the system through `Tools` and paths it is
//! given, so it also builds, and is tested, on other systems.

pub mod adapters;
pub mod appimage_service;
pub mod desktop;
pub mod gateway;
pub mod installer;
pub mod network;
pub mod nmcli;
pub mod ping;
pub mod resolved;
pub mod service_install;
pub mod session;
pub mod shutdown;
#[cfg(target_os = "linux")]
pub mod socket;
pub mod startup;
pub mod state;
pub mod tool;

use std::path::PathBuf;

use dnsc_core::error::DnsError;

/// The data file and the one the Electron app wrote, under `XDG_CONFIG_HOME` or
/// `~/.config`. `None` when neither is set.
pub fn config_paths(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<(PathBuf, PathBuf)> {
    let base = xdg
        .filter(|folder| !folder.as_os_str().is_empty())
        .or_else(|| home.map(|home| home.join(".config")))?;

    Some((
        base.join("com.dnschanger.desktop").join("app-data.json"),
        base.join("dnschanger").join("dnsChangerStore_1.9.0.json"),
    ))
}

pub(crate) fn io_error(error: std::io::Error) -> DnsError {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => DnsError::AccessDenied,
        _ => DnsError::Os(error.raw_os_error().unwrap_or_default() as u32),
    }
}
