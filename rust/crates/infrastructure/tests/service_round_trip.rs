#![cfg(windows)]

use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::ports::DnsGateway;
use dnsc_core::privileged::Operation;
use dnsc_infrastructure::windows::WindowsDnsGateway;
use dnsc_infrastructure::windows::pipe::{PIPE_NAME, SERVICE_SESSION, SendError, send};

fn ask(operation: &Operation) -> Result<(), SendError> {
    send(PIPE_NAME, operation, Some(SERVICE_SESSION))
}

#[test]
#[ignore = "needs the installed service and changes real DNS: CI runner or VM only"]
fn the_installed_service_changes_dns() {
    let gateway = WindowsDnsGateway::new();
    let adapter = gateway
        .adapters()
        .unwrap()
        .into_iter()
        .find(|adapter| adapter.up && adapter.has_gateway)
        .unwrap();
    let before = gateway.static_dns(&adapter.id).unwrap();
    let wanted = vec![Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

    let unknown = Operation::ResetDns {
        adapter: "{nothing}".into(),
    };
    assert_eq!(
        ask(&unknown),
        Err(SendError::Dns(DnsError::AdapterNotFound))
    );

    let set = Operation::SetDns {
        adapter: adapter.id.clone(),
        servers: wanted.clone(),
    };
    assert_eq!(ask(&set), Ok(()));
    assert_eq!(gateway.static_dns(&adapter.id).unwrap(), wanted);

    let reset = Operation::ResetDns {
        adapter: adapter.id.clone(),
    };
    assert_eq!(ask(&reset), Ok(()));
    assert!(gateway.static_dns(&adapter.id).unwrap().is_empty());

    if !before.is_empty() {
        gateway.set_dns(&adapter.id, &before).unwrap();
    }
}
