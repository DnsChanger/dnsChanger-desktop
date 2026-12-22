use std::fs;
use std::io::{ErrorKind, Write};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};

use dnsc_core::error::StoreError;
use dnsc_core::model::{AppData, InterfaceChoice, Server, Settings};
use dnsc_core::ports::AppDataRepository;
use serde::{Deserialize, Serialize};

use crate::legacy;

pub struct JsonAppDataRepository {
    path: PathBuf,
    legacy_path: PathBuf,
}

impl JsonAppDataRepository {
    pub fn new(path: PathBuf, legacy_path: PathBuf) -> Self {
        Self { path, legacy_path }
    }

    #[cfg(not(windows))]
    pub fn for_current_user() -> Result<Self, StoreError> {
        let folder = |name| std::env::var_os(name).map(PathBuf::from);

        let (path, legacy) = crate::linux::config_paths(folder("XDG_CONFIG_HOME"), folder("HOME"))
            .ok_or_else(|| StoreError::Read("HOME is not set".into()))?;

        Ok(Self::new(path, legacy))
    }

    #[cfg(windows)]
    pub fn for_current_user() -> Result<Self, StoreError> {
        let roaming = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| StoreError::Read("APPDATA is not set".into()))?;

        Ok(Self::new(
            roaming.join("com.dnschanger.desktop").join("app-data.json"),
            roaming
                .join("dnschanger")
                .join("dnsChangerStore_1.9.0.json"),
        ))
    }
}

impl AppDataRepository for JsonAppDataRepository {
    fn load(&self) -> Result<AppData, StoreError> {
        if let Some(text) = read(&self.path)? {
            let stored: StoredData = parse(&text)?;

            return Ok(stored.into());
        }

        match read(&self.legacy_path)? {
            Some(text) => Ok(legacy::import(parse(&text)?)),
            None => Ok(AppData::default()),
        }
    }

    fn save(&self, data: &AppData) -> Result<(), StoreError> {
        let text = serde_json::to_string_pretty(&StoredData::from(data)).map_err(write_error)?;
        let temporary = self.path.with_extension("json.tmp");

        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder).map_err(write_error)?;
        }

        let mut file = fs::File::create(&temporary).map_err(write_error)?;
        file.write_all(text.as_bytes()).map_err(write_error)?;
        file.sync_all().map_err(write_error)?;
        drop(file);

        fs::rename(&temporary, &self.path).map_err(write_error)
    }
}

fn read(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StoreError::Read(error.to_string())),
    }
}

fn parse<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, StoreError> {
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| StoreError::Corrupt(error.to_string()))
}

fn write_error(error: impl std::fmt::Display) -> StoreError {
    StoreError::Write(error.to_string())
}

#[derive(Serialize, Deserialize)]
struct StoredData {
    servers: Vec<StoredServer>,
    settings: StoredSettings,
    default_server: Option<StoredServer>,
    connected_adapter: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct StoredServer {
    key: String,
    name: String,
    ipv4: Vec<Ipv4Addr>,
    ipv6: Vec<Ipv6Addr>,
    doh: Option<String>,
    dot: Option<String>,
    avatar: String,
    rate: f64,
    tags: Vec<String>,
    pinned: bool,
}

#[derive(Serialize, Deserialize)]
struct StoredSettings {
    language: String,
    start_with_windows: bool,
    auto_update: bool,
    minimize_to_tray: bool,
    use_analytics: bool,
    network_interface: Option<String>,
}

impl From<&AppData> for StoredData {
    fn from(data: &AppData) -> Self {
        let settings = &data.settings;

        Self {
            servers: data.servers.iter().map(StoredServer::from).collect(),
            settings: StoredSettings {
                language: settings.language.clone(),
                start_with_windows: settings.start_with_windows,
                auto_update: settings.auto_update,
                minimize_to_tray: settings.minimize_to_tray,
                use_analytics: settings.use_analytics,
                network_interface: match &settings.network_interface {
                    InterfaceChoice::Auto => None,
                    InterfaceChoice::Named(name) => Some(name.clone()),
                },
            },
            default_server: data.default_server.as_ref().map(StoredServer::from),
            connected_adapter: data.connected_adapter.clone(),
        }
    }
}

impl From<StoredData> for AppData {
    fn from(stored: StoredData) -> Self {
        let settings = stored.settings;

        Self {
            servers: stored.servers.into_iter().map(Server::from).collect(),
            settings: Settings {
                language: settings.language,
                start_with_windows: settings.start_with_windows,
                auto_update: settings.auto_update,
                minimize_to_tray: settings.minimize_to_tray,
                use_analytics: settings.use_analytics,
                network_interface: settings
                    .network_interface
                    .map_or(InterfaceChoice::Auto, InterfaceChoice::Named),
            },
            default_server: stored.default_server.map(Server::from),
            connected_adapter: stored.connected_adapter,
        }
    }
}

impl From<&Server> for StoredServer {
    fn from(server: &Server) -> Self {
        let server = server.clone();

        Self {
            key: server.key,
            name: server.name,
            ipv4: server.ipv4,
            ipv6: server.ipv6,
            doh: server.doh,
            dot: server.dot,
            avatar: server.avatar,
            rate: server.rate,
            tags: server.tags,
            pinned: server.pinned,
        }
    }
}

impl From<StoredServer> for Server {
    fn from(stored: StoredServer) -> Self {
        Self {
            key: stored.key,
            name: stored.name,
            ipv4: stored.ipv4,
            ipv6: stored.ipv6,
            doh: stored.doh,
            dot: stored.dot,
            avatar: stored.avatar,
            rate: stored.rate,
            tags: stored.tags,
            pinned: stored.pinned,
        }
    }
}
