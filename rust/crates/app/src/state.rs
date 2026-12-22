use std::sync::Mutex;

use dnsc_core::error::StoreError;
use dnsc_core::model::AppData;
use dnsc_core::ports::AppDataRepository;
use dnsc_core::service::DnsService;
use dnsc_infrastructure::JsonAppDataRepository;
use dnsc_infrastructure::log::FileLog;
use dnsc_infrastructure::windows::pipe::{PIPE_NAME, SERVICE_SESSION};
use dnsc_infrastructure::windows::{Routed, WindowsDnsGateway, WindowsNetwork};

/// Windows as the app changes it: through the service when one is running.
pub type System = Routed<WindowsDnsGateway, WindowsNetwork>;

pub fn system() -> System {
    Routed::new(
        WindowsDnsGateway::new(),
        WindowsNetwork,
        PIPE_NAME,
        Some(SERVICE_SESSION),
    )
}

pub struct AppState {
    service: DnsService<System, JsonAppDataRepository>,
    repository: JsonAppDataRepository,
    /// Held across every load and save, so two commands cannot undo each other.
    writes: Mutex<()>,
    pub log: FileLog,
}

impl AppState {
    pub fn new() -> Result<Self, StoreError> {
        Ok(Self {
            service: DnsService::new(system(), JsonAppDataRepository::for_current_user()?),
            repository: JsonAppDataRepository::for_current_user()?,
            writes: Mutex::new(()),
            log: FileLog::for_current_user(),
        })
    }

    pub fn load(&self) -> Result<AppData, String> {
        self.repository.load().map_err(|error| self.report(error))
    }

    pub fn edit<T>(&self, change: impl FnOnce(&mut AppData) -> T) -> Result<T, String> {
        let _guard = self.writes.lock().unwrap_or_else(|held| held.into_inner());

        let mut data = self.load()?;
        let result = change(&mut data);
        self.repository
            .save(&data)
            .map_err(|error| self.report(error))?;

        Ok(result)
    }

    pub fn with_service<T, E: std::fmt::Display>(
        &self,
        action: impl FnOnce(&DnsService<System, JsonAppDataRepository>) -> Result<T, E>,
    ) -> Result<T, String> {
        let _guard = self.writes.lock().unwrap_or_else(|held| held.into_inner());

        action(&self.service).map_err(|error| self.report(error))
    }

    /// Logs the error and turns it into what the screen receives.
    pub fn report(&self, error: impl std::fmt::Display) -> String {
        let message = error.to_string();
        self.log.error(&message);

        message
    }
}
