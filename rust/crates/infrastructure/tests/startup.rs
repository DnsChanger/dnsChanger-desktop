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

    let _ = std::process::Command::new("reg")
        .args(["delete", &format!(r"HKCU\{key}"), "/f"])
        .output();
}
