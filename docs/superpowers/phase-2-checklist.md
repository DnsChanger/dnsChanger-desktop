# Phase 2 checklist: Tauri app against 2.3.x

Checked on 2026-12-22, Windows 11. "Checked" means seen working in the running app.
Nothing that changes DNS, adapters or power state was run on the development machine.

## Checked

- Home, Explore (29 store servers with pings), Tools menu and Settings render.
- Legacy settings and servers are read; status shows Disconnected.
- Add, pin and delete a server; duplicate addresses give the translated message.
- Saving settings; Persian switches the layout to right to left.
- Ping, benchmark and the adapter list.
- Close to tray, reopen by launching again, and exit with the tray option off.
- The release build renders.

## Not checked

- Connect, disconnect and flush: needs a VM or the CI round-trip test.
- LAN / Wi-Fi switching and scheduled shutdown (they change the system).
- Add-server, benchmark and network-interface dialogs; LAN switcher, My IP and Shutdown pages.
- Tray icon and its menu, taskbar badge, notifications, error dialogs, external links,
  log file, developer tools, window dragging, light theme.
- The elevation prompt's effect on connect.

## Deferred

- Start with Windows (phase 3): the switch does nothing.
- Update check and install, theme import (phase 4).

## Differences and known gaps

- The screens show version 2.3.11 (from `package.json`); the Rust app is 3.0.0.
- The adapter list includes virtual and VPN adapters; the LAN switcher labels them "LAN".
- With a VPN connected, its DNS can win over the adapter the app changes; no screen says so yet.
- The fallback store `dnschanger-store.liara.run` answered 502 during the check.

## Numbers

| | 2.3 (Electron) | 3.0 (this build) |
| --- | --- | --- |
| On disk | 462.8 MB installed | 13.2 MB exe, using the system WebView2 |
| Private memory, home screen | not measured | 264 MB over the app and 6 WebView2 processes (one sample) |
| Time to window | not measured | not measured |

Measure both with `scripts/baseline/measure.ps1` from an elevated PowerShell.
