//! The service under systemd.

use std::path::Path;
use std::process::ExitCode;

use dnsc_core::privileged::execute;
use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};
use dnsc_infrastructure::linux::network::LinuxNetwork;
use dnsc_infrastructure::linux::service_install;
use dnsc_infrastructure::linux::session::is_local_user;
use dnsc_infrastructure::linux::socket::{SOCKET_PATH, serve};
use dnsc_infrastructure::linux::tool::SystemTools;
use dnsc_infrastructure::protocol;

pub fn main() -> ExitCode {
    let command = std::env::args().nth(1);

    let result = match command.as_deref() {
        Some("run") => run(),
        Some("install") => install(),
        // Puts the DNS back, for a package being removed.
        Some("restore") => restore(),
        Some("uninstall") => restore()
            .and_then(|()| service_install::uninstall(SystemTools, Path::new("/")).map_err(text)),
        Some("version") => {
            println!("{}", protocol::VERSION);

            Ok(())
        }
        _ => Err("usage: dnsc-service install | uninstall | restore | version".into()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");

            ExitCode::FAILURE
        }
    }
}

fn gateway() -> LinuxDnsGateway<SystemTools> {
    LinuxDnsGateway::new(SystemTools, Paths::default())
}

fn install() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(text)?;

    service_install::install(SystemTools, Path::new("/"), &exe).map_err(text)
}

fn restore() -> Result<(), String> {
    gateway().restore().map_err(text)
}

fn run() -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(text)?;
    let dns = gateway();

    // systemd stops the service by ending the process.
    runtime
        .block_on(serve(
            Path::new(SOCKET_PATH),
            move |operation| execute(&operation, &dns, &LinuxNetwork),
            |uid| is_local_user(SystemTools, uid),
            std::future::pending(),
        ))
        .map_err(text)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
