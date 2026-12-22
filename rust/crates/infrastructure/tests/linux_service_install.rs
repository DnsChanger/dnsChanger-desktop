mod common;

use std::fs;

use common::{FakeTools, scratch};
use dnsc_infrastructure::linux::service_install::{install, uninstall};

#[test]
fn install_copies_the_service_and_starts_it() {
    let tools = FakeTools::default();
    let root = scratch("install");
    let exe = root.join("from-the-appimage");
    fs::write(&exe, "program").unwrap();

    install(&tools, &root, &exe).unwrap();

    assert_eq!(
        fs::read_to_string(root.join("usr/local/lib/dnschanger/dnsc-service")).unwrap(),
        "program"
    );
    let unit = fs::read_to_string(root.join("etc/systemd/system/dnschanger.service")).unwrap();
    assert!(unit.contains("\nExecStart=/usr/local/lib/dnschanger/dnsc-service run\n"));
    assert_eq!(
        *tools.calls.borrow(),
        [
            "systemctl daemon-reload",
            "systemctl enable dnschanger.service",
            "systemctl restart dnschanger.service",
        ]
    );
}

#[test]
fn uninstall_removes_only_what_install_added() {
    let tools = FakeTools::default();
    let root = scratch("uninstall");
    let exe = root.join("service");
    fs::write(&exe, "program").unwrap();
    let packaged = root.join("usr/lib/systemd/system/dnschanger.service");
    fs::create_dir_all(packaged.parent().unwrap()).unwrap();
    fs::write(&packaged, "unit").unwrap();
    install(&tools, &root, &exe).unwrap();

    uninstall(&tools, &root).unwrap();

    assert!(!root.join("etc/systemd/system/dnschanger.service").exists());
    assert!(!root.join("usr/local/lib/dnschanger").exists());
    assert!(packaged.exists());
}
