use std::net::Ipv4Addr;

use dnsc_core::benchmark::{self, BenchStatus};
use dnsc_core::error::ValidationError;
use dnsc_core::model::Server;
use dnsc_core::network::{NetworkTarget, switch_plan};
use dnsc_core::ports::Network;
use dnsc_core::servers;
use dnsc_core::service::Status;
use dnsc_infrastructure::http;
use dnsc_infrastructure::probe::NetworkProbe;
use serde_json::{Value, json};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

use crate::dto::{InterfaceDto, NewServerDto, ServerDto, SettingsDto, default_server};
use crate::platform::{self, system};
use crate::state::AppState;
use crate::window;

const STORE_SERVER: &str = "https://dnschanger-store.liara.run/";

type Reply<T> = Result<T, String>;

fn list(servers: &[Server]) -> Vec<ServerDto> {
    servers.iter().map(ServerDto::from).collect()
}

#[tauri::command(async)]
pub fn get_state(state: State<AppState>) -> Reply<Value> {
    let data = state.load();

    if state.verifying {
        // The window, the screens and the data all work, or the data does not.
        std::process::exit(i32::from(data.is_err()));
    }

    let data = data?;

    Ok(json!({
        "settings": SettingsDto::from(&data.settings),
        "defaultServer": data.default_server.as_ref().map(ServerDto::from),
        "servers": list(&data.servers),
        "mock": cfg!(feature = "mock"),
        "os": if cfg!(windows) { "win32" } else { "linux" },
    }))
}

#[tauri::command(async)]
pub fn fetch_dns_list(state: State<AppState>) -> Reply<Vec<ServerDto>> {
    Ok(list(&state.load()?.servers))
}

#[tauri::command(async)]
pub fn add_dns(state: State<AppState>, data: NewServerDto) -> Reply<Value> {
    if data.name == "default" {
        let server = default_server(&data);
        let reply = json!({ "server": ServerDto::from(&server) });
        state.edit(|stored| stored.default_server = Some(server))?;

        return Ok(reply);
    }

    let added = state.edit(|stored| {
        let server = servers::add_server(stored, data.into())?;

        Ok((ServerDto::from(&server), list(&stored.servers)))
    })?;

    match added {
        Ok((server, servers)) => Ok(json!({ "server": server, "servers": servers })),
        Err(error) => Err(code(error).into()),
    }
}

fn code(error: ValidationError) -> &'static str {
    match error {
        ValidationError::MissingPrimary => "missing_primary",
        ValidationError::InvalidPrimary => "invalid_dns1",
        ValidationError::InvalidSecondary => "invalid_dns2",
        ValidationError::DuplicateAddresses => "duplicates",
    }
}

#[tauri::command(async)]
pub fn delete_dns(state: State<AppState>, key: String) -> Reply<Vec<ServerDto>> {
    state.edit(|data| {
        servers::delete_server(data, &key);

        list(&data.servers)
    })
}

#[tauri::command(async)]
pub fn replace_servers(state: State<AppState>, servers: Vec<ServerDto>) -> Reply<()> {
    state.edit(|data| data.servers = servers.into_iter().map(Server::from).collect())
}

#[tauri::command(async)]
pub fn toggle_pin(state: State<AppState>, key: String) -> Reply<Vec<ServerDto>> {
    state.edit(|data| {
        servers::toggle_pin(data, &key);

        list(&data.servers)
    })
}

#[tauri::command(async)]
pub fn set_dns(app: AppHandle, state: State<AppState>, key: String) -> Reply<()> {
    platform::prepare_changes().map_err(|error| state.report(error))?;
    state.with_service(|service| service.connect(&key))?;
    window::set_connected(&app, true);

    Ok(())
}

#[tauri::command(async)]
pub fn clear_dns(app: AppHandle, state: State<AppState>) -> Reply<()> {
    platform::prepare_changes().map_err(|error| state.report(error))?;
    state.with_service(|service| service.disconnect())?;
    window::set_connected(&app, false);

    Ok(())
}

#[tauri::command(async)]
pub fn current_active(app: AppHandle, state: State<AppState>) -> Reply<Value> {
    let status = state.with_service(|service| service.status())?;

    Ok(match status {
        Status::Disconnected => json!({ "success": false, "server": null }),
        Status::DefaultServer => json!({ "success": false, "server": null, "isDefault": true }),
        Status::Connected(server) => {
            window::set_connected(&app, true);

            json!({ "success": true, "server": ServerDto::from(&server) })
        }
        Status::Unknown(addresses) => json!({
            "success": true,
            "server": {
                "key": "unknown", "name": "Unknown", "avatar": "def.png",
                "rate": 0, "tags": [], "isPin": false,
                "servers": addresses.iter().map(Ipv4Addr::to_string).collect::<Vec<_>>(),
            }
        }),
    })
}

#[tauri::command(async)]
pub fn flush_dns(state: State<AppState>) -> Reply<()> {
    state.with_service(|service| service.flush())
}

