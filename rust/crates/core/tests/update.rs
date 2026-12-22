use dnsc_core::update::{Release, offered, parse};

/// What `scripts/release/latest-yml.mjs` writes.
const YML: &str = "version: 3.1.0
files:
  - url: DNS-Changer-win-x64-3.1.0.exe
    sha512: abc==
    size: 3
path: DNS-Changer-win-x64-3.1.0.exe
sha512: abc==
releaseDate: '2026-12-22T00:00:00.000Z'
";

fn release() -> Release {
    parse(YML).unwrap()
}

#[test]
fn reads_the_release_file() {
    assert_eq!(
        release(),
        Release {
            version: "3.1.0".into(),
            file: "DNS-Changer-win-x64-3.1.0.exe".into(),
            sha512: "abc==".into(),
            size: 3,
            staging: None,
        }
    );

    let staged = parse(&format!("{YML}stagingPercentage: 10\n")).unwrap();

    assert_eq!(staged.staging, Some(10));
}

#[test]
fn refuses_a_file_that_is_not_a_plain_installer_name() {
    for name in [
        "..\\evil.exe",
        "a/b.exe",
        "https://x/y.exe",
        "setup.msi",
        "",
    ] {
        let yml = YML.replace(
            "path: DNS-Changer-win-x64-3.1.0.exe",
            &format!("path: {name}"),
        );

        assert_eq!(parse(&yml), None, "{name}");
    }

    assert_eq!(parse("<html>not found</html>"), None);
}

#[test]
fn offers_only_newer_versions() {
    assert!(offered(&release(), "3.0.0", 0));
    assert!(offered(&release(), "3.0.9", 0));
    assert!(!offered(&release(), "3.1.0", 0));
    assert!(!offered(&release(), "3.10.0", 0));

    // The 2.3.x releases must never replace a 3.x install.
    let old = Release {
        version: "2.3.14".into(),
        ..release()
    };
    assert!(!offered(&old, "3.0.0", 0));
}

#[test]
fn a_staged_release_reaches_only_its_share() {
    let staged = Release {
        staging: Some(10),
        ..release()
    };

    assert!(offered(&staged, "3.0.0", 9));
    assert!(!offered(&staged, "3.0.0", 10));
}
