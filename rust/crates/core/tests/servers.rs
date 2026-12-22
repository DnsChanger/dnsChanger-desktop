use std::net::Ipv4Addr;

use dnsc_core::error::ValidationError::{self, *};
use dnsc_core::model::{AppData, InterfaceChoice, NewServer};
use dnsc_core::servers::{add_server, delete_server, toggle_pin};

fn input(primary: &str, secondary: Option<&str>) -> NewServer {
    NewServer {
        key: None,
        name: "Test".into(),
        primary: primary.into(),
        secondary: secondary.map(Into::into),
        avatar: String::new(),
        rate: 0.0,
        tags: Vec::new(),
    }
}

#[test]
fn defaults_match_the_electron_app() {
    let data = AppData::default();
    let keys: Vec<&str> = data
        .servers
        .iter()
        .map(|server| server.key.as_str())
        .collect();

    assert_eq!(keys, ["SHECAN", "ELECTRO", "RADAR_GAME", "ClOUD_FLARE"]);
    assert_eq!(data.settings.language, "eng");
    assert_eq!(data.settings.network_interface, InterfaceChoice::Auto);
    assert!(data.settings.auto_update);
    assert!(data.settings.use_analytics);
    assert!(!data.settings.start_with_windows);
    assert!(!data.settings.minimize_to_tray);
    assert!(data.default_server.is_none());
}

#[test]
fn rejects_bad_addresses() {
    let mut data = AppData::default();
    let cases: [(&str, Option<&str>, ValidationError); 4] = [
        ("", None, MissingPrimary),
        ("1.1.1", None, InvalidPrimary),
        ("1.1.1.1", Some("x"), InvalidSecondary),
        ("1.1.1.1", Some("1.1.1.1"), DuplicateAddresses),
    ];

    for (primary, secondary, expected) in cases {
        let error = add_server(&mut data, input(primary, secondary)).unwrap_err();

        assert_eq!(error, expected);
    }

    assert_eq!(data.servers.len(), 4);
}

#[test]
fn one_address_is_enough() {
    let server = add_server(&mut AppData::default(), input(" 9.9.9.9 ", Some(""))).unwrap();

    assert_eq!(server.ipv4, [Ipv4Addr::new(9, 9, 9, 9)]);
}

#[test]
fn a_taken_key_gets_a_new_one() {
    let mut data = AppData::default();
    let mut new = input("9.9.9.9", None);
    new.key = Some("SHECAN".into());

    assert_ne!(add_server(&mut data, new).unwrap().key, "SHECAN");
}

#[test]
fn delete_and_pin_target_one_server() {
    let mut data = AppData::default();

    assert!(toggle_pin(&mut data, "SHECAN"));
    delete_server(&mut data, "ELECTRO");

    assert_eq!(data.servers.len(), 3);
    assert_eq!(
        data.servers.iter().filter(|server| server.pinned).count(),
        1
    );
}

#[test]
fn rating_tags_and_picture_are_kept() {
    let mut new = input("9.9.9.9", None);
    new.rate = 8.0;
    new.tags = vec!["Web".into()];
    new.avatar = "quad.png".into();

    let server = add_server(&mut AppData::default(), new).unwrap();

    assert_eq!((server.rate, server.avatar.as_str()), (8.0, "quad.png"));
    assert_eq!(server.tags, ["Web"]);
}
