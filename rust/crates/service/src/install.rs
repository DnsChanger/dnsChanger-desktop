use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use windows_service::service::{
    ServiceAccess, ServiceErrorControl, ServiceInfo, ServiceStartType, ServiceState, ServiceType,
};
use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

use crate::SERVICE_NAME;

/// A service that runs as SYSTEM must not sit where a normal user can replace it.
fn is_protected(exe: &Path, program_files: &Path) -> bool {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());

    exe.components().all(|part| part != Component::ParentDir)
        && lower(exe).starts_with(lower(program_files))
}

pub fn install() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let program_files =
        std::env::var_os("ProgramW6432").ok_or("Program Files could not be located")?;

    if !is_protected(&exe, Path::new(&program_files)) {
        return Err("the service can only be installed from Program Files".into());
    }

    let manager = ServiceManager::local_computer(
        None::<&str>,
        ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE,
    )
    .map_err(describe)?;

    let service = manager
        .create_service(
            &ServiceInfo {
                name: SERVICE_NAME.into(),
                display_name: "DNS Changer Service".into(),
                service_type: ServiceType::OWN_PROCESS,
                start_type: ServiceStartType::AutoStart,
                error_control: ServiceErrorControl::Normal,
                executable_path: exe,
                launch_arguments: vec![OsString::from("run")],
                dependencies: Vec::new(),
                account_name: None,
                account_password: None,
            },
            ServiceAccess::START,
        )
        .map_err(describe)?;

    service.start::<OsString>(&[]).map_err(describe)
}

pub fn uninstall() -> Result<(), String> {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .map_err(describe)?;

    let service = manager
        .open_service(
            SERVICE_NAME,
            ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE,
        )
        .map_err(describe)?;

    let status = service.query_status().map_err(describe)?;

    if status.current_state != ServiceState::Stopped {
        service.stop().map_err(describe)?;
    }

    service.delete().map_err(describe)
}

fn describe(error: windows_service::Error) -> String {
    match error {
        windows_service::Error::Winapi(io) => io.to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn only_program_files_is_accepted() {
        let root = Path::new(r"C:\Program Files");
        let inside = |exe: &str| is_protected(Path::new(exe), root);

        assert!(inside(r"C:\Program Files\DNS Changer\dnsc-service.exe"));
        assert!(inside(r"c:\program files\DNS Changer\dnsc-service.exe"));
        assert!(!inside(r"C:\Program Files Evil\dnsc-service.exe"));
        assert!(!inside(r"C:\Program Files\..\Users\a\dnsc-service.exe"));
        assert!(!inside(r"D:\portable\dnsc-service.exe"));
    }
}
