use dnsc_core::error::DnsError;
use dnsc_core::network::Interface;
use serde::Deserialize;

use super::adapters::{kind_of, list_adapters};
use super::process::{run_system, system_output};

/// Disabled adapters are only visible to `Get-NetAdapter`; its JSON is not localized.
const QUERY: &str = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
    Get-NetAdapter | Select-Object Name, \
    @{n='AdminStatus';e={[int]$_.AdminStatus}}, \
    @{n='MediaConnectionState';e={[int]$_.MediaConnectionState}}, \
    InterfaceType, @{n='Hardware';e={[bool]$_.HardwareInterface}}, MacAddress | \
    ConvertTo-Json -Compress";

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Row {
    name: String,
    admin_status: u32,
    media_connection_state: u32,
    interface_type: u32,
    hardware: bool,
    mac_address: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Rows {
    One(Box<Row>),
    Many(Vec<Row>),
}

pub fn interfaces() -> Result<Vec<Interface>, DnsError> {
    let output = system_output(
        r"WindowsPowerShell\v1.0\powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", QUERY],
    )?;
    let mut list = parse(&output)?;
    let addresses = list_adapters()?;

    for interface in &mut list {
        interface.ipv4 = addresses
            .iter()
            .find(|adapter| adapter.name == interface.name)
            .and_then(|adapter| adapter.ipv4);
    }

    Ok(list)
}

pub fn set_interface_enabled(name: &str, enabled: bool) -> Result<(), DnsError> {
    run_system("netsh.exe", &toggle_command(name, enabled))
}

fn toggle_command(name: &str, enabled: bool) -> Vec<String> {
    let state = if enabled { "enabled" } else { "disabled" };

    vec![
        "interface".into(),
        "set".into(),
        "interface".into(),
        format!("name={name}"),
        format!("admin={state}"),
    ]
}

fn parse(json: &str) -> Result<Vec<Interface>, DnsError> {
    let json = json.trim_start_matches('\u{feff}').trim();

    if json.is_empty() {
        return Ok(Vec::new());
    }

    let rows = match serde_json::from_str(json).map_err(|_| DnsError::Os(0))? {
        Rows::One(row) => vec![*row],
        Rows::Many(rows) => rows,
    };

    Ok(rows
        .into_iter()
        .map(|row| Interface {
            name: row.name,
            kind: kind_of(row.interface_type, row.hardware),
            enabled: row.admin_status == 1,
            connected: row.media_connection_state == 1,
            ipv4: None,
            mac: row.mac_address.filter(|mac| !mac.is_empty()),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use dnsc_core::model::AdapterKind;

    use super::*;

    const ONE: &str = r#"{"Name":"Ethernet","AdminStatus":1,"MediaConnectionState":1,"InterfaceType":6,"Hardware":true,"MacAddress":"AA-BB-CC-00-11-22"}"#;
    const LIST: &str = r#"[{"Name":"وای‌فای","AdminStatus":2,"MediaConnectionState":2,"InterfaceType":71,"Hardware":true,"MacAddress":null},
        {"Name":"VPN","AdminStatus":1,"MediaConnectionState":1,"InterfaceType":53,"Hardware":false,"MacAddress":""}]"#;

    #[test]
    fn reads_one_adapter() {
        let list = parse(ONE).unwrap();

        assert_eq!(list.len(), 1);
        assert!(list[0].enabled && list[0].connected);
        assert_eq!(list[0].kind, AdapterKind::Wired);
        assert_eq!(list[0].mac.as_deref(), Some("AA-BB-CC-00-11-22"));
    }

    #[test]
    fn reads_a_list_with_disabled_adapters() {
        let list = parse(LIST).unwrap();

        assert_eq!(list[0].name, "وای‌فای");
        assert!(!list[0].enabled && !list[0].connected);
        assert_eq!(list[0].kind, AdapterKind::Wireless);
        assert_eq!(list[1].kind, AdapterKind::Other);
        assert_eq!(list[1].mac, None);
        assert!(parse("").unwrap().is_empty());
    }

    #[test]
    fn netsh_toggles_by_name() {
        assert_eq!(
            toggle_command("Wi-Fi 2", false),
            [
                "interface",
                "set",
                "interface",
                "name=Wi-Fi 2",
                "admin=disabled"
            ]
        );
    }
}
