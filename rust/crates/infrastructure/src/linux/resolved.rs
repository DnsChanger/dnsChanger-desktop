//! DNS through systemd-resolved, for systems without NetworkManager: one drop-in file,
//! and removing it restores the system.

use std::fs;
use std::io::ErrorKind;
use std::net::Ipv4Addr;
use std::path::PathBuf;

use dnsc_core::error::DnsError;

use super::io_error;
use super::tool::Tools;

pub struct Resolved<T> {
    tools: T,
    drop_in: PathBuf,
}

impl<T: Tools> Resolved<T> {
    pub fn new(tools: T, drop_in: PathBuf) -> Self {
        Self { tools, drop_in }
    }

    pub fn static_dns(&self) -> Result<Vec<Ipv4Addr>, DnsError> {
        match fs::read_to_string(&self.drop_in) {
            Ok(text) => Ok(text
                .lines()
                .filter_map(|line| line.strip_prefix("DNS="))
                .flat_map(str::split_whitespace)
                .filter_map(|server| server.parse().ok())
                .collect()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(io_error(error)),
        }
    }

    pub fn set_dns(&self, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        let servers: Vec<String> = servers.iter().map(Ipv4Addr::to_string).collect();
        let text = format!("[Resolve]\nDNS={}\nDomains=~.\n", servers.join(" "));

        if let Some(folder) = self.drop_in.parent() {
            fs::create_dir_all(folder).map_err(io_error)?;
        }

        fs::write(&self.drop_in, text).map_err(io_error)?;

        // resolved does not run as root, so it must be able to read the file.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            fs::set_permissions(&self.drop_in, fs::Permissions::from_mode(0o644))
                .map_err(io_error)?;
        }

        self.restart()
    }

    pub fn reset_dns(&self) -> Result<(), DnsError> {
        match fs::remove_file(&self.drop_in) {
            Ok(()) => self.restart(),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_error(error)),
        }
    }

    fn restart(&self) -> Result<(), DnsError> {
        self.tools
            .run("systemctl", &["restart", "systemd-resolved"])?;

        Ok(())
    }
}
