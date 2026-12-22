use std::fs;
use std::net::Ipv4Addr;
use std::path::PathBuf;

use dnsc_core::error::StoreError;
use dnsc_core::model::{AppData, InterfaceChoice};
use dnsc_core::ports::AppDataRepository;
use dnsc_infrastructure::JsonAppDataRepository;

const TYPICAL: &str = include_str!("fixtures/typical.json");
const QUIRKS: &str = include_str!("fixtures/quirks.json");
const TRUNCATED: &str = include_str!("fixtures/truncated.json");

struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("dnsc-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&path).unwrap();

        Self { path }
    }

    fn file(&self) -> PathBuf {
        self.path.join("new").join("app-data.json")
    }

    fn legacy(&self) -> PathBuf {
        self.path.join("legacy.json")
    }

    fn write_file(&self, text: &str) {
        fs::create_dir_all(self.file().parent().unwrap()).unwrap();
        fs::write(self.file(), text).unwrap();
    }

    fn repository(&self) -> JsonAppDataRepository {
        JsonAppDataRepository::new(self.file(), self.legacy())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn fresh_install_gets_defaults() {
    assert_eq!(Folder::new().repository().load(), Ok(AppData::default()));
}

#[test]
fn imports_legacy_data() {
    let folder = Folder::new();
    fs::write(folder.legacy(), TYPICAL).unwrap();

    let data = folder.repository().load().unwrap();

    assert_eq!(data.servers.len(), 2);
    assert_eq!(data.servers[0].key, "SHECAN");
    assert_eq!(data.servers[0].rate, 10.0);
    assert_eq!(data.servers[0].tags, ["Gaming", "Web"]);
    assert_eq!(data.servers[0].avatar, "shecan.png");
    assert!(data.servers[0].pinned);
    assert_eq!(
        data.servers[1].ipv4,
        [Ipv4Addr::new(9, 9, 9, 9), Ipv4Addr::new(149, 112, 112, 112)]
    );
    assert_eq!(data.settings.language, "fa");
    assert!(data.settings.start_with_windows);
    assert!(!data.settings.auto_update);
    assert!(data.settings.minimize_to_tray);
    assert!(!data.settings.use_analytics);
    assert_eq!(
        data.settings.network_interface,
        InterfaceChoice::Named("Ethernet".into())
    );
    assert_eq!(
        data.default_server.unwrap().ipv4,
        [Ipv4Addr::new(192, 168, 1, 1)]
    );
}

#[test]
fn import_keeps_every_server() {
    let folder = Folder::new();
    fs::write(folder.legacy(), QUIRKS).unwrap();

    let data = folder.repository().load().unwrap();

    assert_eq!(data.servers.len(), 3);
    assert_eq!(data.servers[0].name, "سرور من");
    assert_eq!(data.servers[1].ipv4, [Ipv4Addr::new(8, 8, 8, 8)]);
    assert_eq!(data.servers[2].ipv4, [Ipv4Addr::new(1, 1, 1, 1)]);
    assert!(data.settings.use_analytics);
    assert!(data.settings.auto_update);
    assert!(data.default_server.is_none());
}

#[test]
fn import_leaves_legacy_untouched() {
    let folder = Folder::new();
    fs::write(folder.legacy(), QUIRKS).unwrap();

    let data = folder.repository().load().unwrap();
    folder.repository().save(&data).unwrap();

    assert_eq!(fs::read_to_string(folder.legacy()).unwrap(), QUIRKS);
}

#[test]
fn new_file_wins_over_legacy() {
    let folder = Folder::new();
    fs::write(folder.legacy(), TYPICAL).unwrap();
    let mut data = folder.repository().load().unwrap();
    data.servers.truncate(1);

    folder.repository().save(&data).unwrap();

    assert_eq!(folder.repository().load(), Ok(data));
}

#[test]
fn corrupt_file_is_an_error() {
    let folder = Folder::new();
    fs::write(folder.legacy(), TRUNCATED).unwrap();

    assert!(matches!(
        folder.repository().load(),
        Err(StoreError::Corrupt(_))
    ));

    fs::write(folder.legacy(), TYPICAL).unwrap();
    folder.write_file(TRUNCATED);

    assert!(matches!(
        folder.repository().load(),
        Err(StoreError::Corrupt(_))
    ));
    assert_eq!(fs::read_to_string(folder.file()).unwrap(), TRUNCATED);
}

#[test]
fn save_replaces_atomically() {
    let folder = Folder::new();
    let mut data = AppData {
        connected_adapter: Some("{id}".into()),
        ..AppData::default()
    };
    folder.repository().save(&data).unwrap();
    data.default_server = Some(data.servers[1].clone());

    folder.repository().save(&data).unwrap();

    let names: Vec<_> = fs::read_dir(folder.file().parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();

    assert_eq!(names, ["app-data.json"]);
    assert_eq!(folder.repository().load(), Ok(data));
}
