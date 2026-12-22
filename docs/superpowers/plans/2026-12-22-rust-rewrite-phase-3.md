# Rust Rewrite, Phase 3: service, start with Windows, tray

**Goal:** Connect without a password or UAC prompt, and start with Windows.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-rewrite-design.md`. Method and constraints as in phase 2.

**Done when:** survives reboot; no UAC prompt per connect.

## Design

- `dnsc-service` runs as LocalSystem and accepts four operations: set DNS, reset DNS, flush, enable or disable an adapter.
- `core::privileged::execute` validates each one: the adapter must exist, one or two usable IPv4 addresses.
- One-line JSON over `\\.\pipe\dnschanger-service`, one instance, no remote clients, 4 KiB and 5 second limits.
- Pipe access: SYSTEM and Administrators full; interactive users read and write, without the right to create instances.
- The app accepts a pipe only when its server runs in session 0.
- Without the service the app does the operation itself, which works only when elevated.
- `dnsc-service install` refuses an executable outside Program Files. The installer (phase 4) calls it.
- The app no longer asks for elevation.
- Start with Windows: `HKCU\...\Run` value `DNS Changer` with `--startup`; with minimize to tray on, it starts hidden.

Accepted consequence of the spec: any signed-in local user, or any program they run, can change DNS or disable adapters without a prompt.

## Tasks

1. `core`: `privileged` rules and ports, tests first.
2. `infrastructure`: protocol, pipe server and client, tests with a test pipe and a fake handler.
3. `service` crate: SCM hosting, install and uninstall; CI step for a real install.
4. `app` and bridge: use the service, drop the elevation manifest.
5. Start with Windows: registry module (tested on a temporary key), command, bridge, `--startup`.
6. Checks and `docs/superpowers/phase-3-checklist.md`.

## Review Focus

1. An adapter name or address the app never sends is refused by the service (task 1).
2. Garbage, an oversized line or a silent client does not stop the service from serving the next one (task 2).
3. Turning start with Windows off when it was never on succeeds (task 5).
