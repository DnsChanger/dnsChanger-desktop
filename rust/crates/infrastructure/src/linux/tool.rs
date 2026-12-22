//! Running the system's own tools.

use std::path::Path;
use std::process::Command;

use dnsc_core::error::DnsError;

use super::io_error;

pub trait Tools {
    /// Standard output of a tool that succeeded. A failure carries its exit code.
    fn run(&self, tool: &str, arguments: &[&str]) -> Result<String, DnsError>;
}

/// Never `PATH`: these also run as root.
const FOLDERS: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];

#[derive(Debug, Clone, Copy)]
pub struct SystemTools;

impl Tools for SystemTools {
    fn run(&self, tool: &str, arguments: &[&str]) -> Result<String, DnsError> {
        let path = FOLDERS
            .iter()
            .map(|folder| Path::new(folder).join(tool))
            .find(|path| path.is_file())
            .ok_or(DnsError::Unsupported)?;

        // A cleared environment also drops the library paths an AppImage adds.
        let output = Command::new(path)
            .args(arguments)
            .env_clear()
            .env("LC_ALL", "C")
            .output()
            .map_err(io_error)?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(DnsError::Os(output.status.code().unwrap_or_default() as u32))
        }
    }
}
