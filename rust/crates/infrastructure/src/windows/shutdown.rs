use dnsc_core::error::DnsError;

use super::process::run_system;

pub fn schedule(seconds: u64) -> Result<(), DnsError> {
    run_system("shutdown.exe", &schedule_command(seconds))
}

pub fn cancel() -> Result<(), DnsError> {
    run_system("shutdown.exe", &["/a"])
}

fn schedule_command(seconds: u64) -> Vec<String> {
    vec![
        "/s".into(),
        "/t".into(),
        seconds.to_string(),
        "/c".into(),
        "Scheduled shutdown from DNS Changer".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutdown_arguments() {
        assert_eq!(
            schedule_command(90),
            [
                "/s",
                "/t",
                "90",
                "/c",
                "Scheduled shutdown from DNS Changer"
            ]
        );
    }
}
