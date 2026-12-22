use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Output};

use dnsc_core::error::DnsError;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Runs a tool from System32 by full path, so a changed `PATH` cannot break or replace it.
pub(super) fn run_system(tool: &str, arguments: &[impl AsRef<str>]) -> Result<(), DnsError> {
    output(tool, arguments).map(|_| ())
}

pub(super) fn system_output(tool: &str, arguments: &[impl AsRef<str>]) -> Result<String, DnsError> {
    output(tool, arguments).map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn output(tool: &str, arguments: &[impl AsRef<str>]) -> Result<Output, DnsError> {
    let root = std::env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);

    let output = Command::new(root.join("System32").join(tool))
        .args(arguments.iter().map(AsRef::as_ref))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| DnsError::Os(error.raw_os_error().unwrap_or_default() as u32))?;

    if output.status.success() {
        Ok(output)
    } else {
        Err(DnsError::Os(output.status.code().unwrap_or_default() as u32))
    }
}
