use std::net::Ipv4Addr;

use dnsc_core::benchmark::{BenchStatus, Probe, Target, parse_target, run};
use dnsc_core::model::{AppData, Server};

/// The first address byte picks the behaviour.
struct Fake;

impl Probe for Fake {
    fn resolve(&self, servers: &[Ipv4Addr], _host: &str) -> Option<(Ipv4Addr, u64)> {
        let first = servers[0].octets()[0];

        (first != 9).then(|| (servers[0], u64::from(first)))
    }

    fn request(&self, ip: Ipv4Addr, _target: &Target) -> Option<(u16, u64)> {
        match ip.octets()[0] {
            1 => Some((200, 10)),
            2 => Some((403, 10)),
            3 => Some((503, 10)),
            4 => None,
            _ => Some((301, 1)),
        }
    }
}

fn server(first: u8) -> Server {
    let mut server = AppData::default().servers[0].clone();
    server.key = first.to_string();
    server.ipv4 = vec![Ipv4Addr::new(first, 0, 0, 1)];

    server
}

#[test]
fn targets_default_to_https() {
    let target = parse_target("example.com/a?b=1").unwrap();

    assert_eq!((target.host.as_str(), target.port), ("example.com", 443));
    assert_eq!((target.path.as_str(), target.https), ("/a?b=1", true));
    assert_eq!(parse_target("http://x.org").unwrap().port, 80);
    assert_eq!(parse_target("x.org").unwrap().path, "/");
}

#[test]
fn a_bad_target_is_rejected() {
    assert_eq!(parse_target(""), None);
    assert_eq!(parse_target("https://"), None);
    assert_eq!(parse_target("not a url"), None);
}

#[test]
fn results_are_classified_and_sorted() {
    let servers: Vec<Server> = [9, 4, 3, 2, 5, 1].map(server).to_vec();

    let results = run(&Fake, &servers, &parse_target("x.org").unwrap());

    let summary: Vec<_> = results
        .iter()
        .map(|result| (result.key.as_str(), result.status, result.ping))
        .collect();

    assert_eq!(
        summary,
        [
            ("5", BenchStatus::Ok, 6),
            ("1", BenchStatus::Ok, 11),
            ("4", BenchStatus::Failed, 4),
            ("2", BenchStatus::Blocked, 12),
            ("3", BenchStatus::Error, 13),
            ("9", BenchStatus::Failed, -1),
        ]
    );
}
