#[cfg(windows)]
mod host;
#[cfg(windows)]
mod install;

#[cfg(windows)]
const SERVICE_NAME: &str = "DnsChangerService";

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let result = match std::env::args().nth(1).as_deref() {
        Some("install") => install::install(),
        Some("uninstall") => install::uninstall(),
        Some("stop") => install::stop(),
        Some("run") => host::run(),
        _ => Err("usage: dnsc-service install | stop | uninstall".into()),
    };

    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");

            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Only Windows is supported so far");
}
