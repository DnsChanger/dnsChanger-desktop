//! Ping through the system's program, which needs no special rights.

use std::net::Ipv4Addr;

use super::tool::Tools;

/// Round-trip time in milliseconds, or `None` when there is no reply within five seconds.
pub fn ping(tools: impl Tools, address: Ipv4Addr) -> Option<u32> {
    let address = address.to_string();
    let output = tools
        .run("ping", &["-n", "-c", "1", "-W", "5", &address])
        .ok()?;
    let time = output.split_once("time=")?.1;
    let time: f64 = time.split_whitespace().next()?.parse().ok()?;

    Some(time as u32)
}
