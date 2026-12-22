//! Start with the system, through an XDG autostart entry.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use dnsc_core::error::DnsError;

use super::io_error;

const FILE: &str = "dnschanger.desktop";

/// An AppImage runs from a temporary mount, so the file the user has is registered.
pub fn program(appimage: Option<OsString>, current: PathBuf) -> PathBuf {
    appimage.map_or(current, PathBuf::from)
}

pub struct Startup {
    folder: PathBuf,
}

impl Startup {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    pub fn enable(&self, exe: &Path) -> Result<(), DnsError> {
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=DNS Changer\nExec={} --startup\nTerminal=false\n",
            quoted(exe)
        );

        fs::create_dir_all(&self.folder).map_err(io_error)?;
        fs::write(self.folder.join(FILE), entry).map_err(io_error)
    }

    pub fn disable(&self) -> Result<(), DnsError> {
        match fs::remove_file(self.folder.join(FILE)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(io_error(error)),
            _ => Ok(()),
        }
    }
}

/// The quoting the desktop entry specification asks of `Exec`.
fn quoted(exe: &Path) -> String {
    let mut text = String::from('"');

    for letter in exe.display().to_string().chars() {
        match letter {
            '"' | '`' | '$' | '\\' => text.push('\\'),
            // A bare percent sign would be read as a field code.
            '%' => text.push('%'),
            _ => {}
        }

        text.push(letter);
    }

    text.push('"');

    text
}
