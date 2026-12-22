use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;

use dnsc_core::update::Release;
use dnsc_infrastructure::update::{bucket, download};

const SHA512_OF_ABC: &str =
    "3a81oZNherrMQXNJriBBMRLm+k6JqX6iCp7u5ktV05ohkpkqJ0/BqDa6PCOj/uu9RU1EI2Q86A4qmslPpUyknw==";

fn folder() -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dnsc-update-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).unwrap();

    folder
}

/// Answers one request with `body`.
fn serve(body: &'static [u8]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 2048]);
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(body);
    });

    format!("http://{address}")
}

fn release() -> Release {
    Release {
        version: "3.1.0".into(),
        file: "setup.exe".into(),
        sha512: SHA512_OF_ABC.into(),
        size: 3,
        staging: None,
    }
}

#[test]
fn saves_an_installer_that_matches() {
    let folder = folder();

    let path = download(&serve(b"abc"), &release(), &folder).unwrap();

    assert_eq!(std::fs::read(path).unwrap(), b"abc");
}

#[test]
fn keeps_nothing_that_does_not_match() {
    for body in [b"abd".as_slice(), b"abcd"] {
        let folder = folder();

        assert!(download(&serve(body), &release(), &folder).is_err());
        assert!(!folder.join("setup.exe").exists());
    }
}

#[test]
fn an_install_keeps_its_place_in_a_staged_rollout() {
    let folder = folder();

    let first = bucket(&folder);

    assert!(first < 100);
    assert_eq!(bucket(&folder), first);
}
