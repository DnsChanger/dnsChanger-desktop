use std::fs;

/// Mock mode is only safe if nothing reaches the system from outside `platform.rs`.
#[test]
fn only_platform_reaches_the_system() {
    let banned = [
        "WindowsDnsGateway",
        "WindowsNetwork",
        "LinuxDnsGateway",
        "LinuxNetwork",
        "UnixChannel",
        "linux::shutdown",
        "Startup::",
        "windows::shutdown",
        "windows::interfaces",
        "set_interface_enabled",
        "JsonAppDataRepository::for_current_user",
    ];

    for entry in fs::read_dir("src").unwrap() {
        let path = entry.unwrap().path();

        if path.ends_with("platform.rs") {
            continue;
        }

        let text = fs::read_to_string(&path).unwrap();

        for name in banned {
            assert!(!text.contains(name), "{} uses {name}", path.display());
        }
    }
}
