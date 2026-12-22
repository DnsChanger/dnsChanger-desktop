fn main() {
    let mut windows = tauri_build::WindowsAttributes::new();

    // Release builds ask for the same rights as the Electron app until the service exists.
    if std::env::var("PROFILE").is_ok_and(|profile| profile == "release") {
        windows = windows.app_manifest(include_str!("windows.manifest"));
    }

    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("failed to run the Tauri build step");
}
