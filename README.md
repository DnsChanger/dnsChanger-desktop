## 🎁 Donate Us
https://reymit.ir/dnschanger


# DNS Changer
<p align="center">
    <img src=".github/banner-3.0.png" alt="DNS Changer 3.0, rewritten in Rust" width="600">
</p>

<p align="center">
    <a href="https://discord.gg/p9TZzEV39e" target="_blank">
         <img src="https://discordapp.com/api/guilds/1088561568272367777/widget.png?style=banner2" alt="total" >
    </a>
    <br/>
    <img src="https://img.shields.io/github/languages/top/DnsChanger/dnsChanger-desktop" alt="languages">
    <img src="https://img.shields.io/github/stars/dnsChanger/dnsChanger-desktop" alt="stars">
    <img src="https://img.shields.io/github/downloads/DnsChanger/dnsChanger-desktop/total.svg" alt="total downloads">
</p>

An open-source app for changing your DNS server, with a list of good servers built in. English, Persian and Russian.

- [Download](#-download)
- [Version 3: rewritten in Rust](#-version-3-rewritten-in-rust)
- [Features](#-features)
- [Changelog](#-changelog)
- [Privacy](#-privacy)
- [Contributing](#-contributing)

## 📥 Download

Get it from the [releases](https://github.com/DnsChanger/dnsChanger-desktop/releases) page.

| Platform | Stable | Preview |
|----------|--------|---------|
| Windows 10 and 11 | 2.3.14 | 3.0.0 |
| macOS | 2.3.14 | none yet |
| Linux | 2.3.14 | none yet |

Installing 3.0.0 replaces 2.3.x and keeps your servers and settings. It is a pre-release, so 2.3.x does not update to it by itself, and it is not code signed yet, so Windows SmartScreen may warn you.

## 🦀 Version 3: rewritten in Rust

Version 2 was built on Electron, which ships a whole browser with the app. Version 3 is written in Rust with [Tauri](https://tauri.app) and draws its screens with the WebView2 that Windows already has.

| Windows download | 2.3.14 (Electron) | 3.0.0 (Rust) |
|------------------|-------------------|--------------|
| Installer | 117 MB | 6 MB |
| Installer with WebView2 included, for offline use | not needed | 289 MB |

The 6 MB installer downloads WebView2 if the computer does not have it.

| Installed, on Windows | 2.3.14 (Electron) | 3.0.0 (Rust) |
|-----------------------|-------------------|--------------|
| Disk space | 463 MB | 14 MB |
| Memory, 30 seconds after start | 132 MB | 79 MB |

Measured on a clean GitHub Actions Windows Server runner, the median of 5 starts. Memory is the private working set of the app and every process it starts, WebView2 and the service included. Disk space does not include WebView2, which is part of Windows. The script is [scripts/perf/measure.ps1](scripts/perf/measure.ps1).

### Linux (3.x, not released yet)

Version 3 for Linux supports Ubuntu 22.04, Debian 12, Fedora 36, Arch and newer, on x86_64 and ARM64, with NetworkManager or systemd-resolved.

- The deb and rpm packages install a small service, and removing the package puts your DNS back.
- The AppImage installs the same service the first time you connect, and asks for your password once. Deleting the AppImage does not remove it; this does:

  ```sh
  sudo /usr/local/lib/dnschanger/dnsc-service uninstall
  ```

- GNOME has no tray without the AppIndicator extension, so closing the window quits the app there.

## ✨ Features

- Connect to a DNS server in one click, or add your own
- Browse public servers with their ping, filter them and add the ones you like
- Find the fastest server with a benchmark
- Flush the DNS cache
- Tools: turn network adapters on and off, see your public IP, schedule a shutdown
- A small Windows service applies the changes
- Light and dark theme, tray icon, automatic updates

## 📝 Changelog

See the [changelog](changelog.md).

# 🛡️ Privacy
The app sends anonymous usage statistics. You can turn them off in Settings.

## 🛠 Contributing

[CONTRIBUTING.md](./CONTRIBUTING.md)

## ❤️ Donate
- tether: `0x4BE63320940fe4190ea34d5D855E6261395ac836`

- or
<a href="https://daramet.com/sajjadmrx"><img  width=100 src="https://github.com/DnsChanger/dnsChanger-desktop/assets/66132114/68885be1-a4fd-434a-a6d9-9f62661b69db" /></a>
