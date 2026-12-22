use std::time::Duration;

use tauri::Manager;

use crate::platform;
use crate::state::AppState;

const EVERY: Duration = Duration::from_secs(2 * 60 * 60);

/// Keeps the app current while "auto update" is on, as 2.3.x did.
pub fn watch(app: tauri::AppHandle) {
    // A debug build must not replace the installed app.
    if cfg!(debug_assertions) {
        return;
    }

    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let mut declined = None;

        loop {
            let wanted = state.load().is_ok_and(|data| data.settings.auto_update);

            if wanted && let Err(error) = platform::update(&mut declined) {
                state.report(format!("update: {error}"));
            }

            std::thread::sleep(EVERY);
        }
    });
}
