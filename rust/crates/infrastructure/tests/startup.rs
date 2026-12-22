#![cfg(windows)]

use std::path::Path;

use dnsc_infrastructure::windows::Startup;

#[test]
fn registers_and_removes_the_app() {
    // A throwaway key: the real Run key is never touched.
    let key = format!(r"Software\dnsc-test-{}", std::process::id());
    let startup = Startup::with_key(&key);

    assert_eq!(startup.command(), None);
    assert_eq!(startup.disable(), Ok(()));

    let exe = Path::new(r"C:\Program Files\DNS Changer\app.exe");
    assert_eq!(startup.enable(exe), Ok(()));
    assert_eq!(
        startup.command().as_deref(),
        Some(r#""C:\Program Files\DNS Changer\app.exe" --startup"#)
    );

    assert_eq!(startup.disable(), Ok(()));
    assert_eq!(startup.command(), None);

    // 2.3.x registered itself under its app id.
    let reg = |args: &[&str]| {
        std::process::Command::new("reg")
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    };
    let full = format!(r"HKCU\{key}");
    let old = [
        "com.dnschanger.desktop",
        "dnschanger",
        "electron.app.dnschanger",
    ];

    for name in old {
        assert!(reg(&["add", &full, "/v", name, "/d", "old"]));
    }

    assert_eq!(startup.remove_legacy(), Ok(()));

    for name in old {
        assert!(!reg(&["query", &full, "/v", name]), "{name}");
    }

    let _ = std::process::Command::new("reg")
        .args(["delete", &format!(r"HKCU\{key}"), "/f"])
        .output();
}
