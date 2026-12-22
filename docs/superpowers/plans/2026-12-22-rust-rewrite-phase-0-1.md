# Rust Rewrite, Phases 0 and 1: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (or superpowers:subagent-driven-development, only with the user's approval) to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Record what the current app costs, then build a tested Rust core that reads, sets and resets DNS on Windows and imports existing users' data.

**Architecture:** `dnsc-core` holds the rules and two traits (`DnsGateway`, `AppDataRepository`) and never touches the OS. `dnsc-infrastructure` implements them with the Windows IP Helper API and a JSON file. `dnsc-cli` is a developer tool that proves the whole path; the UI arrives in phase 2.

**Tech Stack:** Rust 1.97 (edition 2024), `windows-sys`, `serde`/`serde_json`, `thiserror`, `uuid`, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-rewrite-design.md`

## Global Constraints

- Work on branch `feat/rust-rewrite`. The Electron app in `src/` is not changed.
- Only `rust/crates/infrastructure` may use `windows-sys`, `std::fs` or `std::process`; an architecture test enforces it.
- OS and file errors are converted to project errors inside `infrastructure`.
- A blank line between methods and between a multi-line statement and its neighbours.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass before every commit.
- Never parse localized command output.
- Never change DNS on the development machine. Real DNS tests run only on a CI runner or a VM.
- Never modify or delete the legacy file `%APPDATA%\dnschanger\dnsChangerStore_1.9.0.json`.
- New data lives in `%APPDATA%\com.dnschanger.desktop\app-data.json`, outside the folder the old uninstaller deletes.
- Commits carry no AI attribution.

## Review Focus

1. A VPN or virtual adapter also has a gateway: "Auto" picks the physical Ethernet or Wi-Fi adapter (Task 4).
2. The user connects, then changes network (cable to Wi-Fi), then disconnects: the adapter that was changed is the one reset (Task 4).
3. The data file is damaged or cut off: an error is shown and the file is not overwritten with defaults (Task 5).
4. The legacy file has a byte-order mark, Persian names, one address or duplicate addresses: every saved server survives (Task 5).
5. The chosen adapter was renamed or unplugged: a clear `AdapterNotFound`, never a silent change to another adapter (Task 4).

## File Structure

```
scripts/baseline/measure.ps1          measures the installed Electron app
docs/superpowers/baseline-2.3.md      recorded numbers
rust/Cargo.toml                       workspace
rust/crates/core/src/{lib,model,servers,service,error,ports}.rs
rust/crates/core/tests/{architecture,style,servers,service}.rs
rust/crates/infrastructure/src/{lib,json_repository,legacy}.rs
rust/crates/infrastructure/src/windows/{mod,adapters,dns}.rs
rust/crates/infrastructure/tests/{repository.rs,fixtures/}
rust/crates/cli/src/main.rs
.github/workflows/rust.yml
```

---

### Task 1: Baseline of the current app

**Files:**
- Create: `scripts/baseline/measure.ps1`, `docs/superpowers/baseline-2.3.md`

**Interfaces:**
- Produces: the numbers phases 2 and 4 are compared against.

- [ ] **Step 1: Write `measure.ps1 -ExePath <path>`**

It prints: install folder size in MB; process count; summed private memory in MB 30 seconds after launch; seconds from launch to a visible main window (median of 5 runs). It only stops processes it started.

- [ ] **Step 2: Run it against the installed 2.3.x app**

Run: `powershell -File scripts/baseline/measure.ps1 -ExePath "C:\Program Files\DNS Changer\DNS Changer.exe"`
Expected: four numbers. If the app is not installed, stop and ask the user to install it; do not download it.

- [ ] **Step 3: Record numbers, machine, app version and date in `baseline-2.3.md`**, plus the installer size shown on the latest GitHub release.

- [ ] **Step 4: Commit** `chore: record Electron baseline`

A clean VM is needed for the upgrade tests in phase 4. It does not block phase 1.

---

### Task 2: Workspace, checks and CI

**Files:**
- Create: `rust/Cargo.toml`, the three crate manifests and `lib.rs`/`main.rs`, `rust/crates/core/tests/architecture.rs`, `rust/crates/core/tests/style.rs`, `.github/workflows/rust.yml`
- Modify: `.gitignore` (add `rust/target/`)

**Interfaces:**
- Produces: crates `dnsc-core`, `dnsc-infrastructure`, `dnsc-cli`.

- [ ] **Step 1: Write the failing tests**

```rust
// architecture.rs
#[test]
fn core_does_not_touch_the_os() {
    for (path, text) in rust_sources("src") {
        for banned in ["windows_sys", "std::fs", "std::process"] {
            assert!(!text.contains(banned), "{path} uses {banned}");
        }
    }

    assert!(!include_str!("../Cargo.toml").contains("windows-sys"));
}

