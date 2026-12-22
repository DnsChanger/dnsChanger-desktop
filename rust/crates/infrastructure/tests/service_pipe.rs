#![cfg(windows)]

use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::time::Duration;

use dnsc_core::error::DnsError;
use dnsc_core::privileged::Operation;
use dnsc_infrastructure::windows::pipe::{SendError, send, serve};

/// A server on its own pipe whose handler fails for one adapter name.
fn start(tag: &str) -> String {
    let name = format!(r"\\.\pipe\dnsc-test-{tag}-{}", std::process::id());
    let pipe = name.clone();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let handler = |operation: Operation| match operation {
            Operation::ResetDns { adapter } if adapter == "gone" => Err(DnsError::AdapterNotFound),
            Operation::ResetDns { adapter } if adapter == "broken" => Err(DnsError::Os(87)),
            _ => Ok(()),
        };

        runtime
            .block_on(serve(&pipe, handler, std::future::pending()))
            .unwrap();
    });

    std::thread::sleep(Duration::from_millis(300));

    name
}

fn reset(adapter: &str) -> Operation {
    Operation::ResetDns {
        adapter: adapter.into(),
    }
}

fn connect_raw(pipe: &str) -> std::fs::File {
    // The one instance may still be busy with the previous client.
    for _ in 0..100 {
        let opened = std::fs::OpenOptions::new()
            .access_mode(0x0012_019B)
            .open(pipe);

        if let Ok(file) = opened {
            return file;
        }

        std::thread::sleep(Duration::from_millis(100));
    }

    panic!("the pipe stayed busy");
}

#[test]
fn operations_and_errors_cross_the_pipe() {
    let pipe = start("round-trip");
    let set = Operation::SetDns {
        adapter: "{eth}".into(),
        servers: vec!["9.9.9.9".parse().unwrap()],
    };

    assert_eq!(send(&pipe, &set, None), Ok(()));
    assert_eq!(send(&pipe, &Operation::Flush, None), Ok(()));
    assert_eq!(
        send(&pipe, &reset("gone"), None),
        Err(SendError::Dns(DnsError::AdapterNotFound))
    );
    assert_eq!(
        send(&pipe, &reset("broken"), None),
        Err(SendError::Dns(DnsError::Os(87)))
    );
}

#[test]
fn no_server_means_no_service() {
    let result = send(r"\\.\pipe\dnsc-test-nobody", &Operation::Flush, None);

    assert_eq!(result, Err(SendError::NoService));
}

#[test]
fn a_server_outside_the_trusted_session_is_refused() {
    let pipe = start("impostor");

    let result = send(&pipe, &Operation::Flush, Some(u32::MAX));

    assert_eq!(result, Err(SendError::NoService));
}

#[test]
fn bad_clients_do_not_stop_the_server() {
    let pipe = start("hostile");

    for bytes in [b"not json\n".to_vec(), vec![b'x'; 10_000]] {
        let _ = connect_raw(&pipe).write_all(&bytes);

        assert_eq!(send(&pipe, &Operation::Flush, None), Ok(()));
    }

    // Says nothing and holds the pipe: the server drops it after its time limit.
    let silent = connect_raw(&pipe);

    assert_eq!(send(&pipe, &Operation::Flush, None), Ok(()));
    drop(silent);
}
