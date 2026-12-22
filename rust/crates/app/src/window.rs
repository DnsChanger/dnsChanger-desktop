use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const TRAY_ID: &str = "main";

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// The taskbar badge shown while connected.
#[cfg(windows)]
pub fn set_connected(app: &AppHandle, connected: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let badge = Image::from_bytes(include_bytes!(
        "../../../../public/icons/icon-connected.png"
    ));

    let _ = window.set_overlay_icon(badge.ok().filter(|_| connected));
}

/// Linux has no taskbar badge, so the tray icon itself shows the connection.
#[cfg(target_os = "linux")]
pub fn set_connected(app: &AppHandle, connected: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };

    let badge = Image::from_bytes(include_bytes!(
        "../../../../public/icons/icon-connected.png"
    ));
    let icon = if connected {
        badge.ok()
    } else {
        app.default_window_icon().cloned()
    };

    let _ = tray.set_icon(icon);
}

pub fn hide_to_tray(app: &AppHandle) -> tauri::Result<()> {
    if app.tray_by_id(TRAY_ID).is_none() {
        create_tray(app)?;
    }

    if let Some(window) = app.get_webview_window("main") {
        window.hide()?;
    }

    Ok(())
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let title = MenuItem::new(app, "DNS Changer", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit DNS Changer", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&title, &open, &quit])?;

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("DNS Changer")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick { .. } = event {
                show(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.build(app)?;

    Ok(())
}
