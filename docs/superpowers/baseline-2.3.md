# Baseline: Electron app 2.3.14

Recorded 2026-12-22 on an Intel i7-12700K, 32 GB RAM, Windows 11 (build 26200).

## Sizes

| Item | Size |
|---|---|
| Installed folder | 462.8 MB |
| Windows installer (exe) | 123,169,606 bytes (117.5 MiB) |
| Windows msi | 134,819,840 bytes (128.6 MiB) |
| Windows zip | 170,750,476 bytes (162.8 MiB) |
| Linux deb / rpm / AppImage | 114.3 / 96.7 / 119.3 MiB |
| macOS arm64 dmg | 141.0 MiB |

## Runtime

Not measured yet. The app asks for administrator rights, so run this from an
elevated PowerShell with DNS Changer closed:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/baseline/measure.ps1 -ExePath "C:\Program Files\DNS Changer\DNS Changer.exe"
```

| Measure | Value |
|---|---|
| Processes | pending |
| Private memory after 30 s | pending |
| Time to window | pending |