// style.rs: scans every crate's src
#[test]
fn methods_are_separated_by_a_blank_line() {
    assert_eq!(crowded_items(".."), Vec::<String>::new());
}

#[test]
fn style_check_catches_packed_methods() {
    assert!(has_crowded_item("    }\n    fn next() {}\n"));
}
```

`crowded_items` reports a line starting an item (`fn`, `pub fn`, `impl`, `struct`, `enum`, `#[`) that directly follows a closing `}`.

- [ ] **Step 2: Run** `cargo test --manifest-path rust/Cargo.toml`. Expected: compile failure, workspace missing.
- [ ] **Step 3: Create the workspace and the helper functions** (edition 2024, `resolver = "3"`).
- [ ] **Step 4: Add the CI workflow:** on push and pull request, `windows-latest`, running the three check commands from Global Constraints.
- [ ] **Step 5: Run** all three checks. Expected: pass.
- [ ] **Step 6: Commit** `chore: add Rust workspace and checks`

---

### Task 3: Model and server management

**Files:**
- Create: `core/src/{model,servers,error}.rs`, `core/tests/servers.rs`

**Interfaces:**
- Produces:
  - `Server { key, name: String, ipv4: Vec<Ipv4Addr>, ipv6: Vec<Ipv6Addr>, doh, dot: Option<String>, avatar: String, rate: f64, tags: Vec<String>, pinned: bool }`
  - `Settings { language: String, start_with_windows, auto_update, minimize_to_tray, use_analytics: bool, network_interface: InterfaceChoice }`; `InterfaceChoice::{Auto, Named(String)}`
  - `AppData { servers: Vec<Server>, settings: Settings, default_server: Option<Server> }` with `Default` equal to today's `servers.cosntant.ts` (4 servers) and `default-setting.contant.ts`
  - `NewServer { key: Option<String>, name: String, primary: String, secondary: Option<String>, avatar: String }`
  - `add_server(&mut AppData, NewServer) -> Result<Server, ValidationError>`, `delete_server(&mut AppData, key: &str)`, `toggle_pin(&mut AppData, key: &str) -> bool`
  - `ValidationError::{MissingPrimary, InvalidPrimary, InvalidSecondary, DuplicateAddresses}`

- [ ] **Step 1: Write the failing tests** (`input(primary, secondary)` builds a `NewServer`)

```rust
#[test]
fn rejects_bad_addresses() {
    let mut data = AppData::default();
    let cases = [
        ("", None, MissingPrimary),
        ("1.1.1", None, InvalidPrimary),
        ("1.1.1.1", Some("x"), InvalidSecondary),
        ("1.1.1.1", Some("1.1.1.1"), DuplicateAddresses),
    ];

    for (primary, secondary, expected) in cases {
        assert_eq!(add_server(&mut data, input(primary, secondary)).unwrap_err(), expected);
    }

    assert_eq!(data.servers.len(), 4);
}

#[test]
fn one_address_is_enough() {
    let server = add_server(&mut AppData::default(), input("9.9.9.9", None)).unwrap();

    assert_eq!(server.ipv4, [Ipv4Addr::new(9, 9, 9, 9)]);
}

#[test]
fn a_taken_key_gets_a_new_one() {
    let mut data = AppData::default();
    let mut new = input("9.9.9.9", None);
    new.key = Some("SHECAN".into());

    assert_ne!(add_server(&mut data, new).unwrap().key, "SHECAN");
}

#[test]
fn delete_and_pin_target_one_server() {
    let mut data = AppData::default();

    assert!(toggle_pin(&mut data, "SHECAN"));
    delete_server(&mut data, "ELECTRO");

    assert_eq!(data.servers.len(), 3);
    assert_eq!(data.servers.iter().filter(|server| server.pinned).count(), 1);
}
```

