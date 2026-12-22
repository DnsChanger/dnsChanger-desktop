//! Developer tool that exercises the whole path without the UI.

#[cfg(any(windows, target_os = "linux"))]
fn main() -> std::process::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();

    match run(&arguments) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");

            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn run(arguments: &[String]) -> Result<(), String> {
    use dnsc_core::ports::DnsGateway;
    use dnsc_core::service::DnsService;
    use dnsc_infrastructure::JsonAppDataRepository;

    let repository = JsonAppDataRepository::for_current_user().map_err(text)?;
    let service = DnsService::new(gateway(), repository);
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();

    match words.as_slice() {
        ["adapters"] => {
            for adapter in gateway().adapters().map_err(text)? {
                println!("{adapter:?}");
            }
        }
        ["status"] => println!("{:?}", service.status().map_err(text)?),
        ["connect", key] => service.connect(key).map_err(text)?,
        ["disconnect"] => service.disconnect().map_err(text)?,
        ["flush"] => service.flush().map_err(text)?,
        _ => {
            return Err(
                "usage: dnsc adapters | status | connect <key> | disconnect | flush".into(),
            );
        }
    }

    Ok(())
}

#[cfg(windows)]
fn gateway() -> dnsc_infrastructure::windows::WindowsDnsGateway {
    dnsc_infrastructure::windows::WindowsDnsGateway::new()
}

#[cfg(target_os = "linux")]
fn gateway() -> dnsc_infrastructure::linux::gateway::LinuxDnsGateway<
    dnsc_infrastructure::linux::tool::SystemTools,
> {
    use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};
    use dnsc_infrastructure::linux::tool::SystemTools;

    LinuxDnsGateway::new(SystemTools, Paths::default())
}

#[cfg(any(windows, target_os = "linux"))]
fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("This system is not supported yet");
}
