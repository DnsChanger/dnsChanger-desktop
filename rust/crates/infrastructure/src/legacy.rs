//! The data file written by the Electron app (electron-store).

use std::net::IpAddr;

use dnsc_core::model::{AppData, InterfaceChoice, Server, Settings};
use serde::{Deserialize, Deserializer};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LegacyData {
    dns_list: Option<Vec<LegacyServer>>,
    settings: Option<LegacySettings>,
    default_server: Option<LegacyServer>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LegacyServer {
    #[serde(deserialize_with = "or_default")]
    key: String,

    #[serde(deserialize_with = "or_default")]
    name: String,

    #[serde(deserialize_with = "or_default")]
    servers: Vec<Option<String>>,

    #[serde(deserialize_with = "or_default")]
    avatar: String,

    #[serde(deserialize_with = "or_default")]
    rate: f64,

    #[serde(deserialize_with = "or_default")]
    tags: Vec<String>,

    #[serde(deserialize_with = "or_default")]
    is_pin: bool,
}

#[derive(Deserialize)]
struct LegacySettings {
    lng: Option<String>,

    #[serde(rename = "startUp")]
    start_up: Option<bool>,

    #[serde(rename = "autoUpdate")]
    auto_update: Option<bool>,

    minimize_tray: Option<bool>,

    use_analytic: Option<bool>,

    network_interface: Option<String>,
}

fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

pub(crate) fn import(legacy: LegacyData) -> AppData {
    let defaults = AppData::default();

    AppData {
        servers: legacy.dns_list.map_or(defaults.servers, |list| {
            list.into_iter().map(server).collect()
        }),
        settings: legacy.settings.map_or_else(Settings::default, settings),
        default_server: legacy.default_server.map(server),
        connected_adapter: None,
    }
}

fn settings(legacy: LegacySettings) -> Settings {
    let defaults = Settings::default();

    Settings {
        language: legacy.lng.unwrap_or(defaults.language),
        start_with_windows: legacy.start_up.unwrap_or(defaults.start_with_windows),
        auto_update: legacy.auto_update.unwrap_or(defaults.auto_update),
        minimize_to_tray: legacy.minimize_tray.unwrap_or(defaults.minimize_to_tray),
        use_analytics: legacy.use_analytic.unwrap_or(defaults.use_analytics),
        network_interface: legacy
            .network_interface
            .filter(|name| name != "Auto")
            .map_or(InterfaceChoice::Auto, InterfaceChoice::Named),
    }
}

fn server(legacy: LegacyServer) -> Server {
    let mut ipv4 = Vec::new();
    let mut ipv6 = Vec::new();

    for address in legacy
        .servers
        .iter()
        .flatten()
        .filter_map(|text| text.trim().parse().ok())
    {
        match address {
            IpAddr::V4(address) if !ipv4.contains(&address) => ipv4.push(address),
            IpAddr::V6(address) if !ipv6.contains(&address) => ipv6.push(address),
            _ => {}
        }
    }

    Server {
        key: legacy.key,
        name: legacy.name,
        ipv4,
        ipv6,
        doh: None,
        dot: None,
        avatar: legacy.avatar,
        rate: legacy.rate,
        tags: legacy.tags,
        pinned: legacy.is_pin,
    }
}
