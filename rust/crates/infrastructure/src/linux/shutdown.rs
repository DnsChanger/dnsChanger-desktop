//! A shutdown in a while. systemd counts in minutes.

use dnsc_core::error::DnsError;

use super::tool::Tools;

pub fn schedule(tools: impl Tools, seconds: u64) -> Result<(), DnsError> {
    let delay = format!("+{}", seconds.div_ceil(60));
    tools.run("shutdown", &["-h", &delay])?;

    Ok(())
}

pub fn cancel(tools: impl Tools) -> Result<(), DnsError> {
    tools.run("shutdown", &["-c"])?;

    Ok(())
}