- [ ] **Step 2: Run** `cargo test -p dnsc-core --test servers`. Expected: FAIL, unresolved names.
- [ ] **Step 3: Implement.** Trim input; an empty secondary counts as none.
- [ ] **Step 4: Run** the checks. Expected: pass.
- [ ] **Step 5: Commit** `feat(core): server model and management`

---

### Task 4: DNS service

**Files:**
- Create: `core/src/{ports,service}.rs`, `core/tests/service.rs`
- Modify: `core/src/{model,error}.rs`

**Interfaces:**
- Consumes: `AppData`, `Server` (Task 3).
- Produces:
  - `Adapter { id: String, name: String, kind: AdapterKind, up: bool, has_gateway: bool, metric: u32 }`; `AdapterKind::{Wired, Wireless, Other}`
  - `trait DnsGateway { adapters() -> Vec<Adapter>; static_dns(id) -> Vec<Ipv4Addr>; set_dns(id, &[Ipv4Addr]); reset_dns(id); flush() }`, each returning `Result<_, DnsError>`
  - `trait AppDataRepository { load() -> Result<AppData, StoreError>; save(&AppData) -> Result<(), StoreError> }`
  - `DnsError::{NoActiveAdapter, AdapterNotFound, NoAddress, UnknownServer, AccessDenied, Os(u32)}`
  - `DnsService::new(gateway, repository)` with `connect(key)`, `disconnect()`, `status() -> Status`, `flush()`
  - `Status::{Disconnected, DefaultServer, Connected(Server), Unknown(Vec<Ipv4Addr>)}`
  - `AppData.connected_adapter: Option<String>`

Adapter choice: `Named` must match by name. `Auto` takes adapters that are up with a gateway, prefers `Wired`/`Wireless` over `Other`, then lowest metric.

- [ ] **Step 1: Write the failing tests** with an in-memory `FakeGateway` (records calls) and `FakeRepository`

| Test | Setup | Assertion |
|---|---|---|
| `auto_prefers_physical_over_vpn` | VPN metric 1, Ethernet metric 25, both with gateway | `connect("SHECAN")` sets `178.22.122.100`, `185.51.200.2` on Ethernet |
| `auto_without_gateway_fails` | no adapter has a gateway | `Err(NoActiveAdapter)`, no calls |
| `named_adapter_missing_fails` | `Named("Wi-Fi 2")` absent | `Err(AdapterNotFound)`, no calls |
| `disconnect_resets_the_connected_adapter` | connect on Ethernet, then only Wi-Fi has a gateway | `reset_dns` called with Ethernet's id |
| `disconnect_applies_default_server` | `default_server` = `9.9.9.9` | reset, then set `9.9.9.9` |
| `status_without_static_dns` | empty | `Disconnected` |
| `status_with_one_address` | saved server with one address is active | `Connected(that server)` |
| `status_for_default_server` | active equals default | `DefaultServer` |
| `status_for_unlisted_address` | `[4.4.4.4]` | `Unknown([4.4.4.4])` |
| `failed_set_is_not_recorded` | `set_dns` returns `AccessDenied` | error returned, `connected_adapter` is `None` |

- [ ] **Step 2: Run** `cargo test -p dnsc-core --test service`. Expected: FAIL.
- [ ] **Step 3: Implement.** Address lists compare in order, as today. `status` and `disconnect` use `connected_adapter` while it still exists, else the current choice.
- [ ] **Step 4: Run** the checks. Expected: pass.
- [ ] **Step 5: Commit** `feat(core): DNS service`

