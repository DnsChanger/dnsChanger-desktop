#![cfg(target_os = "linux")]

mod common;

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{FakeTools, scratch};
use dnsc_core::error::DnsError;
use dnsc_core::privileged::{Operation, execute};
use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};
use dnsc_infrastructure::linux::network::LinuxNetwork;
use dnsc_infrastructure::linux::socket::{UnixChannel, serve};
use dnsc_infrastructure::protocol::{Channel, SendError};

fn start(allowed: fn(u32) -> bool) -> PathBuf {
    let path = scratch("socket").join("service.sock");
    let name = path.clone();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let handler = |operation: Operation| match operation {
            Operation::ResetDns { .. } => Err(DnsError::AdapterNotFound),
            _ => Ok(()),
        };

        runtime
            .block_on(serve(&name, handler, allowed, std::future::pending()))
            .unwrap();
    });

    std::thread::sleep(Duration::from_millis(300));

    path
}

fn me() -> u32 {
    // SAFETY: cannot fail.
    unsafe { libc::getuid() }
}

fn send(path: &Path, trusted: Option<u32>, operation: &Operation) -> Result<(), SendError> {
    UnixChannel::new(path.into(), trusted).send(operation)
}

#[test]
fn round_trip_over_a_temporary_socket() {
    let path = start(|_| true);

    assert_eq!(send(&path, Some(me()), &Operation::Flush), Ok(()));
    assert_eq!(
        send(
            &path,
            Some(me()),
            &Operation::ResetDns {
                adapter: "x".into()
            }
        ),
        Err(SendError::Dns(DnsError::AdapterNotFound))
    );
}

#[test]
fn a_refused_user_gets_access_denied() {
    let path = start(|_| false);

    assert_eq!(
        send(&path, None, &Operation::Flush),
        Err(SendError::Dns(DnsError::AccessDenied))
    );
}

#[test]
fn a_server_owned_by_another_user_is_no_service() {
    let path = start(|_| true);

    assert_eq!(
        send(&path, Some(me() + 1), &Operation::Flush),
        Err(SendError::NoService)
    );
    assert_eq!(
        send(&path.with_extension("absent"), None, &Operation::Flush),
        Err(SendError::NoService)
    );
}

#[test]
fn garbage_does_not_stop_the_server() {
    let path = start(|_| true);

    UnixStream::connect(&path)
        .unwrap()
        .write_all(b"not json\n")
        .unwrap();
    UnixStream::connect(&path)
        .unwrap()
        .write_all(&[b'a'; 10_000])
        .ok();

    assert_eq!(send(&path, None, &Operation::Flush), Ok(()));
}

#[test]
fn set_interface_is_unsupported() {
    let tools = FakeTools::default();
    let dns = LinuxDnsGateway::new(&tools, Paths::default());
    let operation = Operation::SetInterface {
        name: "eth0".into(),
        enabled: false,
    };

    assert_eq!(
        execute(&operation, &dns, &LinuxNetwork),
        Err(DnsError::Unsupported)
    );
}
