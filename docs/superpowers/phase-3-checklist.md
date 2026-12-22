# Phase 3 checklist: service, start with Windows, tray

Checked on 2026-12-22. The service was not installed on the development machine.

## Checked (automated, or seen locally)

- CI run 51008856311 (Windows Server runner): real DNS set, read back and reset, directly and through the installed service.

- The service's rules refuse unknown adapters and unusable addresses.
- The pipe: round trip and errors; garbage, oversized and silent clients; a server outside the service session is ignored.
- The app uses the service when present and does the work itself when not.
- Start with Windows: registry entry added and removed, on a temporary key.
- `dnsc-service install` refuses to install from outside Program Files.
- The release app no longer asks for administrator rights, and `--startup` opens the window when minimize to tray is off.

## Not checked

- The app window driving the installed service (CI tests the service, not the screens).
- "Survives reboot; no UAC prompt per connect": needs a VM.
- The pipe's access rules from a standard (non-administrator) account and from a second signed-in user.
- Start with Windows on the real `Run` key, and `--startup` hiding to the tray.

## Until phase 4

- No installer yet, so nothing installs the service. Without it, connect fails unless the app is run as administrator.
- The old app's `Run` entry has to be removed during the upgrade.
