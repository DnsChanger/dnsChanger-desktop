use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct FileLog {
    path: PathBuf,
}

impl FileLog {
    pub fn for_current_user() -> Self {
        Self {
            path: app_folder().join("logs").join("app.log"),
        }
    }

    /// The log file, created empty if nothing was written yet.
    pub fn path(&self) -> &Path {
        let _ = self.open();

        &self.path
    }

    /// Best effort: a log that cannot be written must not break the app.
    pub fn error(&self, message: &str) {
        let seconds = std::time::UNIX_EPOCH
            .elapsed()
            .map_or(0, |elapsed| elapsed.as_secs());

        if let Ok(mut file) = self.open() {
            let _ = writeln!(file, "[{seconds}] [error] {message}");
        }
    }

    fn open(&self) -> std::io::Result<fs::File> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }

        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
    }
}

#[cfg(windows)]
fn app_folder() -> PathBuf {
    std::env::var_os("APPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("com.dnschanger.desktop")
}

#[cfg(not(windows))]
fn app_folder() -> PathBuf {
    let folder = |name| std::env::var_os(name).map(PathBuf::from);

    crate::linux::config_paths(folder("XDG_CONFIG_HOME"), folder("HOME"))
        .and_then(|(data, _)| data.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| std::env::temp_dir().join("com.dnschanger.desktop"))
}
