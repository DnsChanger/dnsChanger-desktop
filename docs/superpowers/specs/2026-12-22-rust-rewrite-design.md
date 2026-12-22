# DNS Changer: rewrite in Rust

Date: 2026-12-22. Status: draft, awaiting approval.

## Intent

The Electron app is slow and heavy, and many people depend on it. Replace it
without breaking existing installs, and fix the problems users reported.

## Goals

- Smaller download, faster startup, less memory, measured against 2.3.x.
- Every current feature on Windows, Linux and macOS.
- Existing users upgrade through the normal update and keep servers and settings.
- The reported problems that are still in the code get fixed (table below).

## Non-goals

Mobile apps, tunnel/VPN mode, DNSCrypt, a redesign of the screens.

## Anti-goals

A release that loses saved servers, leaves a machine with broken DNS, or
strands users on the old version.

## Constraints

- Users update via electron-updater from GitHub releases.
- The current NSIS installer is per-machine with `deleteAppDataOnUninstall: true`.
- Some users have restricted internet, so install must not depend on downloads
  (this includes the WebView2 runtime on older Windows 10).
- `dnschanger-store.liara.run` requests must be made from Rust, so the new
  webview origin cannot trigger CORS errors.

## Approaches

| Approach | Gain | Cost |
|---|---|---|
| **Tauri 2, keep React UI (chosen)** | Small download, one UI to keep | Still a web engine |
| Native Rust UI | Lowest memory | Rebuild every screen; Persian RTL is harder |
| Stay on Electron, fix bugs only | Cheapest | Does not solve size or memory |

## Architecture

- `core` crate: servers, settings, DNS rules. No OS calls.
- `infrastructure` modules: the only code that touches the OS, files or network
  (repositories for settings and servers; one DNS adapter per OS). Enforced by
  an architecture test.
- Tauri shell: commands that call `core`; React UI calls those commands.
- Windows DNS uses the IP Helper API (`GetAdaptersAddresses`,
  `SetInterfaceDnsSettings`), with `netsh` only as a fallback for old builds.
  This removes parsing of localized command output and is faster.
- Privileged operations run in a small background service installed once; the UI
  runs without administrator rights. The service accepts only the fixed set of
  operations, validates every argument and serves only the local user.
- The server model holds IPv4, IPv6 and DoH/DoT fields from the start.
- rustfmt, clippy and Biome, with the blank-line style check.

## Phases

Each phase gets its own plan and ends with something testable.

| # | Phase | Done when |
|---|---|---|
| 0 | Baseline: measure 2.3.x (size, startup, memory); save real settings files as fixtures; set up clean VMs | Numbers and fixtures recorded |
| 1 | Windows core in Rust: adapters, set/clear/read DNS, flush, storage, import of old data | Tests pass; DNS round trip works on a VM |
| 2 | Tauri app with the existing screens: tray, languages, themes, ping, benchmark, tools, ads, analytics opt-out | Feature checklist matches 2.3.x |
| 3 | Service, start with Windows, minimize to tray | Survives reboot; no password or UAC prompt per connect |
| 4 | Upgrade path, code signing, staged Windows release | 2.3.x updates itself on a VM and keeps all data |
| 5 | Linux: NetworkManager and systemd-resolved; deb, rpm, AppImage, AUR; x64 and ARM64 | Tested on Ubuntu, Fedora, Arch |
| 6 | macOS: all network services, restore DHCP; Intel and Apple Silicon; signed and notarized | Tested on both chips |
| 7 | New features: IPv6, DoH/DoT, pick fastest automatically, reset DNS on quit, Italian, screen reader labels | Each shipped separately |

Linux and macOS stay on the Electron build until their phase ships.

## Issue coverage

All 171 issues are closed on GitHub. "Still present" below comes from reading
the current code, not from the GitHub status. Nothing was reproduced yet.

| Theme | Issues | Today | Phase |
|---|---|---|---|
| Missing `wmic` | 74 103 104 115 123 138 139 140 141 142 144 146 150 159 162 163 164 165 167 172 184 192 193 194 205 207 | `wmic` removed in 2.3.6; regression test | 1 |
| "Unknown error", adapter not found, permission | 11 82 98 106 112 113 185 | Still present: depends on English `netsh` output and a gateway | 1 |
| Wrong connected state, IPv6 not cleared | 54 75 86 136 | Likely present: needs two IPv4 servers to report connected | 1 |
| Start with Windows fails | 66 102 116 121 | Likely present: elevated apps are skipped at login | 3 |
| Admin rights or password each time | 15 64 | Still present | 3, 5 |
| Size, memory, slow start | 6 67 78 | Electron cost | 2 |
| Blank screen, images, icons | 1 2 38 40 48 220 | Fixed or Electron-specific; test on VMs | 2 |
| UI and UX | 14 16 17 18 19 20 27 28 34 57 65 68 70 95 105 215 | Mostly done; keep, and verify live theme switching (18) | 2 |
| Settings, languages, analytics | 9 52 101 | Italian missing | 2, 7 |
| Store and CORS errors | 132 133 | Fixed once; new origin would reopen it | 2 |
| Antivirus, SmartScreen | 33 42 114 118 | Unsigned builds | 4 |
| Installer and packaging (Windows) | 43 69 187 186 | Keep portable zip and folder choice | 4 |
| Linux: crash, sandbox, dependencies | 80 85 92 93 96 119 130 216 | Electron-specific; Tauri has its own library needs | 5 |
| Linux: DNS does not apply | 94 109 | Still present: overwrites `/etc/resolv.conf` | 5 |
| Linux packaging and builds | 12 77 99 160 179 | | 5 |
| macOS: DNS and flush | 91 108 | Still present: only Wi-Fi and Ethernet; `sudo` without terminal | 6 |
| macOS: will not install or open, Intel/ARM | 44 72 90 120 126 137 156 221 | Unsigned; missing builds | 6 |
| Build for 32-bit x86 | 41 | Not planned | none |
| IPv6, DoH, DoT | 30 59 62 | Unmerged branches `feat/ipv6`, `feat/doh-dot-support` | 7 |
| Automation | 60 63 65 87 198 | Benchmark exists; scheduler (60) deferred | 7 |
| Accessibility | 107 | Still present | 7 |
| Flush DNS | 58 | Exists | 1 |
| Out of scope | 25 50 55 97 | DNSCrypt, tunnel, mobile, Discord access | none |
| Repository chores | 23 24 29 53 100 183 | CI tests and checks in phase 0; rest not app work | 0 |
| Empty or noise | 46 76 155 174 180 195 | Too little detail; 76 covered by add-server tests | none |
| Requests to add DNS servers | 110 111 128 131 143 145 147 148 149 152 153 154 158 161 166 168 169 170 171 173 175 176 178 181 182 188 189 190 191 196 197 199 200 201 202 203 204 206 | Server list is data on the `store` branch, not app code. Only 4.2.2.4 (131) is worth adding; other missing IPs look like typos or junk | none |
| Unreadable report | 151 | No content | none |
