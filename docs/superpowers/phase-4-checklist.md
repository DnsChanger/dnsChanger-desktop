# Phase 4 checklist

## Verified on CI (run 51013598253, Windows Server, admin account)

- [x] 2.3.14 installed, then updated with the arguments its updater uses
- [x] Installer finishes without input; same folder; old version removed
- [x] Old data file unchanged; its servers usable in the new version
- [x] Service running; DNS change through it works
- [x] App started again; old start entry replaced
- [x] Uninstalling removes the service

Sizes: 5.5 MB with the WebView2 bootstrapper, 288.9 MB with WebView2 bundled (2.3.14: 117 MB).

## Verified on CI with the installer updates use (run 51026301442)

- [x] A version that cannot start: 2.3.14 stays, is reopened, and its auto update stays off
- [x] Upgrade: 3.0.0 starts before 2.3.14 is removed; data, shortcut, service and start entry correct
- [x] A 2.3.14 MSI install is removed
- [x] Requests go through the Windows proxy
- [x] The real 2.3.14, pointed at a local server, checks, downloads, quits and updates itself (run 51030392297)

Upgraded installs live in `Program Files\DNS Changer 3`.

## Not verified

The test kit for these: `scripts/release/testkit/build.ps1`.

- [ ] The update started from the 2.3.x window itself (download and UAC prompt)
- [ ] Windows 10 and 11, a standard account, a reboot
- [ ] A machine without WebView2, with and without internet
- [ ] Clicking through the installer by hand
- [ ] The screens of the upgraded app

## Built after the upgrade run, unit tests only

- [x] With auto update on, the app reads `latest.yml`, checks size and SHA-512, then runs the installer
- [x] Staged rollout respected; older versions never offered
- [ ] A real 3.x to 3.y update, including the UAC prompt (needs two releases or a test feed)

## Not built

- [ ] Code signing: updates are only as trustworthy as the GitHub release, as in 2.3.x

## Owner decisions

- [x] Updates use the small installer (5.5 MB); the bundled one is a separate download
- [ ] Code signing certificate

## Release files

`scripts/release/package.ps1 [-Offline] [-Staging 10]` writes the installers and `latest.yml`.
The upgrade test runs when a commit message contains `[upgrade]`.
