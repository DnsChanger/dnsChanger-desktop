//! Changes the Windows proxy setting, so it only runs on a throwaway CI machine:
//! `cargo test -p dnsc-infrastructure --test system_proxy -- --ignored`

#![cfg(windows)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";

fn reg(args: &[&str]) {
    assert!(Command::new("reg").args(args).status().unwrap().success());
}

#[test]
#[ignore]
fn requests_go_through_the_windows_proxy() {
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();

    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 2048]);
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nproxied");
    });

    reg(&["add", KEY, "/v", "ProxyServer", "/d", &address, "/f"]);
    reg(&[
        "add",
        KEY,
        "/v",
        "ProxyEnable",
        "/t",
        "REG_DWORD",
        "/d",
        "1",
        "/f",
    ]);

    let text = dnsc_infrastructure::http::get_text("http://dnschanger.invalid/");

    reg(&[
        "add",
        KEY,
        "/v",
        "ProxyEnable",
        "/t",
        "REG_DWORD",
        "/d",
        "0",
        "/f",
    ]);

    assert_eq!(text.as_deref(), Ok("proxied"));
}
