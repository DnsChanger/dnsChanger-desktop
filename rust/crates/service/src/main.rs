#[cfg(windows)]
mod host;
#[cfg(windows)]
mod install;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(windows)]
const SERVICE_NAME: &str = "DnsChangerService";

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let command = arguments.next();

    let result = match command.as_ref().and_then(|command| command.to_str()) {
        Some("install") => install::install(),
        Some("uninstall") => install::uninstall(),
        Some("stop") => install::stop(),
        Some("run") => host::run(),
        // For the installer: whether the 2.3.x app updates itself.
        Some(switch @ ("old-updates-on" | "old-updates-off")) => match arguments.next() {
            Some(file) => dnsc_infrastructure::old_app::set_auto_update(
                std::path::Path::new(&file),
                switch == "old-updates-on",
            )
            .map_err(|error| error.to_string()),
            None => Err("the data file is missing".into()),
        },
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

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::main()
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("This system is not supported yet");
}
