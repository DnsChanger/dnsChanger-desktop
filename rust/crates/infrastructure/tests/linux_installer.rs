mod common;

use std::fs;
use std::path::PathBuf;

use common::{FakeTools, scratch};
use dnsc_core::error::DnsError;
use dnsc_infrastructure::linux::installer::{Kind, detect, extension, run};

#[test]
fn the_kind_comes_from_the_appimage_or_the_package_marker() {
    let marker = scratch("kind").join("package-type");

    assert_eq!(detect(None, &marker), None);

    for (content, kind) in [
        ("deb\n", Kind::Deb),
        ("rpm", Kind::Rpm),
        ("aur\n", Kind::Aur),
    ] {
        fs::write(&marker, content).unwrap();
        assert_eq!(detect(None, &marker), Some(kind));
    }

    assert_eq!(
        detect(Some("/home/a/DNS.AppImage".into()), &marker),
        Some(Kind::AppImage("/home/a/DNS.AppImage".into()))
    );
}

#[test]
fn aur_never_downloads() {
    let tools = FakeTools::default();

    assert_eq!(extension(&Kind::Aur), None);
    run(&tools, &Kind::Aur, &PathBuf::from("x")).unwrap();
    assert!(tools.calls.borrow().is_empty());
}

#[test]
fn appimage_keeps_a_custom_file_name() {
    let folder = scratch("appimage");
    let current = folder.join("My DNS.AppImage");
    let downloaded = folder.join("DNS-Changer-linux-x86_64-3.1.0.AppImage");
    fs::write(&current, "old").unwrap();
    fs::write(&downloaded, "new").unwrap();

    run(
        &FakeTools::default(),
        &Kind::AppImage(current.clone()),
        &downloaded,
    )
    .unwrap();

    assert_eq!(fs::read_to_string(&current).unwrap(), "new");
}

#[test]
fn a_deb_is_installed_with_apt() {
    let tools = FakeTools::default();

    run(&tools, &Kind::Deb, &PathBuf::from("/c/new.deb")).unwrap();

    assert_eq!(
        *tools.calls.borrow(),
        ["pkexec apt-get install -y /c/new.deb"]
    );
}

#[test]
fn an_rpm_is_installed_with_the_package_manager_there_is() {
    let tools = FakeTools::default();
    tools.fail("zypper --version", DnsError::Unsupported);

    run(&tools, &Kind::Rpm, &PathBuf::from("/c/new.rpm")).unwrap();

    assert_eq!(
        tools.calls.borrow().last().unwrap(),
        "pkexec dnf install -y /c/new.rpm"
    );
}
