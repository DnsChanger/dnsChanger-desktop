use std::cell::RefCell;
use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::model::Adapter;
use dnsc_core::network::Interface;
use dnsc_core::ports::{DnsGateway, Network};
use dnsc_core::privileged::Operation;
use dnsc_infrastructure::protocol::{Channel, SendError};
use dnsc_infrastructure::routed::Routed;

/// Stands in for Windows, so no test can change the real settings.
#[derive(Default)]
struct Direct(RefCell<Vec<&'static str>>);

impl DnsGateway for &Direct {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        Ok(Vec::new())
    }

    fn static_dns(&self, _id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        Ok(Vec::new())
    }

    fn set_dns(&self, _id: &str, _servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        self.0.borrow_mut().push("set");

        Ok(())
    }

    fn reset_dns(&self, _id: &str) -> Result<(), DnsError> {
        self.0.borrow_mut().push("reset");

        Ok(())
    }

    fn flush(&self) -> Result<(), DnsError> {
        self.0.borrow_mut().push("flush");

        Ok(())
    }
}

impl Network for &Direct {
    fn interfaces(&self) -> Result<Vec<Interface>, DnsError> {
        Ok(Vec::new())
    }

    fn set_enabled(&self, _name: &str, _enabled: bool) -> Result<(), DnsError> {
        self.0.borrow_mut().push("adapter");

        Ok(())
    }
}

struct Absent;

impl Channel for Absent {
    fn send(&self, _operation: &Operation) -> Result<(), SendError> {
        Err(SendError::NoService)
    }
}

/// A service that refuses to flush and accepts the rest.
struct Service;

impl Channel for Service {
    fn send(&self, operation: &Operation) -> Result<(), SendError> {
        match operation {
            Operation::Flush => Err(SendError::Dns(DnsError::AccessDenied)),
            _ => Ok(()),
        }
    }
}

fn use_everything<C: Channel>(routed: &Routed<&Direct, &Direct, C>) -> Vec<Result<(), DnsError>> {
    vec![
        routed.set_dns("a", &[Ipv4Addr::LOCALHOST]),
        routed.reset_dns("a"),
        routed.flush(),
        routed.set_enabled("a", true),
    ]
}

#[test]
fn without_a_service_the_app_does_the_work() {
    let direct = Direct::default();
    let routed = Routed::new(&direct, &direct, Absent);

    assert!(use_everything(&routed).iter().all(Result::is_ok));
    assert_eq!(*direct.0.borrow(), ["set", "reset", "flush", "adapter"]);
}

#[test]
fn with_a_service_the_app_changes_nothing_itself() {
    let direct = Direct::default();
    let routed = Routed::new(&direct, &direct, Service);
    let results = use_everything(&routed);

    assert_eq!(results[2], Err(DnsError::AccessDenied));
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 3);
    assert!(direct.0.borrow().is_empty());
}
