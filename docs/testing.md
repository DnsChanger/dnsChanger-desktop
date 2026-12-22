# Trying DNS features safely

## Mock mode: the app against a pretend computer

```powershell
npm run app:mock
```

The window shows a `MOCK` badge. Connect, adapters, shutdown and start with Windows change nothing.
It starts with the default servers each time and never reads your own data.
`npm run app:mock:build` makes an exe in `rust/target/mock/release`.

Pick a situation before starting:

```powershell
$env:DNSC_MOCK = 'vpn'
```

| `DNSC_MOCK` | Situation |
| --- | --- |
| (unset) | Ethernet connected, Wi-Fi not connected |
| `vpn` | A VPN adapter that Windows prefers |
| `no-network` | Nothing is connected |
| `access-denied` | Every change is refused, as when the service is missing |

Ping, the benchmark, the store list and ads still use the network; they only read.

A mock shows how the app behaves. It does not show that Windows behaves as the mock does.

## Windows Sandbox: the real thing, thrown away afterwards

```powershell
powershell -ExecutionPolicy Bypass -File scripts/sandbox/run.ps1
```

It needs Windows Pro with the Sandbox feature enabled; the script prints the command if it is not.
Inside, it changes DNS directly and through the installed service, writes
`rust/target/sandbox/results/results.txt`, and leaves the app open.

To check survival across a reboot, run `Restart-Computer` inside the Sandbox, then
`Get-Service DnsChangerService`.

The Sandbox user is an administrator, so it cannot show how a standard account behaves.

## Not here yet

Linux in containers arrives with phase 5, macOS on CI with phase 6.
