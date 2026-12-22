# Rust rewrite, phase 5: Linux

Date: 2026-12-22. Status: approved by the owner on 2026-12-22, with the recommended answers below. Nothing is implemented.

Extends [the rewrite spec](2026-12-22-rust-rewrite-design.md).

## Intent

Linux users move from the Electron 2.3.14 build to the Rust app through the normal update,
keep their servers and settings, and get an app that opens and whose DNS change applies.

## Goals

- Connect, disconnect, status and flush on NetworkManager and on systemd-resolved.
- No password per connect.
- deb, rpm, AppImage and an AUR package, x86_64 and ARM64.
- 2.3.14 installs (deb, rpm, AppImage) update themselves without losing data or the app.
- Tested on Ubuntu, Fedora and Arch.

## Non-goals

- IPv6 servers, DoH, DoT (phase 7).
- The adapter list, adapter chooser and LAN/Wi-Fi switch. The screens show them on Windows only,
  in 2.3.x too, so Linux has nothing to keep.
- Flatpak, Snap, distro repositories.
- Editing `/etc/resolv.conf`.

## Anti-goals

A machine left without working DNS, an update that removes the app, a "connected" screen while
the DNS is not used.

## What the code and the issues show

| Finding | Effect |
|---|---|
| 2.3.14 overwrites `/etc/resolv.conf` and restarts `systemd-networkd` | DNS does not apply (94, 109). Its "disconnect" sets public resolvers instead of restoring |
| It asks for a password on every change (`sudo-prompt`) | 64, 15 |
| Its interface list is empty and the screens hide the adapter features | Network choice is always automatic on Linux |
| Its "start with system" call does nothing on Linux | Nothing to migrate; the Rust app adds a real one |
| Packages are named `dnschanger`, installed in `/opt/DNS Changer`, data in `~/.config/dnschanger/` | The new packages keep the name; the importer reads that folder |
| Its updater installs deb with `dpkg -i` (then `apt-get install -f -y`), rpm with zypper, dnf, yum or rpm, and replaces an AppImage in place | See "Upgrade from 2.3.14" |
| Its package removal script runs during upgrades too, and removes `/usr/bin/dnschanger` | For rpm it runs after the new files are in place, so the new binary must have another name |
| The two AUR packages are maintained by other people | We cannot update them |

Issue check, from reading the code and the reports (nothing reproduced yet):

| Issues | Cause | With Tauri |
|---|---|---|
| 80 96 130 216, 93 | Chromium sandbox on Ubuntu 24.04; running with sudo | No Chromium; the app never runs as root |
| 109, 92, 179 | Missing `libffmpeg.so`, Electron packaging, AUR launcher | Gone with Electron; our PKGBUILD gets a launch test |
| 85 | rpm dependency named for one distro only | Depend on library files, not package names |
| 160 | Space in the install path | New paths have none |
| 119 | Does not open, no log | Launch test on each distro |
| 94 109 | DNS does not apply | New backends, plus a check that it applied |
| 64 15 | Password every time | Root service |
| 12 99 77 | AUR, ARM, distro repositories | AUR and ARM here; distro repositories not planned |

## Approaches

**Who makes the privileged change**

| Approach | Gain | Cost |
|---|---|---|
| **Root systemd service (recommended)** | No prompts; same design and code as Windows; works for every package | A service to install and remove; AppImage needs one prompt |
| Polkit rule, app talks to NetworkManager itself | No daemon | The rule lets any local program change any connection; AppImage cannot install it |
| `pkexec` for each change | Simplest | A password every time, which is issue 64 |

**How to talk to NetworkManager**

| Approach | Gain | Cost |
|---|---|---|
| **`nmcli`, terse output (recommended)** | Keeps Wi-Fi passwords safe when editing a profile; no new dependency | Runs a tool; needs care with its escaping |
| D-Bus (`zbus`) | Typed, no processes | Rewriting a profile over D-Bus can drop its secrets unless handled by hand |