---

### Task 5: Storage and legacy import

**Files:**
- Create: `infrastructure/src/{json_repository,legacy}.rs`, `infrastructure/tests/repository.rs`, `infrastructure/tests/fixtures/{typical,quirks,truncated}.json`

**Interfaces:**
- Consumes: `AppDataRepository`, `AppData`, `StoreError::{Read, Write, Corrupt}`.
- Produces: `JsonAppDataRepository::new(path: PathBuf, legacy_path: PathBuf)`; `JsonAppDataRepository::for_current_user()`.

Fixtures follow the real shape: top keys `dnsList`, `settings`, `defaultServer`; server keys `key, name, servers, avatar, rate, tags, isPin`; settings keys `lng, startUp, autoUpdate, minimize_tray, network_interface, use_analytic`. They hold invented data. `quirks.json` has a BOM, a Persian server name, a one-address server, a duplicated address, an invalid address, a missing `isPin` and a missing `use_analytic`.

- [ ] **Step 1: Write the failing tests**

| Test | Assertion |
|---|---|
| `fresh_install_gets_defaults` | neither file exists: `load() == AppData::default()` |
| `imports_legacy_data` | `typical.json`: every server, every setting and the default server match |
| `import_keeps_every_server` | `quirks.json`: server count and Persian name preserved; duplicates collapsed; invalid address dropped, its server kept; `use_analytics == true` |
| `import_leaves_legacy_untouched` | legacy bytes identical after `load` and `save` |
| `new_file_wins_over_legacy` | after `save`, `load` returns the saved data |
| `corrupt_file_is_an_error` | `truncated.json` as either file: `Err(Corrupt)`, bytes unchanged |
| `save_replaces_atomically` | no temporary file remains; `load` equals what was saved |

- [ ] **Step 2: Run** `cargo test -p dnsc-infrastructure --test repository`. Expected: FAIL.
- [ ] **Step 3: Implement.** Save writes a sibling temporary file, syncs it, then renames over the target. Missing legacy keys take the values from `AppData::default()`.
- [ ] **Step 4: Run** the checks. Expected: pass.
- [ ] **Step 5: Commit** `feat(infrastructure): storage with legacy import`

---

### Task 6: Windows adapter list

**Files:**
- Create: `infrastructure/src/windows/{mod,adapters}.rs`

**Interfaces:**
- Consumes: `Adapter`, `AdapterKind`, `DnsError`.
- Produces: `WindowsDnsGateway::new()`; `pub(crate) fn list_adapters() -> Result<Vec<Adapter>, DnsError>`; `fn kind_from_if_type(u32) -> AdapterKind`.

`id` is the adapter GUID string and `name` the friendly name. Loopback and tunnel adapters are left out. Disabled adapters are not listed by this API; phase 2 adds them for the LAN/Wi-Fi switcher.

- [ ] **Step 1: Write the failing tests** (in `adapters.rs`)

```rust
#[test]
fn kind_comes_from_the_interface_type_not_the_name() {
    assert_eq!(kind_from_if_type(6), AdapterKind::Wired);
    assert_eq!(kind_from_if_type(71), AdapterKind::Wireless);
    assert_eq!(kind_from_if_type(53), AdapterKind::Other);
}

#[test]
fn lists_this_machine_adapters() {
    let adapters = list_adapters().unwrap();

    assert!(adapters.iter().any(|adapter| adapter.up));
    assert!(adapters.iter().all(|adapter| adapter.id.starts_with('{')));
}
```

- [ ] **Step 2: Run** `cargo test -p dnsc-infrastructure adapters`. Expected: FAIL.
- [ ] **Step 3: Implement** with `GetAdaptersAddresses` and `GAA_FLAG_INCLUDE_GATEWAYS`, retrying on `ERROR_BUFFER_OVERFLOW`. Read-only, safe on the development machine.
- [ ] **Step 4: Run** the checks. Expected: pass.
- [ ] **Step 5: Commit** `feat(windows): list network adapters`

