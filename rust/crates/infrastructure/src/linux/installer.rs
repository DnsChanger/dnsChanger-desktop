//! Installing a downloaded release the way this copy of the app was installed.

use std::fs;
use std::path::{Path, PathBuf};

use dnsc_core::error::DnsError;

use super::io_error;
use super::tool::Tools;

/// Written by each package, naming its kind.
pub const PACKAGE_TYPE: &str = "/usr/lib/dnschanger/package-type";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    AppImage(PathBuf),
    Deb,
    Rpm,
    /// The user updates it with their AUR helper.
    Aur,
}

/// `appimage` is `$APPIMAGE`. None for a copy that was never installed, such as a build.
pub fn detect(appimage: Option<PathBuf>, marker: &Path) -> Option<Kind> {
    if let Some(path) = appimage {
        return Some(Kind::AppImage(path));
    }

    match fs::read_to_string(marker).ok()?.trim() {
        "deb" => Some(Kind::Deb),
        "rpm" => Some(Kind::Rpm),
        "aur" => Some(Kind::Aur),
        _ => None,
    }
}

/// The file to take from a release, if this kind takes any.
pub fn extension(kind: &Kind) -> Option<&'static str> {
    match kind {
        Kind::AppImage(_) => Some(".AppImage"),
        Kind::Deb => Some(".deb"),
        Kind::Rpm => Some(".rpm"),
        Kind::Aur => None,
    }
}

/// Packages ask for the password through pkexec; an AppImage only replaces its own file.
pub fn run(tools: impl Tools, kind: &Kind, file: &Path) -> Result<(), DnsError> {
    let file_name = file.display().to_string();

    match kind {
        Kind::AppImage(current) => replace(current, file),
        Kind::Deb => tools
            .run("pkexec", &["apt-get", "install", "-y", &file_name])
            .map(|_| ()),
        Kind::Rpm => {
            let present = |manager: &&str| tools.run(manager, &["--version"]).is_ok();

            let arguments: Vec<&str> = match ["zypper", "dnf", "yum"].into_iter().find(present) {
                Some("zypper") => vec![
                    "zypper",
                    "--non-interactive",
                    "install",
                    "--allow-unsigned-rpm",
                    &file_name,
                ],
                Some(manager) => vec![manager, "install", "-y", &file_name],
                None => vec!["rpm", "-U", &file_name],
            };

            tools.run("pkexec", &arguments).map(|_| ())
        }
        Kind::Aur => Ok(()),
    }
}

/// Puts `new` where `current` is, under the name the user gave it.
fn replace(current: &Path, new: &Path) -> Result<(), DnsError> {
    // Copied next to it first: a rename cannot cross filesystems.
    let temporary = current.with_extension("new");
    fs::copy(new, &temporary).map_err(io_error)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755)).map_err(io_error)?;
    }

    fs::rename(&temporary, current).map_err(io_error)
}
