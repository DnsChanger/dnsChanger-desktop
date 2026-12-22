#![cfg(windows)]

use std::cell::RefCell;
use std::net::Ipv4Addr;
use std::time::Duration;

use dnsc_core::error::DnsError;
use dnsc_core::model::Adapter;
use dnsc_core::network::Interface;
use dnsc_core::ports::{DnsGateway, Network};
use dnsc_core::privileged::Operation;
use dnsc_infrastructure::windows::Routed;
use dnsc_infrastructure::windows::pipe::serve;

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

fn use_everything(routed: &Routed<&Direct, &Direct>) -> Vec<Result<(), DnsError>> {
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
    let routed = Routed::new(&direct, &direct, r"\\.\pipe\dnsc-test-absent", None);

    assert!(use_everything(&routed).iter().all(Result::is_ok));
    assert_eq!(*direct.0.borrow(), ["set", "reset", "flush", "adapter"]);
}

#[test]
fn with_a_service_the_app_changes_nothing_itself() {
    let pipe = format!(r"\\.\pipe\dnsc-test-routed-{}", std::process::id());
    let name = pipe.clone();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let handler = |operation: Operation| match operation {
            Operation::Flush => Err(DnsError::AccessDenied),
            _ => Ok(()),
        };

        runtime
            .block_on(serve(&name, handler, std::future::pending()))
            .unwrap();
    });

    std::thread::sleep(Duration::from_millis(300));

    let direct = Direct::default();
    let routed = Routed::new(&direct, &direct, &pipe, None);
    let results = use_everything(&routed);

    assert_eq!(results[2], Err(DnsError::AccessDenied));
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 3);
    assert!(direct.0.borrow().is_empty());
}
