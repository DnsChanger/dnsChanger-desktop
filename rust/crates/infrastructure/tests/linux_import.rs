use std::path::PathBuf;

use dnsc_core::model::InterfaceChoice;
use dnsc_core::ports::AppDataRepository;
use dnsc_infrastructure::JsonAppDataRepository;

#[test]
fn imports_the_linux_2_3_data_file() {
    let absent = std::env::temp_dir().join("dnsc-no-such/app-data.json");
    let legacy = PathBuf::from("tests/fixtures/linux-2.3.json");

    let data = JsonAppDataRepository::new(absent, legacy).load().unwrap();

    assert_eq!(data.servers.len(), 1);
    assert!(data.servers[0].pinned);
    assert_eq!(data.settings.language, "fa");
    assert!(data.settings.start_with_windows && data.settings.minimize_to_tray);
    assert_eq!(data.settings.network_interface, InterfaceChoice::Auto);
}
