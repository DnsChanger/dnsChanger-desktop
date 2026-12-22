//! Everything that changes the computer, chosen here: real, or in mock mode pretend.

pub use imp::{
    System, cancel_shutdown, prepare_changes, register_startup, repository, schedule_shutdown,
    system, update,
};
pub use os::{can_hide_to_tray, open_path, open_url, ping};

/// What changes nothing, so mock mode uses it too.
#[cfg(windows)]
mod os {
    use std::net::Ipv4Addr;

    use tauri::AppHandle;
    use tauri_plugin_opener::OpenerExt;

    pub fn ping(address: Ipv4Addr) -> Option<u32> {
        dnsc_infrastructure::windows::ping(address)
    }

    pub fn open_url(app: &AppHandle, url: String) -> Result<(), String> {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|error| error.to_string())
    }

    pub fn open_path(app: &AppHandle, path: String) -> Result<(), String> {
        app.opener()
            .open_path(path, None::<&str>)
            .map_err(|error| error.to_string())
    }

    pub fn can_hide_to_tray() -> bool {
        true
    }
}

#[cfg(target_os = "linux")]
mod os {
    use std::net::Ipv4Addr;

    use dnsc_infrastructure::linux::desktop;
    use dnsc_infrastructure::linux::tool::SystemTools;
    use tauri::AppHandle;

    pub fn ping(address: Ipv4Addr) -> Option<u32> {
        dnsc_infrastructure::linux::ping::ping(SystemTools, address)
    }

    pub fn open_url(_app: &AppHandle, url: String) -> Result<(), String> {
        desktop::open(&url).map_err(|error| error.to_string())
    }

    pub fn open_path(_app: &AppHandle, path: String) -> Result<(), String> {
        desktop::open(&path).map_err(|error| error.to_string())
    }

    pub fn can_hide_to_tray() -> bool {
        desktop::has_tray()
    }
}

#[cfg(all(windows, not(feature = "mock")))]
mod imp {
    use std::path::PathBuf;

    use dnsc_core::error::{DnsError, StoreError};
    use dnsc_core::update::offered;
    use dnsc_infrastructure::JsonAppDataRepository;
    use dnsc_infrastructure::routed::Routed;
    use dnsc_infrastructure::update;
    use dnsc_infrastructure::windows::pipe::{PIPE_NAME, PipeChannel, SERVICE_SESSION};
    use dnsc_infrastructure::windows::{
        Startup, WindowsDnsGateway, WindowsNetwork, installer, shutdown,
    };

    /// Windows as the app changes it: through the service when one is running.
    pub type System = Routed<WindowsDnsGateway, WindowsNetwork, PipeChannel>;

    pub fn system() -> System {
        Routed::new(
            WindowsDnsGateway::new(),
            WindowsNetwork,
            PipeChannel::new(PIPE_NAME, Some(SERVICE_SESSION)),
        )
    }

    pub fn repository() -> Result<JsonAppDataRepository, StoreError> {
        JsonAppDataRepository::for_current_user()
    }

    /// The installer already put the service in place.
    pub fn prepare_changes() -> Result<(), DnsError> {
        Ok(())
    }

    pub fn schedule_shutdown(seconds: u64) -> Result<(), DnsError> {
        shutdown::schedule(seconds)
    }

    pub fn cancel_shutdown() {
        // Fails when nothing was scheduled, which is the state being asked for.
        let _ = shutdown::cancel();
    }

    pub fn register_startup(enabled: bool) -> Result<(), String> {
        let startup = Startup::for_current_user();
        startup.remove_legacy().map_err(|error| error.to_string())?;

        let result = if enabled {
            let exe = std::env::current_exe().map_err(|error| error.to_string())?;

            startup.enable(&exe)
        } else {
            startup.disable()
        };

        result.map_err(|error| error.to_string())
    }

    /// Starts the installer of a newer release, if there is one. `declined` holds a version
    /// Windows refused to start, so the user is not asked about it again until a restart.
    pub fn update(declined: &mut Option<String>) -> Result<(), String> {
        let release = update::latest(update::FEED, "latest.yml", ".exe")?;

        let local = std::env::var_os("LOCALAPPDATA").ok_or("no local app data folder")?;
        let folder = PathBuf::from(local).join("com.dnschanger.desktop");

        if !offered(&release, env!("CARGO_PKG_VERSION"), update::bucket(&folder))
            || declined.as_deref() == Some(release.version.as_str())
        {
            return Ok(());
        }

        let installer = update::download(update::FEED, &release, &folder.join("updates"))?;

        // The installer closes this app and starts the new one.
        installer::run(&installer, "/UPDATE --updated --force-run")
            .inspect_err(|_| *declined = Some(release.version))
    }
}

#[cfg(all(target_os = "linux", not(feature = "mock")))]
mod imp {
    use std::path::{Path, PathBuf};

    use dnsc_core::error::{DnsError, StoreError};
    use dnsc_core::update::offered;
    use dnsc_infrastructure::linux::appimage_service;
    use dnsc_infrastructure::linux::gateway::{LinuxDnsGateway, Paths};
    use dnsc_infrastructure::linux::installer;
    use dnsc_infrastructure::linux::network::LinuxNetwork;
    use dnsc_infrastructure::linux::shutdown;
    use dnsc_infrastructure::linux::socket::{SOCKET_PATH, UnixChannel};
    use dnsc_infrastructure::linux::startup::{self, Startup};
    use dnsc_infrastructure::linux::tool::SystemTools;
    use dnsc_infrastructure::routed::Routed;
    use dnsc_infrastructure::{JsonAppDataRepository, protocol, update};

