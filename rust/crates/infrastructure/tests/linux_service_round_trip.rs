#![cfg(target_os = "linux")]

use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::privileged::Operation;
use dnsc_infrastructure::linux::socket::{SOCKET_PATH, UnixChannel};
use dnsc_infrastructure::protocol::{Channel, SendError};

fn ask(operation: &Operation) -> Result<(), SendError> {
    UnixChannel::new(SOCKET_PATH.into(), Some(0)).send(operation)
}

/// Needs the installed service and the `dnsc0` dummy connection. Run as root: a CI
/// runner has no local session, so anyone else is refused.
#[test]
#[ignore = "changes real DNS: CI runner or VM only"]
fn the_installed_service_changes_dns() {
    let adapter = "dnsc0".to_string();

    assert_eq!(
        ask(&Operation::SetDns {
            adapter: adapter.clone(),
            servers: vec![Ipv4Addr::new(1, 1, 1, 1)],
        }),
        Ok(())
    );
    assert_eq!(ask(&Operation::ResetDns { adapter }), Ok(()));
    assert_eq!(ask(&Operation::Flush), Ok(()));
    assert_eq!(
        ask(&Operation::ResetDns {
            adapter: "absent".into()
        }),
        Err(SendError::Dns(DnsError::AdapterNotFound))
    );
}

#[test]
#[ignore = "needs the installed service"]
fn a_user_without_a_local_session_is_refused() {
    assert_eq!(
        ask(&Operation::Flush),
        Err(SendError::Dns(DnsError::AccessDenied))
    );
}
