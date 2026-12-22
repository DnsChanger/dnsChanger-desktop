use dnsc_core::error::DnsError;
use dnsc_infrastructure::protocol::Response;

#[test]
fn new_errors_survive_the_channel() {
    for error in [
        DnsError::Unsupported,
        DnsError::NotApplied,
        DnsError::AccessDenied,
        DnsError::Os(87),
    ] {
        let line = serde_json::to_string(&Response::from(Err(error))).unwrap();
        let back: Response = serde_json::from_str(&line).unwrap();

        assert_eq!(back.into_result(), Err(error));
    }
}

#[test]
fn errors_do_not_name_an_operating_system() {
    assert_eq!(DnsError::Os(5).to_string(), "system error 5");
}
