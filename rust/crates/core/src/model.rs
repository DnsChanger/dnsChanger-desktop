use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq)]
pub struct Server {
    pub key: String,
    pub name: String,
    pub ipv4: Vec<Ipv4Addr>,
    pub ipv6: Vec<Ipv6Addr>,
    pub doh: Option<String>,
    pub dot: Option<String>,
    pub avatar: String,
    pub rate: f64,
    pub tags: Vec<String>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum InterfaceChoice {
    #[default]
    Auto,
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub language: String,
    pub start_with_windows: bool,
    pub auto_update: bool,
    pub minimize_to_tray: bool,
    pub use_analytics: bool,
    pub network_interface: InterfaceChoice,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "eng".into(),
            start_with_windows: false,
            auto_update: true,
            minimize_to_tray: false,
            use_analytics: true,
            network_interface: InterfaceChoice::Auto,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppData {
    pub servers: Vec<Server>,
    pub settings: Settings,
    pub default_server: Option<Server>,
    pub connected_adapter: Option<String>,
}

impl Default for AppData {
    fn default() -> Self {
        const GAMING: &[&str] = &["Gaming", "Web", "Ai"];

        Self {
            servers: vec![
                bundled(
                    "SHECAN",
                    "Shecan",
                    [[178, 22, 122, 100], [185, 51, 200, 2]],
                    "shecan.png",
                    10.0,
                    GAMING,
                ),
                bundled(
                    "ELECTRO",
                    "Electro Team",
                    [[78, 157, 42, 100], [78, 157, 42, 101]],
                    "electro.png",
                    9.0,
                    GAMING,
                ),
                bundled(
                    "RADAR_GAME",
                    "Radar game",
                    [[10, 202, 10, 10], [10, 202, 10, 11]],
                    "radar.png",
                    5.0,
                    &["Gaming"],
                ),
                bundled(
                    "ClOUD_FLARE",
                    "Cloudflare",
                    [[1, 1, 1, 1], [1, 0, 0, 1]],
                    "cloudflare.png",
                    0.0,
                    &["Web"],
                ),
            ],
            settings: Settings::default(),
            default_server: None,
            connected_adapter: None,
        }
    }
}

fn bundled(
    key: &str,
    name: &str,
    addresses: [[u8; 4]; 2],
    avatar: &str,
    rate: f64,
    tags: &[&str],
) -> Server {
    Server {
        key: key.into(),
        name: name.into(),
        ipv4: addresses.map(Ipv4Addr::from).to_vec(),
        ipv6: Vec::new(),
        doh: None,
        dot: None,
        avatar: avatar.into(),
        rate,
        tags: tags.iter().map(|tag| tag.to_string()).collect(),
        pinned: false,
    }
}

#[derive(Debug, Clone)]
pub struct NewServer {
    pub key: Option<String>,
    pub name: String,
    pub primary: String,
    pub secondary: Option<String>,
    pub avatar: String,
    pub rate: f64,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterKind {
    Wired,
    Wireless,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub id: String,
    pub name: String,
    pub kind: AdapterKind,
    pub up: bool,
    pub has_gateway: bool,
    pub metric: u32,
    pub ipv4: Option<Ipv4Addr>,
}
