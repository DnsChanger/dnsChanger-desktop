mod common;

use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

use common::{FakeTools, scratch};
use dnsc_core::error::DnsError;
use dnsc_infrastructure::linux::config_paths;
use dnsc_infrastructure::linux::{
    appimage_service, desktop, ping, shutdown, startup, startup::Startup,
};

#[test]
fn the_autostart_entry_uses_the_appimage_path() {
    let folder = scratch("autostart").join("autostart");
    let startup = Startup::new(folder.clone());
    let exe = startup::program(
        Some("/home/a b/DNS.AppImage".into()),
        "/tmp/mount/usr/bin/dns-changer".into(),
    );

    startup.enable(&exe).unwrap();

    let entry = fs::read_to_string(folder.join("dnschanger.desktop")).unwrap();
    assert!(entry.contains("\nExec=\"/home/a b/DNS.AppImage\" --startup\n"));

    startup.disable().unwrap();
    startup.disable().unwrap();
    assert!(!folder.join("dnschanger.desktop").exists());
}

#[test]
fn without_an_appimage_the_running_program_is_registered() {
    assert_eq!(
        startup::program(None, "/usr/bin/dns-changer".into()),
        PathBuf::from("/usr/bin/dns-changer")
    );
}

#[test]
fn shutdown_rounds_up_to_minutes() {
    let tools = FakeTools::default();

    shutdown::schedule(&tools, 90).unwrap();
    shutdown::schedule(&tools, 120).unwrap();
    shutdown::cancel(&tools).unwrap();

    assert_eq!(
        *tools.calls.borrow(),
        ["shutdown -h +2", "shutdown -h +2", "shutdown -c"]
    );
}

#[test]
fn the_ping_time_is_read() {
    let tools = FakeTools::default();
    let address = Ipv4Addr::new(1, 1, 1, 1);
    tools.answer(
        "ping -n -c 1 -W 5 1.1.1.1",
        "64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=12.3 ms\n",
    );

    assert_eq!(ping::ping(&tools, address), Some(12));

    tools.fail("ping -n -c 1 -W 5 1.1.1.1", DnsError::Os(1));
    assert_eq!(ping::ping(&tools, address), None);
}

#[test]
fn only_a_missing_or_different_service_is_installed() {
    assert!(appimage_service::needed(None, 2));
    assert!(appimage_service::needed(Some(1), 2));
    assert!(!appimage_service::needed(Some(2), 2));
}

#[test]
fn the_service_is_installed_from_a_private_copy() {
    let tools = FakeTools::default();
    let bundled = scratch("bundled").join("dnsc-service");
    fs::write(&bundled, "program").unwrap();
    let temporary = scratch("temporary");

    appimage_service::install_from(&tools, &bundled, &temporary).unwrap();

    let calls = tools.calls.borrow();
    let copy = temporary.join("dnschanger-setup").join("dnsc-service");
    assert_eq!(*calls, [format!("pkexec {} install", copy.display())]);
    assert!(!copy.exists(), "the copy is removed afterwards");
}

#[test]
fn a_declined_password_prompt_is_access_denied() {
    let bundled = scratch("bundled").join("dnsc-service");
    fs::write(&bundled, "program").unwrap();
    let temporary = scratch("temporary");
    let copy = temporary.join("dnschanger-setup").join("dnsc-service");

    for code in [126, 127] {
        let tools = FakeTools::default();
        tools.fail(
            &format!("pkexec {} install", copy.display()),
            DnsError::Os(code),
        );

        assert_eq!(
            appimage_service::install_from(&tools, &bundled, &temporary),
            Err(DnsError::AccessDenied)
        );
    }
}

#[test]
fn started_programs_do_not_get_the_appimage_folders() {
    let cleaned = desktop::without_appimage(
        [
            ("LD_LIBRARY_PATH", "/tmp/app/usr/lib:"),
            ("XDG_DATA_DIRS", "/tmp/app/usr/share:/usr/share"),
            ("HOME", "/home/a"),
        ]
        .map(|(name, value)| (name.into(), value.into())),
        Path::new("/tmp/app"),
    );

    assert_eq!(
        cleaned,
        [("XDG_DATA_DIRS", "/usr/share"), ("HOME", "/home/a")]
            .map(|(name, value)| (name.into(), value.into()))
    );
}

#[test]
fn settings_live_under_the_configuration_folder() {
    let (data, legacy) = config_paths(Some("/home/a/.cfg".into()), Some("/home/a".into())).unwrap();

    assert_eq!(
        data,
        PathBuf::from("/home/a/.cfg/com.dnschanger.desktop/app-data.json")
    );
    assert_eq!(
        legacy,
        PathBuf::from("/home/a/.cfg/dnschanger/dnsChangerStore_1.9.0.json")
    );

    let (data, _) = config_paths(None, Some("/home/a".into())).unwrap();
    assert_eq!(
        data,
        PathBuf::from("/home/a/.config/com.dnschanger.desktop/app-data.json")
    );
    assert!(config_paths(None, None).is_none());
}
