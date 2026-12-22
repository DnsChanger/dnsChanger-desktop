mod common;

#[test]
fn core_does_not_touch_the_os() {
    for (path, text) in common::rust_sources("src") {
        for banned in ["windows_sys", "std::fs", "std::process"] {
            assert!(!text.contains(banned), "{path} uses {banned}");
        }
    }

    assert!(!include_str!("../Cargo.toml").contains("windows-sys"));
}
