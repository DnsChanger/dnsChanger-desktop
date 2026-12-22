# Rust Rewrite, Phase 4: installer, upgrade from 2.3.x, release files

**Spec:** `docs/superpowers/specs/2026-12-22-rust-rewrite-design.md`. Rules as before; nothing goes to `main`,
nothing is released, and no installer is run on the development machine.

**Done when:** 2.3.x updates itself and keeps all data.

## Facts from 2.3.14

- electron-updater runs the new exe with `--updated --force-run` and reads `latest.yml` from the latest release.
- Per machine; uninstall key `0f856e24-5312-559d-97ca-d22d1dafbda4`. Its uninstaller deletes user data unless given `--updated`.
- Data: `%APPDATA%\dnschanger\dnsChangerStore_1.9.0.json`. Start at login: `HKCU\...\Run` value `com.dnschanger.desktop`.

## Design

- Tauri NSIS, per machine, main exe `DNS Changer.exe`; bundle settings in their own config so checks do not need the service built.
- `app/installer/hooks.nsh`, no forked template:
  - `--updated` without `/P`: relaunch passive (`/P`, plus `/R` for `--force-run`).
  - Before install: stop the service; if 2.3.x is there, close it, copy its data file aside, run its
    uninstaller with `--updated /KEEP_APP_DATA`; stop if that fails; reuse its folder.
  - WebView2 is installed by Tauri before this point, so a failure leaves 2.3.x in place.
  - After install: the service goes to `Program Files\DNS Changer Service` straight from the installer, then `install`.
  - Uninstall (not during an update): remove the service and the start entry.
- `dnsc-service install` also updates an existing service; new `stop` waits until it has stopped.
- The app removes the old start entry.
- `scripts/release/latest-yml.mjs` writes `latest.yml`, with an optional staging percentage.
- CI installs 2.3.14, seeds data, runs the new installer as the old updater would, and checks the result.

## Waiting on the owner

Code signing certificate. (Decided: updates use the small installer. The app updates itself from `latest.yml`, so no updater key is needed.)

## Tasks

1. Old start entry removal and the service commands, tests first.
2. `latest.yml` writer, tests first; screens show the Rust app's version.
3. Hooks, bundle config, package script; check the installer compiles.
4. CI upgrade test.
5. `docs/superpowers/phase-4-checklist.md`.
