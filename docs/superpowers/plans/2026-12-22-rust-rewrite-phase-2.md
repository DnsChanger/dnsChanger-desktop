# Rust Rewrite, Phase 2: Tauri app with the current screens

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** The current React screens run in a Tauri app whose backend is Rust, with the 2.3.x feature set on Windows.

**Architecture:** `src/renderer` stays as it is. `app/bridge.ts` defines the same `window.ipc`, `window.os`, `window.storePreload` and `window.ui` objects the Electron preload did, on top of Tauri commands. `rust/crates/app` is a thin shell over `dnsc-core` and `dnsc-infrastructure`. The Electron app keeps building unchanged.

**Tech Stack:** Tauri 2, Vite 8, `reqwest` (native TLS), `windows-sys`.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-rewrite-design.md`

## Global Constraints

- Same branch, `feat/rust-rewrite`; no push.
- Only `infrastructure` uses `windows-sys`, `std::fs` or `std::process`.
- `sh rust/check.sh` passes before every commit; no AI attribution.
- Never change DNS, adapters or schedule a shutdown on the development machine.
- Command results keep the Electron shapes: server `{key,name,servers,avatar,rate,tags,isPin}`, settings `{lng,startUp,autoUpdate,minimize_tray,network_interface,use_analytic}`.
- Release builds ask for `highestAvailable` rights until the phase 3 service exists.
- Not in this phase: start with Windows (3), update check and install, theme import (4), Linux, macOS.

## Review Focus

1. Switching to Wi-Fi on a PC without Wi-Fi must not disable LAN (Task 2 test).
2. A server added from Explore keeps its rating, tags and picture (Task 1 test).
3. A null or empty second address from the form is accepted (Task 3 test).
4. A benchmark target that is not a URL fails that run, not the app (Task 1 test).
5. A settings save must not undo a server change made at the same moment: all writes go through one lock (Task 3).

---

### Task 1: Core additions

**Files:** `core/src/{benchmark,network}.rs`, `core/src/{model,servers,lib}.rs`; tests `core/tests/{benchmark,network,servers}.rs`

**Produces:**
- `NewServer { .., rate: f64, tags: Vec<String> }`, `Adapter { .., ipv4: Option<Ipv4Addr> }`
- `network::{Interface { name, kind: AdapterKind, enabled, connected, ipv4, mac: Option<String> }, NetworkTarget::{Lan, Wifi, Both}, switch_plan(&[Interface], NetworkTarget) -> Result<Vec<(String, bool)>, NoSuchAdapter>}`
- `benchmark::{Target { host, port, path, https }, parse_target(&str) -> Option<Target>, Probe { resolve(&[Ipv4Addr], host) -> Option<(Ipv4Addr, u64)>; request(Ipv4Addr, &Target) -> Option<(u16, u64)> }, BenchStatus::{Ok, Blocked, Error, Failed}, BenchResult { key, name, ping: i64, status, status_code: Option<u16>, message }, run(&impl Probe + Sync, &[Server], &Target) -> Vec<BenchResult>}`

Rules as in `dns-benchmark.service.ts`: 403 blocked, 0 or >=500 error, otherwise ok; ping = resolve + request time; ok first, then by ping, -1 last; 6 workers. `switch_plan` enables before disabling and never touches `Other` except for `Both`.

- [ ] Write tests, see them fail, implement, run checks, commit `feat(core): benchmark and network switching rules`

### Task 2: Windows infrastructure

**Files:** `infrastructure/src/{probe,http,log}.rs`, `infrastructure/src/windows/{ping,interfaces,shutdown}.rs`

**Produces:**
- `probe::NetworkProbe` (implements `Probe`; UDP A query to port 53, 6 s timeout; HTTP by IP with the host name, no redirects, any certificate)
- `http::get_text(url) -> Result<String, String>`
- `log::FileLog::for_current_user()`, `.error(&str)`, `.path()`
- `windows::ping(Ipv4Addr) -> Option<u32>`
- `windows::{interfaces() -> Result<Vec<Interface>, DnsError>, set_interface_enabled(name, bool)}` (PowerShell `Get-NetAdapter` as JSON; `netsh` to enable or disable)
- `windows::shutdown::{schedule(seconds), cancel()}`

- [ ] Tests for packet building and parsing, adapter JSON parsing (one object and a list), command arguments, ping of 127.0.0.1; fail, implement, pass, commit `feat(windows): ping, benchmark probe, adapters, shutdown`

### Task 3: Tauri shell

**Files:** `rust/crates/app/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,windows.manifest}`, `app/src/{main,commands,dto,state,window}.rs`

**Produces:** commands `get_state, fetch_dns_list, add_dns, delete_dns, replace_servers, toggle_pin, set_dns, clear_dns, current_active, flush_dns, ping, benchmark, interfaces, set_interface_status, switch_network_type, save_settings, schedule_shutdown, clear_shutdowns, fetch_store, notify, dialog_error, open_browser, open_log, open_devtools, close_window, minimize_window`. Errors are strings; validation errors are the codes `missing_primary`, `invalid_dns1`, `invalid_dns2`, `duplicates`.

Tray with Show and Quit, minimize to tray, single instance, taskbar overlay while connected.

- [ ] Tests for `dto` (server, settings and null-address mapping) fail, implement, pass, commit `feat(app): Tauri shell`

### Task 4: Bridge and web build

**Files:** `app.html`, `app/{main.ts,bridge.ts,bridge.test.ts}`, `vite.app.config.ts`; `package.json` scripts `app:dev`, `app:build`, `app:test`

**Produces:** `createBridge(invoke) -> { ipc, os, storePreload, ui }` matching `src/preload/index.ts`, with localized messages from `src/i18n`, GA disabled when `use_analytic` is false, store requests for `dnschanger-store.liara.run` sent through `fetch_store`, window dragging on `.navbar`.

- [ ] Tests (every preload method exists; connect message is localized; validation code becomes the translated text; settings cache updates on save) fail, implement, pass, commit `feat(app): bridge for the React screens`

### Task 5: Run and check

- [ ] `npm run app:build` produces an installer-free release exe.
- [ ] Run the app, check each screen without changing DNS, and record a feature checklist and size, memory and startup numbers in `docs/superpowers/phase-2-checklist.md`.
- [ ] Commit `docs: phase 2 checklist`