#[tauri::command]
pub async fn ping(address: String) -> Reply<Value> {
    // Off the async workers: Explore pings every server at once.
    let time =
        tauri::async_runtime::spawn_blocking(move || address.parse().ok().and_then(platform::ping))
            .await
            .map_err(|error| error.to_string())?;

    Ok(json!({ "alive": time.is_some(), "time": time }))
}

#[tauri::command]
pub async fn run_benchmark(target_url: String, servers: Vec<ServerDto>) -> Reply<Vec<Value>> {
    let target = benchmark::parse_target(&target_url).ok_or("Invalid target URL")?;
    let servers: Vec<Server> = servers.into_iter().map(Server::from).collect();

    let results = tauri::async_runtime::spawn_blocking(move || {
        benchmark::run(&NetworkProbe, &servers, &target)
    })
    .await
    .map_err(|error| error.to_string())?;

    Ok(results
        .into_iter()
        .map(|result| {
            json!({
                "key": result.key,
                "name": result.name,
                "ping": result.ping,
                "statusCode": result.status_code,
                "message": result.message,
                "status": match result.status {
                    BenchStatus::Ok => "ok",
                    BenchStatus::Blocked => "blocked",
                    BenchStatus::Error => "error",
                    BenchStatus::Failed => "failed",
                },
            })
        })
        .collect())
}

#[tauri::command(async)]
pub fn interfaces(state: State<AppState>) -> Reply<Vec<InterfaceDto>> {
    let list = system().interfaces().map_err(|error| state.report(error))?;

    Ok(list.into_iter().map(InterfaceDto::from).collect())
}

#[tauri::command(async)]
pub fn set_interface_status(state: State<AppState>, name: String, enable: bool) -> Reply<()> {
    system()
        .set_enabled(&name, enable)
        .map_err(|error| state.report(error))
}

#[tauri::command(async)]
pub fn switch_network_type(state: State<AppState>, target: String) -> Reply<()> {
    let target = match target.as_str() {
        "lan" => NetworkTarget::Lan,
        "wifi" => NetworkTarget::Wifi,
        _ => NetworkTarget::Both,
    };

    let interfaces = system().interfaces().map_err(|error| state.report(error))?;
    let plan = switch_plan(&interfaces, target).map_err(|error| state.report(error))?;

    for (name, enable) in plan {
        // A failed enable stops before anything gets disabled.
        system()
            .set_enabled(&name, enable)
            .map_err(|error| state.report(error))?;
    }

    Ok(())
}

#[tauri::command(async)]
pub fn save_settings(state: State<AppState>, settings: SettingsDto) -> Reply<()> {
    state.edit(|data| {
        // Only set_start_with_windows changes this: it also has to register the app.
        let start_with_windows = data.settings.start_with_windows;
        data.settings = settings.into();
        data.settings.start_with_windows = start_with_windows;
    })
}

#[tauri::command(async)]
pub fn set_start_with_windows(state: State<AppState>, enabled: bool) -> Reply<bool> {
    platform::register_startup(enabled).map_err(|error| state.report(error))?;
    state.edit(|data| data.settings.start_with_windows = enabled)?;

    Ok(enabled)
}

#[tauri::command(async)]
pub fn schedule_shutdown(state: State<AppState>, delay_ms: u64) -> Reply<String> {
    platform::cancel_shutdown();
    platform::schedule_shutdown(delay_ms / 1000).map_err(|error| state.report(error))?;

    Ok(delay_ms.to_string())
}

#[tauri::command(async)]
pub fn clear_shutdowns() {
    platform::cancel_shutdown();
}

#[tauri::command]
pub async fn fetch_store() -> Reply<Value> {
    let text = tauri::async_runtime::spawn_blocking(|| http::get_text(STORE_SERVER))
        .await
        .map_err(|error| error.to_string())??;

    serde_json::from_str(&text).map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn notify(app: AppHandle, state: State<AppState>, message: String) {
    let shown = app
        .notification()
        .builder()
        .title("DNS Changer")
        .body(message)
        .show();

    if let Err(error) = shown {
        state.report(error);
    }
}

#[tauri::command]
pub fn dialog_error(app: AppHandle, title: String, message: String) {
    app.dialog().message(message).title(title).show(|_| {});
}

#[tauri::command]
pub fn open_browser(app: AppHandle, state: State<AppState>, url: String) {
    if !url.starts_with("https://") {
        return;
    }

    if let Err(error) = platform::open_url(&app, url) {
        state.report(error);
    }
}

#[tauri::command]
pub fn open_log(app: AppHandle, state: State<AppState>) {
    let path = state.log.path().display().to_string();

    if let Err(error) = platform::open_path(&app, path) {
        state.report(error);
    }
}

#[tauri::command]
pub fn open_devtools(window: tauri::WebviewWindow) {
    window.open_devtools();
}

#[tauri::command]
pub fn close_window(app: AppHandle, state: State<AppState>) {
    let to_tray = state
        .load()
        .is_ok_and(|data| data.settings.minimize_to_tray)
        && platform::can_hide_to_tray();

    if !to_tray {
        app.exit(0);
    } else if let Err(error) = window::hide_to_tray(&app) {
        state.report(error);
    }
}

#[tauri::command]
pub fn minimize_window(window: tauri::WebviewWindow) {
    let _ = window.minimize();
}