    /// Linux as the app changes it: through the root service.
    pub type System = Routed<LinuxDnsGateway<SystemTools>, LinuxNetwork, UnixChannel>;

    pub fn system() -> System {
        Routed::new(
            LinuxDnsGateway::new(SystemTools, Paths::default()),
            LinuxNetwork,
            UnixChannel::new(SOCKET_PATH.into(), Some(0)),
        )
    }

    pub fn repository() -> Result<JsonAppDataRepository, StoreError> {
        JsonAppDataRepository::for_current_user()
    }

    /// An AppImage installs its service on the first change, and replaces an old one.
    pub fn prepare_changes() -> Result<(), DnsError> {
        let Some(app_dir) = std::env::var_os("APPDIR").filter(|_| is_appimage()) else {
            return Ok(());
        };

        let running = std::os::unix::net::UnixStream::connect(SOCKET_PATH).is_ok();
        let installed = running.then(installed_protocol).flatten();

        if !appimage_service::needed(installed, protocol::VERSION) {
            return Ok(());
        }

        let bundled = PathBuf::from(app_dir).join("usr/lib/dnschanger/dnsc-service");
        let temporary =
            std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);

        appimage_service::install_from(SystemTools, &bundled, &temporary)
    }

    fn is_appimage() -> bool {
        std::env::var_os("APPIMAGE").is_some()
    }

    /// The protocol of the service this AppImage installed earlier, or of a package's.
    fn installed_protocol() -> Option<u32> {
        ["/usr/local/lib/dnschanger", "/usr/lib/dnschanger"]
            .iter()
            .find_map(|folder| {
                std::process::Command::new(format!("{folder}/dnsc-service"))
                    .arg("version")
                    .output()
                    .ok()
            })
            .and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse().ok())
    }

    pub fn schedule_shutdown(seconds: u64) -> Result<(), DnsError> {
        shutdown::schedule(SystemTools, seconds)
    }

    pub fn cancel_shutdown() {
        // Fails when nothing was scheduled, which is the state being asked for.
        let _ = shutdown::cancel(SystemTools);
    }

    pub fn register_startup(enabled: bool) -> Result<(), String> {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .ok_or("HOME is not set")?;
        let startup = Startup::new(config.join("autostart"));

        let result = if enabled {
            let current = std::env::current_exe().map_err(|error| error.to_string())?;

            startup.enable(&startup::program(std::env::var_os("APPIMAGE"), current))
        } else {
            startup.disable()
        };

        result.map_err(|error| error.to_string())
    }

    /// Installs a newer release the way this copy was installed. `declined` holds a version
    /// that was refused or is already in place, so it is not fetched again until a restart.
    pub fn update(declined: &mut Option<String>) -> Result<(), String> {
        let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
        let Some(kind) = installer::detect(appimage, Path::new(installer::PACKAGE_TYPE)) else {
            return Ok(());
        };
        let Some(extension) = installer::extension(&kind) else {
            return Ok(());
        };

        let name = if cfg!(target_arch = "aarch64") {
            "latest-linux-arm64.yml"
        } else {
            "latest-linux.yml"
        };
        let release = update::latest(update::FEED, name, extension)?;

        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
            .ok_or("HOME is not set")?;
        let folder = cache.join("com.dnschanger.desktop");

        if !offered(&release, env!("CARGO_PKG_VERSION"), update::bucket(&folder))
            || declined.as_deref() == Some(release.version.as_str())
        {
            return Ok(());
        }

        let file = update::download(update::FEED, &release, &folder.join("updates"))?;
        let result = installer::run(SystemTools, &kind, &file).map_err(|error| error.to_string());

        // Either way this run is done with the version: the new one starts next time.
        *declined = Some(release.version);

        result
    }
}

#[cfg(feature = "mock")]
mod imp {
    use std::sync::OnceLock;

    use dnsc_core::error::{DnsError, StoreError};
    use dnsc_infrastructure::JsonAppDataRepository;
    use dnsc_infrastructure::mock::{MockSystem, Scenario, fresh_repository};

    pub type System = MockSystem;

    pub fn system() -> System {
        static COMPUTER: OnceLock<MockSystem> = OnceLock::new();

        COMPUTER
            .get_or_init(|| {
                let scenario = std::env::var("DNSC_MOCK").unwrap_or_default();

                MockSystem::new(Scenario::named(&scenario))
            })
            .clone()
    }

    pub fn repository() -> Result<JsonAppDataRepository, StoreError> {
        Ok(fresh_repository(&std::env::temp_dir().join("dnsc-mock")))
    }

    pub fn schedule_shutdown(_seconds: u64) -> Result<(), DnsError> {
        Ok(())
    }

    pub fn cancel_shutdown() {}

    pub fn register_startup(_enabled: bool) -> Result<(), String> {
        Ok(())
    }

    pub fn prepare_changes() -> Result<(), DnsError> {
        Ok(())
    }

    pub fn update(_declined: &mut Option<String>) -> Result<(), String> {
        Ok(())
    }
}
