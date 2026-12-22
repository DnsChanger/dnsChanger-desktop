# Rust Rewrite, Phase 5: Linux Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans to implement this
> task by task. Do not dispatch subagents without the owner's approval. Steps use checkboxes.

**Goal:** The Rust app runs on Linux, changes DNS there, and takes over from 2.3.14.

**Architecture:** `core` is unchanged apart from two errors and the release parser. A new
`infrastructure/src/linux/` implements the existing ports over NetworkManager or
systemd-resolved. A root systemd service speaks the existing JSON protocol over a Unix socket.

**Tech Stack:** Rust 2024, Tauri 2.13, tokio, `libc` (peer credentials), `rustls`, `nmcli`,
`resolvectl`, systemd.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-rewrite-phase-5-linux-design.md`

## Global Constraints

- Branch: `feat/rust-rewrite`. Nothing goes to `main`; no release; push only as the owner allowed.
- Never change DNS, services or startup on the development machine. Tests that change a system are
  `#[ignore]` and run only on CI runners or VMs.
- Commits carry no AI attribution.
- Linux code is built and tested on CI (the development machine is Windows).
- Only `infrastructure` touches the OS; `app/src/platform.rs` is the only chooser.
- Package `dnschanger`; binary `/usr/bin/dns-changer`; service `/usr/lib/dnschanger/dnsc-service`;
  socket `/run/dnschanger/service.sock`; state `/var/lib/dnschanger/`.
- Tools by absolute path, cleared environment plus `LC_ALL=C`, arguments as a list, no shell.
- Floor: Ubuntu 22.04, Debian 12, Fedora 36, Arch. x86_64 and ARM64.
- `cargo fmt`, clippy with `-D warnings`, Biome and the blank-line style check pass after each task.

## Review Focus

