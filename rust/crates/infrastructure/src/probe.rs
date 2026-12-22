//! What the benchmark needs from the network.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use dnsc_core::benchmark::{Probe, Target};

const TIMEOUT: Duration = Duration::from_secs(6);

pub struct NetworkProbe;

impl Probe for NetworkProbe {
    fn resolve(&self, servers: &[Ipv4Addr], host: &str) -> Option<(Ipv4Addr, u64)> {
        let started = Instant::now();
        let share = TIMEOUT / u32::try_from(servers.len().max(1)).ok()?;

        let address = servers
            .iter()
            .find_map(|server| ask(*server, host, share))?;

        Some((address, started.elapsed().as_millis() as u64))
    }

    fn request(&self, ip: Ipv4Addr, target: &Target) -> Option<(u16, u64)> {
        let scheme = if target.https { "https" } else { "http" };
        let url = format!("{scheme}://{}:{}{}", target.host, target.port, target.path);

        // The certificate is not checked: the question is only whether the site answers.
        let client = reqwest::blocking::Client::builder()
            .resolve(&target.host, SocketAddr::from((ip, target.port)))
            .danger_accept_invalid_certs(true)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .timeout(TIMEOUT)
            .build()
            .ok()?;

        let started = Instant::now();
        let response = client.get(url).send().ok()?;

        Some((
            response.status().as_u16(),
            started.elapsed().as_millis() as u64,
        ))
    }
}

fn ask(server: Ipv4Addr, host: &str, timeout: Duration) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.set_read_timeout(Some(timeout)).ok()?;
    socket.connect((server, 53)).ok()?;

    let id = std::time::UNIX_EPOCH.elapsed().ok()?.subsec_nanos() as u16;
    socket.send(&query(id, host)?).ok()?;

    let mut reply = [0u8; 1232];
    let length = socket.recv(&mut reply).ok()?;

    first_address(&reply[..length], id)
}

fn query(id: u16, host: &str) -> Option<Vec<u8>> {
    let mut bytes = id.to_be_bytes().to_vec();
    bytes.extend_from_slice(&[1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);

    for label in host.trim_end_matches('.').split('.') {
        let length = u8::try_from(label.len())
            .ok()
            .filter(|l| (1..64).contains(l))?;
        bytes.push(length);
        bytes.extend_from_slice(label.as_bytes());
    }

    bytes.extend_from_slice(&[0, 0, 1, 0, 1]);

    Some(bytes)
}

/// The first A record of a successful reply to the query `id`.
fn first_address(reply: &[u8], id: u16) -> Option<Ipv4Addr> {
    let word = |at: usize| Some(u16::from_be_bytes([*reply.get(at)?, *reply.get(at + 1)?]));

    if word(0)? != id || word(2)? & 0x800F != 0x8000 {
        return None;
    }

    let mut at = 12;

    for _ in 0..word(4)? {
        at = skip_name(reply, at)? + 4;
    }

    for _ in 0..word(6)? {
        at = skip_name(reply, at)?;

        let (kind, length) = (word(at)?, usize::from(word(at + 8)?));
        let data = reply.get(at + 10..at + 10 + length)?;

        if kind == 1 && length == 4 {
            return Some(Ipv4Addr::from(<[u8; 4]>::try_from(data).ok()?));
        }

        at += 10 + length;
    }

    None
}

fn skip_name(reply: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *reply.get(at)? {
            0 => return Some(at + 1),
            length if length & 0xC0 == 0xC0 => return Some(at + 2),
            length => at += usize::from(length) + 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    fn reply(id: u16, flags: u16, answers: &[u8], count: u16) -> Vec<u8> {
        let mut bytes = query(id, "a.io").unwrap();
        bytes[2..4].copy_from_slice(&flags.to_be_bytes());
        bytes[6..8].copy_from_slice(&count.to_be_bytes());
        bytes.extend_from_slice(answers);

        bytes
    }

    const CNAME: [u8; 14] = [0xC0, 12, 0, 5, 0, 1, 0, 0, 0, 60, 0, 2, 0xC0, 12];
    const A: [u8; 16] = [0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 93, 184, 216, 34];

    #[test]
    fn builds_an_a_query() {
        let bytes = query(0x1234, "a.io").unwrap();

        assert_eq!(bytes[..6], [0x12, 0x34, 1, 0, 0, 1]);
        assert_eq!(bytes[12..], [1, b'a', 2, b'i', b'o', 0, 0, 1, 0, 1]);
        assert!(query(1, &"x".repeat(64)).is_none());
    }

    #[test]
    fn finds_the_address_behind_a_cname() {
        let answers = [CNAME.as_slice(), &A].concat();

        let found = first_address(&reply(7, 0x8180, &answers, 2), 7);

        assert_eq!(found, Some(Ipv4Addr::new(93, 184, 216, 34)));
    }

    #[test]
    fn rejects_bad_replies() {
        assert_eq!(first_address(&reply(7, 0x8180, &A, 1), 8), None);
        assert_eq!(first_address(&reply(7, 0x8183, &A, 1), 7), None);
        assert_eq!(first_address(&reply(7, 0x8180, &A[..9], 1), 7), None);
        assert_eq!(first_address(&[1, 2, 3], 7), None);
    }
}
