# Phase 4 checklist

## Verified on CI (run 51013598253, Windows Server, admin account)

- [x] 2.3.14 installed, then updated with the arguments its updater uses
- [x] Installer finishes without input; same folder; old version removed
- [x] Old data file unchanged; its servers usable in the new version
- [x] Service running; DNS change through it works
- [x] App started again; old start entry replaced
- [x] Uninstalling removes the service

Sizes: 5.5 MB with the WebView2 bootstrapper, 288.9 MB with WebView2 bundled (2.3.14: 117 MB).

## Not verified

- [ ] The update started from the 2.3.x window itself (download and UAC prompt)
- [ ] Windows 10 and 11, a standard account, a reboot
- [ ] A machine without WebView2, with and without internet
- [ ] Clicking through the installer by hand
- [ ] The screens of the upgraded app

## Not built

- [ ] The new app checking for updates (required before any release)
- [ ] Code signing

## Owner decisions

- [ ] WebView2: bootstrapper or bundled
- [ ] Updater signing key (kept by the owner)
- [ ] Code signing certificate

## Release files

`scripts/release/package.ps1 [-WebView2 bootstrapper] [-Staging 10]` writes the installer and `latest.yml`.
The upgrade test runs when a commit message contains `[upgrade]`.
