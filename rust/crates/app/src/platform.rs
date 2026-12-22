//! Everything that changes the computer, chosen here: real, or in mock mode pretend.

pub use imp::{
    System, cancel_shutdown, register_startup, repository, schedule_shutdown, system, update,
};

#[cfg(not(feature = "mock"))]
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
        let release = update::latest(update::FEED)?;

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

    pub fn update(_declined: &mut Option<String>) -> Result<(), String> {
        Ok(())
    }
}
