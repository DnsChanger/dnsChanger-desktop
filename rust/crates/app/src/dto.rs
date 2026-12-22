//! The JSON shapes the React screens were written against.

use std::net::Ipv4Addr;

use dnsc_core::model::{InterfaceChoice, NewServer, Server, Settings};
use dnsc_core::network::Interface;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerDto {
    pub key: String,
    pub name: String,
    pub servers: Vec<String>,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub rate: f64,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub is_pin: bool,
}

impl From<&Server> for ServerDto {
    fn from(server: &Server) -> Self {
        Self {
            key: server.key.clone(),
            name: server.name.clone(),
            servers: server.ipv4.iter().map(Ipv4Addr::to_string).collect(),
            avatar: server.avatar.clone(),
            rate: server.rate,
            tags: server.tags.clone(),
            is_pin: server.pinned,
        }
    }
}

impl From<ServerDto> for Server {
    fn from(dto: ServerDto) -> Self {
        Self {
            key: dto.key,
            name: dto.name,
            ipv4: addresses(dto.servers.iter().map(String::as_str)),
            ipv6: Vec::new(),
            doh: None,
            dot: None,
            avatar: dto.avatar,
            rate: dto.rate,
            tags: dto.tags,
            pinned: dto.is_pin,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct SettingsDto {
    pub lng: String,
    #[serde(rename = "startUp")]
    pub start_up: bool,
    #[serde(rename = "autoUpdate")]
    pub auto_update: bool,
    pub minimize_tray: bool,
    pub network_interface: String,
    #[serde(default = "yes")]
    pub use_analytic: bool,
}

impl From<&Settings> for SettingsDto {
    fn from(settings: &Settings) -> Self {
        Self {
            lng: settings.language.clone(),
            start_up: settings.start_with_windows,
            auto_update: settings.auto_update,
            minimize_tray: settings.minimize_to_tray,
            network_interface: match &settings.network_interface {
                InterfaceChoice::Auto => "Auto".into(),
                InterfaceChoice::Named(name) => name.clone(),
            },
            use_analytic: settings.use_analytics,
        }
    }
}

impl From<SettingsDto> for Settings {
    fn from(dto: SettingsDto) -> Self {
        Self {
            language: dto.lng,
            start_with_windows: dto.start_up,
            auto_update: dto.auto_update,
            minimize_to_tray: dto.minimize_tray,
            use_analytics: dto.use_analytic,
            network_interface: match dto.network_interface.as_str() {
                "" | "Auto" => InterfaceChoice::Auto,
                _ => InterfaceChoice::Named(dto.network_interface),
            },
        }
    }
}

/// What the add form and Explore send. The form sends null or "" for a missing address.
#[derive(Deserialize)]
pub struct NewServerDto {
    pub key: Option<String>,
    pub name: String,
    pub servers: Vec<Option<String>>,
    pub avatar: Option<String>,
    pub rate: Option<f64>,
    pub tags: Option<Vec<String>>,
}

impl From<NewServerDto> for NewServer {
    fn from(dto: NewServerDto) -> Self {
        let mut addresses = dto.servers.into_iter().map(Option::unwrap_or_default);

        Self {
            key: dto.key,
            name: dto.name,
            primary: addresses.next().unwrap_or_default(),
            secondary: addresses.next().filter(|text| !text.is_empty()),
            avatar: dto.avatar.unwrap_or_default(),
            rate: dto.rate.unwrap_or_default(),
            tags: dto.tags.unwrap_or_default(),
        }
    }
}

/// The server applied after disconnecting.
pub fn default_server(dto: &NewServerDto) -> Server {
    Server {
        key: "default".into(),
        name: "default".into(),
        ipv4: addresses(dto.servers.iter().flatten().map(String::as_str)),
        ipv6: Vec::new(),
        doh: None,
        dot: None,
        avatar: String::new(),
        rate: 0.0,
        tags: Vec::new(),
        pinned: false,
    }
}

#[derive(Serialize)]
pub struct InterfaceDto {
    name: String,
    #[serde(rename = "type")]
    kind: &'static str,
    ip_address: Option<String>,
    mac_address: Option<String>,
    netmask: Option<String>,
    gateway_ip: Option<String>,
    admin_state: &'static str,
    connection_state: &'static str,
    vendor: &'static str,
    model: &'static str,
}

impl From<Interface> for InterfaceDto {
    fn from(interface: Interface) -> Self {
        Self {
            name: interface.name,
            kind: match interface.kind {
                dnsc_core::model::AdapterKind::Wired => "Wired",
                dnsc_core::model::AdapterKind::Wireless => "Wireless",
                dnsc_core::model::AdapterKind::Other => "Virtual",
            },
            ip_address: interface.ipv4.map(|address| address.to_string()),
            mac_address: interface.mac,
            netmask: None,
            gateway_ip: None,
            admin_state: if interface.enabled {
                "Enabled"
            } else {
                "Disabled"
            },
            connection_state: if interface.connected {
                "Connected"
            } else {
                "Disconnected"
            },
            vendor: "Unknown",
            model: "Unknown",
        }
    }
}

fn addresses<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<Ipv4Addr> {
    texts.filter_map(|text| text.trim().parse().ok()).collect()
}

fn yes() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use dnsc_core::model::{AppData, InterfaceChoice};
    use serde_json::json;

    use super::*;

    #[test]
    fn servers_keep_the_electron_shape() {
        let shecan = &AppData::default().servers[0];

        assert_eq!(
            serde_json::to_value(ServerDto::from(shecan)).unwrap(),
            json!({
                "key": "SHECAN", "name": "Shecan",
                "servers": ["178.22.122.100", "185.51.200.2"],
                "avatar": "shecan.png", "rate": 10.0,
                "tags": ["Gaming", "Web", "Ai"], "isPin": false
            })
        );
    }

    #[test]
    fn settings_round_trip_in_the_electron_shape() {
        let shape = json!({
            "lng": "fa", "startUp": false, "autoUpdate": false, "minimize_tray": true,
            "network_interface": "Ethernet", "use_analytic": false
        });
        let dto: SettingsDto = serde_json::from_value(shape.clone()).unwrap();
        let settings = dnsc_core::model::Settings::from(dto);

        assert_eq!(
            settings.network_interface,
            InterfaceChoice::Named("Ethernet".into())
        );
        assert_eq!(
            serde_json::to_value(SettingsDto::from(&settings)).unwrap(),
            shape
        );
    }

    #[test]
    fn an_empty_second_address_is_accepted() {
        let dto: NewServerDto =
            serde_json::from_value(json!({ "name": "x", "servers": ["9.9.9.9", null] })).unwrap();
        let new = dnsc_core::model::NewServer::from(dto);

        assert_eq!((new.primary.as_str(), new.secondary), ("9.9.9.9", None));
    }

    #[test]
    fn the_default_server_keeps_only_valid_addresses() {
        let dto: NewServerDto =
            serde_json::from_value(json!({ "name": "default", "servers": ["1.2.3.4", ""] }))
                .unwrap();

        assert_eq!(default_server(&dto).ipv4, [Ipv4Addr::new(1, 2, 3, 4)]);
    }
}