1. Connect twice, then disconnect: the original DNS comes back, not the first server (Task 3).
2. A profile name with `:` or `\`, or in Persian, is read correctly (Task 3).
3. Reset on a static-IP profile with its own DNS keeps that DNS (Task 3).
4. Resolver ignores the change: it is undone and reported, never "connected" (Task 5).
5. Removing the package while connected restores DNS (Task 9).

---

### Task 1: Linux builds on CI

**Files:** Modify `.github/workflows/rewrite.yml`, `rust/crates/infrastructure/Cargo.toml`,
`rust/crates/app/Cargo.toml`. Create `rust/crates/app/tauri.linux.conf.json`.

**Produces:** a `linux` job on `ubuntu-22.04` and `ubuntu-22.04-arm` running fmt, clippy and
tests; `reqwest` uses `rustls` on Linux and `native-tls` on Windows (target-specific tables).

- [ ] Add the job; install `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev rpm`.
- [ ] Set `productName: "dnschanger"`, `mainBinaryName: "dns-changer"`, targets
      `["deb","rpm","appimage"]`, a `desktopTemplate` with `Name=DNS Changer`.
- [ ] Build once and check: `dpkg-deb -f *.deb Package` and `rpm -qp --qf '%{NAME}' *.rpm` print
      `dnschanger`; the menu entry is `usr/share/applications/dnschanger.desktop`. If the pinned
      bundler differs, stop and update the spec.
- [ ] Commit.

### Task 2: Shared protocol and routing

**Files:** Create `infrastructure/src/protocol.rs`, `infrastructure/src/routed.rs`. Modify
`windows/pipe.rs`, delete `windows/routed.rs`, `core/src/error.rs`, `infrastructure/tests/routed.rs`.

**Produces:**
- `protocol::{Request, Response, SendError}` (moved unchanged, plus the two new error names).
- `trait Channel { fn send(&self, operation: &Operation) -> Result<(), SendError>; }`
- `Routed<G, N, C: Channel>`
- `DnsError::Unsupported` ("this system is not supported"), `DnsError::NotApplied` ("the system did
  not use the new DNS"), `DnsError::Os` message `system error {0}`.

- [ ] Test `new_errors_survive_the_channel`: both round-trip through `Response`.
- [ ] Move the code; existing Windows tests pass unchanged on both CI jobs. Commit.

### Task 3: NetworkManager backend

**Files:** Create `infrastructure/src/linux/{mod,tool,nmcli,state}.rs`, fixtures in
`infrastructure/tests/fixtures/nmcli/`.

**Produces:**
- `trait Tools { fn run(&self, tool: &str, arguments: &[&str]) -> Result<String, DnsError>; }`,
  `SystemTools`.
- `NetworkManager<T: Tools>::{active_profile(device) -> Result<Option<Uuid>>, static_dns(device),
  set_dns(device, &[Ipv4Addr]), reset_dns(device)}`.
- `SavedProfiles::{new(path), keep(uuid, Previous), take(uuid) -> Option<Previous>}` where
  `Previous { dns: String, ignore_v4: bool, ignore_v6: bool }`; `keep` never overwrites.

- [ ] Tests, with a recording fake `Tools`:
      `set_edits_the_profile_then_reapplies` (exact argument lists, both `ignore-auto-dns yes`),
      `second_set_keeps_the_first_saved_values`,
      `reset_restores_static_dns` (saved `9.9.9.9` is written back),
      `reset_without_saved_values_returns_to_automatic`,
      `terse_output_is_unescaped` (`Home\:5G`, `a\\b`, `خانه`).
- [ ] Implement with `nmcli -t` / `-g` and `connection modify uuid`, `device reapply`. Commit.

### Task 4: Adapters and systemd-resolved

**Files:** Create `linux/{adapters,resolved}.rs`, fixtures for `/proc/net/route` and `/sys`.

**Produces:**
- `adapters::list(sys: &Path, route: &Path) -> Result<Vec<Adapter>, DnsError>`; `id == name`.
- `Resolved<T: Tools>::new(tools, drop_in: PathBuf)` with `static_dns`, `set_dns`, `reset_dns`.

- [ ] Tests: `only_hardware_is_wired_or_wireless` (veth, docker0, tun are `Other`),
      `gateway_and_metric_come_from_the_route_table`,
      `drop_in_holds_dns_and_route_all_domain` (file is exactly
      `[Resolve]\nDNS=1.1.1.1 1.0.0.1\nDomains=~.\n`), `reset_deletes_the_drop_in`,
      `reset_without_a_drop_in_succeeds`.
- [ ] Implement. Commit.

### Task 5: The gateway

**Files:** Create `linux/gateway.rs`, `infrastructure/tests/linux_round_trip.rs` (ignored).

**Consumes:** Tasks 3 and 4. **Produces:** `LinuxDnsGateway<T>` implementing `DnsGateway`.

- [ ] Tests: `network_manager_is_preferred`, `resolved_when_nm_does_not_manage_the_device`,
      `neither_is_unsupported_and_writes_nothing`,
      `a_change_the_resolver_ignores_is_undone` (returns `NotApplied`, reset was called),
      `flush_without_a_cache_succeeds`.
- [ ] Implement backend choice, the applied check (`resolvectl dns`, else `resolv.conf`) and flush.
- [ ] CI: dummy interface managed by NM, set, read, reset; same with resolved on a second job. Commit.

### Task 6: The service

**Files:** Create `linux/{socket,session,service_install}.rs`,
`infrastructure/tests/service_socket.rs`. Modify `service/src/{main,host,install}.rs` (per-OS).

**Produces:**
- `socket::{SOCKET_PATH, UnixChannel { path, trusted_uid: Option<u32> }, serve(path, handler,
  allowed: fn(u32) -> bool, stop)}`; same size and time limits as the pipe.
- `session::is_local_user(uid: u32) -> bool`; uid 0 is allowed.
- `install()` writes `/etc/systemd/system/dnschanger.service` and enables it when run from an
  AppImage; packages ship the unit in `/usr/lib/systemd/system/`.
- `dnsc-service restore` resets every saved profile and the drop-in; `uninstall` calls it first.

- [ ] Tests: `round_trip_over_a_temp_socket`, `a_refused_user_gets_access_denied`,
      `a_server_owned_by_another_user_is_no_service`, `garbage_does_not_stop_the_server`,
      `set_interface_is_unsupported`, `session_states` (fixtures: active local allowed; remote,
      closing and system accounts refused).
- [ ] Implement. CI: install the service, run `service_round_trip` as a normal user. Commit.

### Task 7: App, CLI, storage

**Files:** Modify `app/src/{main,platform,window,commands}.rs`, `cli/src/main.rs`,
`json_repository.rs`, `log.rs`, `app/tests/architecture.rs`, `app/bridge.ts`, language files that
say "Windows". Create `linux/{startup,shutdown,ping}.rs`.

**Produces:**
- `JsonAppDataRepository::for_current_user()` uses `$XDG_CONFIG_HOME` or `~/.config`, legacy
  `dnschanger/dnsChangerStore_1.9.0.json`.
- `Startup::{for_current_user(), enable(exe), disable()}` writing
  `autostart/dnschanger.desktop` with `--startup`.
- `platform.rs` gains a Linux `imp`; `commands.rs` imports `ping` from `platform`.
- `get_state` also returns `os`; `bridge.ts` uses it instead of `'win32'`.

- [ ] Tests: `imports_the_linux_2_3_data_file` (fixture saved from a real 2.3.14 install),
      `autostart_entry_uses_the_appimage_path`, `shutdown_rounds_up_to_minutes` (90 s is `+2`),
      `ping_time_is_parsed` (`time=12.3 ms` is 12), bridge test for `os: 'linux'`,
      architecture test bans `LinuxDnsGateway` outside `platform.rs`.
- [ ] Linux window behaviour: connected tray icon, menu-only tray, quit instead of hide when
      `org.kde.StatusNotifierWatcher` has no owner; exit at once if `APPIMAGE_EXIT_AFTER_INSTALL`;
      strip AppImage library variables from child processes.
- [ ] AppImage service: `linux/appimage_service.rs` with `needed(installed: Option<u32>, bundled: u32)
      -> bool` comparing protocol versions (`protocol::VERSION`, reported by `dnsc-service
      version`). On the first connect with `NoService`, or when needed, copy the service to a new
      `0700` temporary folder and run `pkexec <copy> install`. A declined prompt is
      `AccessDenied`. Tests: `same_protocol_asks_nothing`, `older_protocol_reinstalls`.
- [ ] Mock mode still builds and runs on Windows. Commit.

### Task 8: Updates

**Files:** Modify `core/src/update.rs`, `infrastructure/src/update.rs`, `app/src/platform.rs`,
`scripts/release/latest-yml.mjs` and its test. Create `linux/installer.rs`.

**Produces:**
- `parse(yml: &str, extension: &str) -> Option<Release>` reads the matching `files` entry.
- `installer::Kind::{AppImage(PathBuf), Deb, Rpm, Aur}` and `detect()` (`APPIMAGE`, else
  `/usr/lib/dnschanger/package-type`).
- `installer::run(kind, file)`: AppImage replaces itself; deb and rpm through `pkexec`; AUR does
  nothing.
- `latestYml({ files: [{name, bytes}], version, date, staging, minimumSystemVersion })`.

- [ ] Tests: `picks_the_deb_entry_and_its_hash`, `a_missing_extension_is_none`, existing `.exe`
      tests unchanged, `aur_never_downloads`, `appimage_keeps_a_custom_file_name`,
      yml test with three files and `minimumSystemVersion: 5.15.0`, AppImage first.
- [ ] Implement. Commit.

### Task 9: Packages

**Files:** Create `rust/crates/app/linux/{dnschanger.service,postinst,preinst,prerm,postrm,
rpm-post,rpm-preun}`, `packaging/aur/{PKGBUILD,dnschanger.install}`,
`scripts/release/package.sh`, `scripts/release/test-linux-packages.sh`.

**Produces:** `package.sh <version>` writing
`DNS-Changer-linux-{x86_64,amd64,x86_64}-<version>.{AppImage,deb,rpm}`, the ARM64 equivalents
(`arm64`, `arm64`, `aarch64`) and `latest-linux.yml` or `latest-linux-arm64.yml`.

- [ ] Dependencies: deb `libwebkit2gtk-4.1-0`, `libayatana-appindicator3-1`, `iputils-ping`; rpm by
      library file, such as `libwebkit2gtk-4.1.so.0()(64bit)`.
- [ ] `preinst` on an upgrade from 2.x without `webkit2gtk-4.1` exits 1 and sets `autoUpdate` to
      false in the data file of `PKEXEC_UID`, running as that user.
- [ ] `prerm`/`preun` on removal only (`remove`, or `$1 = 0`): `dnsc-service restore`, disable.
- [ ] Container tests in Ubuntu 22.04, Ubuntu 24.04, Fedora and Arch: install, service active,
      connect on a dummy interface, remove, DNS restored, launch under `xvfb-run` with `--verify`.
      Commit.

### Task 10: Upgrade from 2.3.14, release workflow, checklist

**Files:** Create `scripts/release/test-linux-upgrade.sh`, `docs/superpowers/phase-5-checklist.md`.
Modify `.github/workflows/release-app.yml`, `README.md`, `scripts/release/testkit/`.

- [ ] CI upgrade test per format: install 2.3.14, seed data, run the old updater's own commands
      (`dpkg -i` then `apt-get install -f -y`; `dnf install --nogpgcheck -y`; AppImage replace).
      Assert: one package, `/usr/bin/dns-changer` present after the old removal script ran, data
      imported, old file unchanged.
- [ ] Same on a Debian 11 container: 2.3.14 is still installed and its auto update is off.
- [ ] Split `release-app.yml` into Windows, Linux x86_64, Linux ARM64 and publish jobs; carry over
      only `*mac*` files. Do not run it.
- [ ] README: AppImage service removal, tray on GNOME, supported systems.
- [ ] VM checklist from the spec's Testing section; the owner runs or delegates it. Commit.

**Done when:** CI is green on both architectures and the VM checklist is filled in for Ubuntu,
Fedora and Arch.
