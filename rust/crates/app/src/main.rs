#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod commands;
#[cfg(windows)]
mod dto;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod state;
#[cfg(windows)]
mod updates;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    let verifying = std::env::args().any(|argument| argument == "--verify");
    let mut state = state::AppState::new().expect("the user profile has no APPDATA folder");
    state.verifying = verifying;

    let mut builder = tauri::Builder::default();

    // A running instance would answer for the one being verified.
    if !verifying {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show(app)
        }));
    }

    builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .setup(move |app| {
            if verifying {
                give_up_after(std::time::Duration::from_secs(90));
            } else {
                open(app.handle());
                updates::watch(app.handle().clone());
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::fetch_dns_list,
            commands::add_dns,
            commands::delete_dns,
            commands::replace_servers,
            commands::toggle_pin,
            commands::set_dns,
            commands::clear_dns,
            commands::current_active,
            commands::flush_dns,
            commands::ping,
            commands::run_benchmark,
            commands::interfaces,
            commands::set_interface_status,
            commands::switch_network_type,
            commands::save_settings,
            commands::set_start_with_windows,
            commands::schedule_shutdown,
            commands::clear_shutdowns,
            commands::fetch_store,
            commands::notify,
            commands::dialog_error,
            commands::open_browser,
            commands::open_log,
            commands::open_devtools,
            commands::close_window,
            commands::minimize_window,
        ])
        .run(tauri::generate_context!())
        .expect("the window could not be created");
}

/// `--verify` is how the installer asks whether this install works before it removes
/// 2.3.x. The screens asking for the state ends it with success; silence is failure.
#[cfg(windows)]
fn give_up_after(limit: std::time::Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(limit);
        std::process::exit(1);
    });
}

/// Shows the window, or goes straight to the tray when Windows started the app.
#[cfg(windows)]
fn open(app: &tauri::AppHandle) {
    use tauri::Manager;

    let state = app.state::<state::AppState>();
    let settings = state.load().map(|data| data.settings).unwrap_or_default();

    // Keeps the entry right after a move or an upgrade. A debug build must not register itself.
    if !cfg!(debug_assertions)
        && let Err(error) = platform::register_startup(settings.start_with_windows)
    {
        state.report(error);
    }

    let hidden = settings.minimize_to_tray
        && std::env::args().any(|argument| argument == "--startup")
        && window::hide_to_tray(app).is_ok();

    if !hidden {
        window::show(app);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Only Windows is supported so far");
}