---

### Task 7: Windows DNS operations

**Files:**
- Create: `infrastructure/src/windows/dns.rs`
- Modify: `infrastructure/src/windows/mod.rs`

**Interfaces:**
- Consumes: `DnsGateway`, `list_adapters`.
- Produces: `impl DnsGateway for WindowsDnsGateway`; `fn name_server_string(&[Ipv4Addr]) -> String`; `fn parse_name_servers(&str) -> Vec<Ipv4Addr>`; `fn error_from_code(u32) -> DnsError`.

`set_dns`, `reset_dns` and `static_dns` use `SetInterfaceDnsSettings` / `GetInterfaceDnsSettings` (version 1, `DNS_SETTING_NAMESERVER`); reset passes an empty string. `flush` runs `%SystemRoot%\System32\ipconfig.exe /flushdns` and checks only the exit code.

The API exists from Windows 10 build 19041. Load it at run time; on older builds use `netsh.exe` by full path for set and reset (`interface ipv4 set dnsservers`), and read static DNS from the registry value `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{id}\NameServer`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn name_servers_round_trip() {
    let list = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

    assert_eq!(name_server_string(&list), "1.1.1.1,1.0.0.1");
    assert_eq!(parse_name_servers("1.1.1.1 1.0.0.1"), list);
    assert_eq!(parse_name_servers(""), []);
}

#[test]
fn access_denied_is_named() {
    assert_eq!(error_from_code(5), DnsError::AccessDenied);
    assert_eq!(error_from_code(87), DnsError::Os(87));
}
```

- [ ] **Step 2: Run** `cargo test -p dnsc-infrastructure dns`. Expected: FAIL.
- [ ] **Step 3: Implement.** `set_dns` with an empty slice returns `NoAddress`.
- [ ] **Step 4: Run** the checks. Expected: pass.
- [ ] **Step 5: Commit** `feat(windows): read, set and reset DNS`

---

### Task 8: Developer CLI and real round trip

**Files:**
- Create: `cli/src/main.rs`, `infrastructure/tests/round_trip.rs`
- Modify: `.github/workflows/rust.yml`

**Interfaces:**
- Consumes: `DnsService`, `WindowsDnsGateway`, `JsonAppDataRepository`.
- Produces: `dnsc adapters | status | connect <key> | disconnect | flush`.

- [ ] **Step 1: Write the ignored test**

```rust
#[test]
#[ignore = "changes real DNS: CI runner or VM only"]
fn dns_round_trip() {
    let gateway = WindowsDnsGateway::new();
    let adapter = gateway.adapters().unwrap().into_iter().find(|a| a.has_gateway).unwrap();
    let before = gateway.static_dns(&adapter.id).unwrap();
    let wanted = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

    gateway.set_dns(&adapter.id, &wanted).unwrap();
    assert_eq!(gateway.static_dns(&adapter.id).unwrap(), wanted);

    gateway.reset_dns(&adapter.id).unwrap();
    assert!(gateway.static_dns(&adapter.id).unwrap().is_empty());

    if !before.is_empty() {
        gateway.set_dns(&adapter.id, &before).unwrap();
    }
}
```

- [ ] **Step 2: Implement the CLI** with `std::env::args`; errors print as one line with a non-zero exit code.
- [ ] **Step 3: Add a CI step:** `cargo test --manifest-path rust/Cargo.toml --test round_trip -- --ignored`.
- [ ] **Step 4: Run locally (read-only):** `cargo run -p dnsc-cli -- adapters` and `-- status`. Expected: your adapters and current state.
- [ ] **Step 5: Commit** `feat(cli): developer tool and DNS round-trip test`
- [ ] **Step 6: Ask the user before pushing**, then confirm the CI run passes. Phase 1 is done only when the round trip is green.

---

## Left for later plans

- Theme choice lives in the old app's browser storage, not in the JSON file; phase 4 decides how to carry it over.
- IPv6 and DoH/DoT fields exist in the model; using them is phase 7.