## Design

### Backends

Chosen at each operation, in this order:

1. **NetworkManager** runs and manages the default-route device.
2. Otherwise **systemd-resolved** runs.
3. Otherwise: a clear "this system is not supported" message. Nothing is written.

Adapter `id` and `name` are the interface name. Kind comes from the device type; only devices
with hardware behind them count as wired or wireless. Gateway and metric come from the routing
table. The existing `chosen()` rule in `core` then works unchanged.

**NetworkManager.** Set: on the active profile of the device, `ipv4.dns` to the server,
`ipv4.ignore-auto-dns yes`, `ipv6.ignore-auto-dns yes`, then `device reapply` (the link stays up).
IPv6 is ignored while connected because a router-advertised resolver would otherwise still be
used. It persists across reboots, as on Windows.

Before the first change to a profile, the service saves its previous DNS values in
`/var/lib/dnschanger/`, keyed by profile UUID. Reset restores those values, not "automatic", so
a hand-configured static DNS survives. A second connect does not overwrite the saved values.

**systemd-resolved.** Set: write `/etc/systemd/resolved.conf.d/dnschanger.conf` with `DNS=` and
`Domains=~.`, then restart resolved. Reset: delete the file, restart. One file, persistent, and
removing it restores the system. It is system-wide, not per adapter.

**Did it apply?** After a set, the service checks the resolver the system really uses (resolved's
status, else `/etc/resolv.conf`). If the server is not there, the change is undone and reported.
This catches unmanaged or locked `resolv.conf` files.

**Flush.** `resolvectl flush-caches`, else `nscd -i hosts`, else success: there is no cache.

**VPNs.** A VPN that routes all DNS keeps doing so; the check above reports it.

### Service

- `dnsc-service run` under systemd; `install` and `uninstall` as on Windows.
- Unix socket `/run/dnschanger/service.sock`, same JSON protocol as the pipe.
- The caller is identified by `SO_PEERCRED`. Allowed: root, and users with an active local
  session, the equivalent of Windows "interactive users". SSH sessions and system accounts are
  refused.
- The app trusts the socket only when the peer is root.
- Operations pass through the existing `privileged::execute`. Tools run by absolute path with a
  cleared environment and no shell. `SetInterface` returns "not supported".

### The app

- Data in `$XDG_CONFIG_HOME/com.dnschanger.desktop/`, import from `~/.config/dnschanger/`.
- Start with the system: `~/.config/autostart/dnschanger.desktop` with `--startup`. For an
  AppImage it points at `$APPIMAGE`.
- Tray: menu only. Linux sends no click events and has no tooltip or window badge, so the
  connected state is shown by changing the tray icon.
