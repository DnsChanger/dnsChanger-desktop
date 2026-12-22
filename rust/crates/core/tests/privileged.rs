use std::cell::RefCell;
use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::model::{Adapter, AdapterKind};
use dnsc_core::network::Interface;
use dnsc_core::ports::{DnsGateway, Network};
use dnsc_core::privileged::{Operation, execute};

#[derive(Default)]
struct Fake {
    calls: RefCell<Vec<String>>,
}

impl DnsGateway for Fake {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        Ok(vec![Adapter {
            id: "{eth}".into(),
            name: "Ethernet".into(),
            kind: AdapterKind::Wired,
            up: true,
            has_gateway: true,
            metric: 1,
            ipv4: None,
        }])
    }

    fn static_dns(&self, _id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        Ok(Vec::new())
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        self.calls
            .borrow_mut()
            .push(format!("set {id} {}", servers.len()));

        Ok(())
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        self.calls.borrow_mut().push(format!("reset {id}"));

        Ok(())
    }

    fn flush(&self) -> Result<(), DnsError> {
        self.calls.borrow_mut().push("flush".into());

        Ok(())
    }
}

impl Network for Fake {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        Ok(vec![Interface {
            name: "Wi-Fi".into(),
            kind: AdapterKind::Wireless,
            enabled: false,
            connected: false,
            ipv4: None,
            mac: None,
        }])
    }

    fn set_enabled(&self, name: &str, enabled: bool) -> Result<(), DnsError> {
        self.calls
            .borrow_mut()
            .push(format!("adapter {name} {enabled}"));

        Ok(())
    }
}

fn run(operation: Operation) -> (Result<(), DnsError>, Vec<String>) {
    let fake = Fake::default();
    let result = execute(&operation, &fake, &fake);

    (result, fake.calls.into_inner())
}

fn set(adapter: &str, servers: &[[u8; 4]]) -> Operation {
    Operation::SetDns {
        adapter: adapter.into(),
        servers: servers.iter().copied().map(Ipv4Addr::from).collect(),
    }
}

#[test]
fn valid_operations_reach_the_system() {
    assert_eq!(run(set("{eth}", &[[9, 9, 9, 9]])).1, ["set {eth} 1"]);
    assert_eq!(run(set("{eth}", &[[127, 0, 0, 1]; 2])).1, ["set {eth} 2"]);
    assert_eq!(run(Operation::Flush).1, ["flush"]);

    let enable = Operation::SetInterface {
        name: "Wi-Fi".into(),
        enabled: true,
    };

    assert_eq!(run(enable).1, ["adapter Wi-Fi true"]);
}

#[test]
fn unknown_adapters_are_refused() {
    let refused = (Err(DnsError::AdapterNotFound), Vec::new());

    assert_eq!(run(set("{other}", &[[9, 9, 9, 9]])), refused);

    let reset = Operation::ResetDns {
        adapter: "{other}".into(),
    };

    assert_eq!(run(reset), refused);

    let toggle = Operation::SetInterface {
        name: "x\" admin=disabled".into(),
        enabled: false,
    };

    assert_eq!(run(toggle), refused);
}

#[test]
fn unusable_addresses_are_refused() {
    let bad: [&[[u8; 4]]; 5] = [
        &[],
        &[[9, 9, 9, 9]; 3],
        &[[0, 0, 0, 0]],
        &[[255, 255, 255, 255]],
        &[[224, 0, 0, 1]],
    ];

    for servers in bad {
        assert_eq!(
            run(set("{eth}", servers)),
            (Err(DnsError::NoAddress), Vec::new())
        );
    }
}
