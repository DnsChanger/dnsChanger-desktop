use std::cell::RefCell;
use std::net::Ipv4Addr;
use std::rc::Rc;

use dnsc_core::error::{DnsError, StoreError};
use dnsc_core::model::{Adapter, AdapterKind, AppData, InterfaceChoice, Server};
use dnsc_core::ports::{AppDataRepository, DnsGateway};
use dnsc_core::service::{DnsService, Status};

#[derive(Default)]
struct World {
    adapters: Vec<Adapter>,
    active: Vec<Ipv4Addr>,
    calls: Vec<String>,
    deny: bool,
    data: AppData,
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<World>>);

impl DnsGateway for Fake {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        Ok(self.0.borrow().adapters.clone())
    }

    fn static_dns(&self, _id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        Ok(self.0.borrow().active.clone())
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        if self.0.borrow().deny {
            return Err(DnsError::AccessDenied);
        }

        let list: Vec<String> = servers.iter().map(Ipv4Addr::to_string).collect();
        self.0
            .borrow_mut()
            .calls
            .push(format!("set {id} {}", list.join(",")));

        Ok(())
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        self.0.borrow_mut().calls.push(format!("reset {id}"));

        Ok(())
    }

    fn flush(&self) -> Result<(), DnsError> {
        self.0.borrow_mut().calls.push("flush".into());

        Ok(())
    }
}

impl AppDataRepository for Fake {
    fn load(&self) -> Result<AppData, StoreError> {
        Ok(self.0.borrow().data.clone())
    }

    fn save(&self, data: &AppData) -> Result<(), StoreError> {
        self.0.borrow_mut().data = data.clone();

        Ok(())
    }
}

fn adapter(id: &str, kind: AdapterKind, has_gateway: bool, metric: u32) -> Adapter {
    Adapter {
        id: id.into(),
        name: id.into(),
        kind,
        up: true,
        has_gateway,
        metric,
        ipv4: None,
    }
}

fn setup(adapters: Vec<Adapter>) -> (Fake, DnsService<Fake, Fake>) {
    let fake = Fake::default();
    fake.0.borrow_mut().adapters = adapters;
    let service = DnsService::new(fake.clone(), fake.clone());

    (fake, service)
}

fn ethernet() -> Vec<Adapter> {
    vec![adapter("eth", AdapterKind::Wired, true, 25)]
}

fn ip(last: u8) -> Ipv4Addr {
    Ipv4Addr::new(9, 9, 9, last)
}

fn single(key: &str, address: Ipv4Addr) -> Server {
    let mut server = AppData::default().servers[0].clone();
    server.key = key.into();
    server.ipv4 = vec![address];

    server
}

#[test]
fn auto_prefers_physical_over_vpn() {
    let (fake, service) = setup(vec![
        adapter("vpn", AdapterKind::Other, true, 1),
        adapter("eth", AdapterKind::Wired, true, 25),
    ]);

    service.connect("SHECAN").unwrap();

    assert_eq!(
        fake.0.borrow().calls,
        ["set eth 178.22.122.100,185.51.200.2"]
    );
}

#[test]
fn auto_without_gateway_fails() {
    let (fake, service) = setup(vec![adapter("eth", AdapterKind::Wired, false, 1)]);

    assert_eq!(
        service.connect("SHECAN"),
        Err(DnsError::NoActiveAdapter.into())
    );
    assert!(fake.0.borrow().calls.is_empty());
}

#[test]
fn named_adapter_missing_fails() {
    let (fake, service) = setup(ethernet());
    fake.0.borrow_mut().data.settings.network_interface = InterfaceChoice::Named("Wi-Fi 2".into());

    assert_eq!(
        service.connect("SHECAN"),
        Err(DnsError::AdapterNotFound.into())
    );
    assert!(fake.0.borrow().calls.is_empty());
}

#[test]
fn unknown_server_fails() {
    let (_, service) = setup(ethernet());

    assert_eq!(service.connect("nope"), Err(DnsError::UnknownServer.into()));
}

#[test]
fn disconnect_resets_the_connected_adapter() {
    let (fake, service) = setup(ethernet());
    service.connect("SHECAN").unwrap();
    fake.0.borrow_mut().adapters = vec![
        adapter("eth", AdapterKind::Wired, false, 25),
        adapter("wifi", AdapterKind::Wireless, true, 30),
    ];

    service.disconnect().unwrap();

    assert_eq!(fake.0.borrow().calls.last().unwrap(), "reset eth");
}

#[test]
fn disconnect_applies_default_server() {
    let (fake, service) = setup(ethernet());
    fake.0.borrow_mut().data.default_server = Some(single("default", ip(9)));

    service.disconnect().unwrap();

    assert_eq!(fake.0.borrow().calls, ["reset eth", "set eth 9.9.9.9"]);
}

#[test]
fn status_without_static_dns() {
    let (_, service) = setup(ethernet());

    assert_eq!(service.status(), Ok(Status::Disconnected));
}

#[test]
fn status_with_one_address() {
    let (fake, service) = setup(ethernet());
    let server = single("one", ip(1));
    fake.0.borrow_mut().data.servers.push(server.clone());
    fake.0.borrow_mut().active = vec![ip(1)];

    assert_eq!(service.status(), Ok(Status::Connected(server)));
}

#[test]
fn status_for_default_server() {
    let (fake, service) = setup(ethernet());
    fake.0.borrow_mut().data.default_server = Some(single("default", ip(9)));
    fake.0.borrow_mut().active = vec![ip(9)];

    assert_eq!(service.status(), Ok(Status::DefaultServer));
}

#[test]
fn status_for_unlisted_address() {
    let (fake, service) = setup(ethernet());
    fake.0.borrow_mut().active = vec![ip(4)];

    assert_eq!(service.status(), Ok(Status::Unknown(vec![ip(4)])));
}

#[test]
fn failed_set_is_not_recorded() {
    let (fake, service) = setup(ethernet());
    fake.0.borrow_mut().deny = true;

    assert_eq!(
        service.connect("SHECAN"),
        Err(DnsError::AccessDenied.into())
    );
    assert_eq!(fake.0.borrow().data.connected_adapter, None);
}
