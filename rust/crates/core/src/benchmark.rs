use std::net::Ipv4Addr;
use std::sync::Mutex;

use crate::model::Server;

const WORKERS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub path: String,
    pub https: bool,
}

pub trait Probe {
    /// The address of `host` according to these servers, and how long it took in ms.
    fn resolve(&self, servers: &[Ipv4Addr], host: &str) -> Option<(Ipv4Addr, u64)>;

    /// The HTTP status of the target served by `ip`, and how long it took in ms.
    fn request(&self, ip: Ipv4Addr, target: &Target) -> Option<(u16, u64)>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchStatus {
    Ok,
    Blocked,
    Error,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchResult {
    pub key: String,
    pub name: String,
    pub ping: i64,
    pub status: BenchStatus,
    pub status_code: Option<u16>,
    pub message: String,
}

pub fn parse_target(text: &str) -> Option<Target> {
    let text = text.trim();

    let (https, rest) = match text.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("https") => (true, rest),
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("http") => (false, rest),
        Some(_) => return None,
        None => (true, text),
    };

    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(end);

    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (authority, if https { 443 } else { 80 }),
    };

    let valid = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '.' || c == '_');

    valid.then(|| Target {
        host: host.to_ascii_lowercase(),
        port,
        path: if path.starts_with('/') {
            path.into()
        } else {
            format!("/{path}")
        },
        https,
    })
}

pub fn run(probe: &(impl Probe + Sync), servers: &[Server], target: &Target) -> Vec<BenchResult> {
    let queue = Mutex::new(servers.iter());
    let results = Mutex::new(Vec::with_capacity(servers.len()));

    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(servers.len()) {
            scope.spawn(|| {
                loop {
                    let Some(server) = queue.lock().expect("queue lock").next() else {
                        break;
                    };

                    let result = measure(probe, server, target);
                    results.lock().expect("results lock").push(result);
                }
            });
        }
    });

    let mut results = results.into_inner().expect("results lock");

    results.sort_by_key(|result| {
        (
            result.status != BenchStatus::Ok,
            result.ping < 0,
            result.ping,
        )
    });

    results
}

fn measure(probe: &impl Probe, server: &Server, target: &Target) -> BenchResult {
    let result = |ping: i64, status, status_code, message: &str| BenchResult {
        key: server.key.clone(),
        name: server.name.clone(),
        ping,
        status,
        status_code,
        message: message.into(),
    };

    if server.ipv4.is_empty() {
        return result(-1, BenchStatus::Failed, None, "No DNS address");
    }

    let Some((ip, resolve_time)) = probe.resolve(&server.ipv4, &target.host) else {
        return result(-1, BenchStatus::Failed, None, "DNS resolve failed");
    };

    let Some((code, request_time)) = probe.request(ip, target) else {
        return result(
            resolve_time as i64,
            BenchStatus::Failed,
            None,
            "Request failed",
        );
    };

    let ping = (resolve_time + request_time) as i64;

    match code {
        403 => result(
            ping,
            BenchStatus::Blocked,
            Some(code),
            "Blocked (403 Forbidden)",
        ),
        0 | 500.. => result(
            ping,
            BenchStatus::Error,
            Some(code),
            &format!("Server error ({code})"),
        ),
        _ => result(ping, BenchStatus::Ok, Some(code), "Reachable"),
    }
}
