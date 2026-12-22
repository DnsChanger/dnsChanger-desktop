# Phase 5 (Linux): checks before release

Run these in virtual machines, never on a development machine. Take the packages from the release,
or build them with `scripts/release/package.sh`.

## Machines

| Machine | Desktop | Package |
|---|---|---|
| Ubuntu 22.04 or 24.04 | GNOME | deb |
| Fedora (latest) | GNOME | rpm |
| Arch | KDE Plasma | AUR, then AppImage |

## Every machine

- [ ] Install. The app is in the menu as "DNS Changer" and opens.
- [ ] Connect. No password is asked (AppImage: once). `resolvectl dns` or `/etc/resolv.conf`
      shows the chosen server.
- [ ] Disconnect. The DNS from before is back, including a DNS you had set by hand.
- [ ] Wired and Wi-Fi.
- [ ] Reboot while connected: still connected, and Disconnect still restores.
- [ ] VPN on: connecting either works or says the system did not use the new DNS. It never says
      "connected" while the old DNS is used.
- [ ] Ping and benchmark show times.
- [ ] Start with the system, then log out and in.
- [ ] Minimize to tray. On GNOME without the AppIndicator extension the window closes the app
      instead of hiding it.
- [ ] Links open in the browser; "open log file" opens.
- [ ] Scheduled shutdown can be set and cancelled.
- [ ] Remove the package while connected: DNS is restored and `dnschanger.service` is gone.

## Update from 2.3.14

Start from the old build with a custom server, a pinned server, Persian as the language and
"start with system" on.

- [ ] deb: update from inside the app. Data is kept.
- [ ] deb without `libwebkit2gtk-4.1-0`: 2.3.14 stays installed and its auto update is off.
- [ ] rpm: update from inside the app. Data is kept.
- [ ] AppImage: the file is replaced, the old app quits, the new one starts and keeps the data.

## Display

- [ ] A machine with an NVIDIA card, if there is one: the window is not blank.

## Also

- [ ] A second user signed in over SSH cannot change DNS.
- [ ] ARM64, if a real desktop is available.