- GNOME without the AppIndicator extension (Fedora's default) shows no tray. If no tray host is
  registered, closing the window quits instead of hiding it.
- Ping: the system `ping`, C locale. Shutdown: `shutdown -h +minutes` as the user, as today.
- Screens: `os` reports `linux`, so Windows-only parts hide as before. Texts that say "Windows"
  get a neutral wording. `DnsError::Os` stops saying "Windows error".
- Programs started from the AppImage (`nmcli`, `pkexec`, the browser) get the AppImage's library
  variables removed.
- TLS uses `rustls` with the system certificates on Linux, so an AppImage built on Ubuntu finds
  certificates on Fedora.

### Packages

| File | Service | Updates |
|---|---|---|
| deb | Installed and started by the package | Download, check SHA-512, `pkexec apt-get install` |
| rpm | Same | Same, with dnf or zypper |
| AppImage | Installed on first connect with one `pkexec` prompt | Replaces itself |
| AUR `dnschanger-bin` (repackages our deb) | Enabled by the install hook | pacman only |

- Package name `dnschanger`, main binary `/usr/bin/dns-changer`, service in
  `/usr/lib/dnschanger/`, menu entry `dnschanger.desktop` named "DNS Changer".
- Removing a package (not upgrading it) restores DNS first, then removes the service.
- An AppImage cannot run anything when deleted. `dnsc-service uninstall` removes its service; the
  command goes in the README.
- The AppImage copies the service to a temporary file before `pkexec`, because root cannot read
  an AppImage mount. A program running as the same user could swap that file before the password
  is typed. Any per-user download has this risk.
- After an AppImage update, an older service is replaced, with one prompt, only if the protocol
  changed.

Built on Ubuntu 22.04 (x86_64 and ARM64 runners). That sets the floor: Ubuntu 22.04, Debian 12,
Fedora 36, Arch. Older systems do not have `webkit2gtk-4.1`.

### Upgrade from 2.3.14

The new release carries `latest-linux.yml` and `latest-linux-arm64.yml` in the format the old
updater reads.

- **AppImage:** self-contained, so it needs no downloads. The new app must exit at once when
  `APPIMAGE_EXIT_AFTER_INSTALL` is set, or the old app hangs while quitting.
- **deb:** `dpkg -i` with a missing library, followed by `apt-get install -f`, can **remove** the
  app when the library cannot be fetched. So a `preinst` script aborts unless `webkit2gtk-4.1`, the Ayatana appindicator library and `ping` are
  already installed. 2.3.14 then stays, and the script turns its auto update off so it does not
  prompt every two hours. Fresh installs through apt are not affected: apt installs dependencies
  first.
- **rpm:** dnf and zypper resolve dependencies before touching anything.
- **Old systems:** `minimumSystemVersion: 5.15.0` (a kernel version) keeps the oldest ones from
  taking the update. It is only a rough filter; the `preinst` check is the real one.
- Settings and servers are imported on first start; the old file is left as it was.
- `/etc/resolv.conf` edits made by 2.3.14 are left to NetworkManager or resolved, which rewrite
  the file. A locked or hand-made one is caught by "Did it apply?".

### Release

`release-app.yml` becomes: build jobs (Windows, Linux x86_64, Linux ARM64), then one publish job.
While macOS is on Electron its files are still carried over; Linux files are no longer carried.

### Testing

- Unit tests on every backend, with command output fixtures.
- CI: a NetworkManager **dummy** interface for the connect and reset round trip; a second job for
  resolved. Package install, upgrade from 2.3.14 and removal in Ubuntu, Fedora and Arch
  containers with systemd. All on throwaway machines.
- By hand in VMs before release: GNOME (Ubuntu, Fedora) and KDE (Arch); Wi-Fi; reboot; VPN;
  tray; NVIDIA if available (WebKit can show a blank window there); the real in-app update.
- Nothing is installed or changed on the development machine.

## Risks

- ARM64 gets CI install tests; a real ARM desktop may not be available.
- The Tauri package naming used here was read from the bundler's `dev` branch. The first task
  confirms it on the pinned version.
- Desktop proxy settings are not read (only proxy environment variables).
- AppImage users with a desktop shortcut lose it: the updater renames the file to the new version.

## Owner decisions (recommendations approved 2026-12-22)

| # | Question | Decision |
|---|---|---|
| 1 | May any signed-in local user change DNS without a password, as on Windows? | Yes |
| 2 | deb users without `webkit2gtk-4.1` stay on 2.3.14 with auto update off and must install 3.x by hand. Accept? | Yes. The alternative risks removing the app |
| 3 | Systems with neither NetworkManager nor resolved are no longer supported. Accept? | Yes. Writing `resolv.conf` is what broke before |
| 4 | AUR: publish our own `dnschanger-bin` (needs your AUR account), or give the PKGBUILD to the current maintainers? | Ask them first, publish our own if no answer |
| 5 | Testing needs pushes to a `feat/rust-rewrite` branch for CI. Allowed per push, or for the whole phase? | Whole phase, that branch only |
| 6 | Who runs the VM checks? | Owner, or VMs you set up for me |
