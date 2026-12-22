//! The user's desktop: opening things, and whether there is a tray to hide in.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

pub type Environment = Vec<(OsString, OsString)>;

/// The environment without what an AppImage added for itself: its folders would break
/// the system's own programs.
pub fn without_appimage(
    environment: impl IntoIterator<Item = (OsString, OsString)>,
    app_dir: &Path,
) -> Environment {
    let inside = app_dir.to_string_lossy();

    environment
        .into_iter()
        .filter_map(|(name, value)| {
            let Some(text) = value.to_str() else {
                return Some((name, value));
            };

            if !text.contains(inside.as_ref()) {
                return Some((name, value));
            }

            let kept: Vec<&str> = text
                .split(':')
                .filter(|part| !part.is_empty() && !part.starts_with(inside.as_ref()))
                .collect();

            (!kept.is_empty()).then(|| (name, kept.join(":").into()))
        })
        .collect()
}

fn command(program: &str) -> Command {
    let mut command = Command::new(program);

    if let Some(app_dir) = std::env::var_os("APPDIR") {
        command
            .env_clear()
            .envs(without_appimage(std::env::vars_os(), Path::new(&app_dir)));
    }

    command
}

/// Opens a web page or a file in the program the user chose for it.
pub fn open(target: &str) -> std::io::Result<()> {
    let mut child = command("xdg-open").arg(target).spawn()?;

    // Reaped on the side, so it does not stay behind as a zombie.
    std::thread::spawn(move || child.wait());

    Ok(())
}

/// GNOME without the AppIndicator extension has nowhere to show a tray icon.
pub fn has_tray() -> bool {
    command("busctl")
        .args(["--user", "status", "org.kde.StatusNotifierWatcher"])
        .output()
        .is_ok_and(|output| output.status.success())
}
