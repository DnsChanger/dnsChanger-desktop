//! Installing the service from an AppImage. The packages ship their own unit and binary.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use dnsc_core::error::DnsError;

use super::io_error;
use super::tool::Tools;

const UNIT: &str = include_str!("../../../app/linux/dnschanger.service");

const NAME: &str = "dnschanger.service";

const PACKAGED: &str = "/usr/lib/dnschanger/dnsc-service";

const FOLDER: &str = "usr/local/lib/dnschanger";

const UNIT_PATH: &str = "etc/systemd/system/dnschanger.service";

/// `root` is `/`, and `exe` the service to copy.
pub fn install(tools: impl Tools, root: &Path, exe: &Path) -> Result<(), DnsError> {
    let folder = root.join(FOLDER);
    let binary = folder.join("dnsc-service");
    let unit = root.join(UNIT_PATH);

    fs::create_dir_all(&folder).map_err(io_error)?;

    // A running service cannot be overwritten, but it can be replaced.
    let temporary = folder.join("dnsc-service.new");
    fs::copy(exe, &temporary).map_err(io_error)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755)).map_err(io_error)?;
    }

    fs::rename(&temporary, &binary).map_err(io_error)?;

    if let Some(folder) = unit.parent() {
        fs::create_dir_all(folder).map_err(io_error)?;
    }

    let installed = format!("/{FOLDER}/dnsc-service");
    fs::write(&unit, UNIT.replace(PACKAGED, &installed)).map_err(io_error)?;

    tools.run("systemctl", &["daemon-reload"])?;
    tools.run("systemctl", &["enable", NAME])?;
    tools.run("systemctl", &["restart", NAME])?;

    Ok(())
}

pub fn uninstall(tools: impl Tools, root: &Path) -> Result<(), DnsError> {
    // Fails when it was never enabled, which is what is wanted anyway.
    let _ = tools.run("systemctl", &["disable", "--now", NAME]);

    let gone = |result: std::io::Result<()>| match result {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(io_error(error)),
        _ => Ok(()),
    };

    gone(fs::remove_file(root.join(UNIT_PATH)))?;
    gone(fs::remove_dir_all(root.join(FOLDER)))?;
    tools.run("systemctl", &["daemon-reload"])?;

    Ok(())
}
