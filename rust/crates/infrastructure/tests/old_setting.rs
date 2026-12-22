use std::path::PathBuf;

use dnsc_infrastructure::old_app::set_auto_update;

fn file(text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dnsc-old-{}.json", uuid::Uuid::new_v4()));
    std::fs::write(&path, text).unwrap();

    path
}

const DATA: &str = "{\n\t\"dnsList\": [{ \"name\": \"autoUpdate true\" }],\n\t\"settings\": {\n\t\t\"autoUpdate\": true,\n\t\t\"startUp\": true\n\t}\n}";

#[test]
fn changes_only_the_auto_update_setting_and_can_put_it_back() {
    let path = file(DATA);

    set_auto_update(&path, false).unwrap();

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        DATA.replace("\"autoUpdate\": true", "\"autoUpdate\": false")
    );

    set_auto_update(&path, true).unwrap();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), DATA);
}

#[test]
fn leaves_a_file_without_the_setting_alone() {
    for text in ["{}", "{\"autoUpdate\": 1}", "not json"] {
        let path = file(text);

        set_auto_update(&path, false).unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }
}

#[test]
fn a_missing_file_is_not_an_error() {
    let path = std::env::temp_dir().join("dnsc-old-missing.json");

    assert!(set_auto_update(&path, false).is_ok());
    assert!(!path.exists());
}
