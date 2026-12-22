# Test environments: mock mode and Windows Sandbox

**Goal:** Try DNS features without changing the developer's system.

**Approved:** option A (2026-12-22). Linux containers come with phase 5, macOS CI with phase 6.
Branch, rules and method as in earlier phases.

## Design

- **Mock mode** is a cargo feature, `mock`, of the app. Release builds never enable it.
- `infrastructure::mock::MockSystem` is an in-memory computer: DNS and adapters. `DNSC_MOCK` picks
  `normal` (default), `vpn`, `no-network` or `access-denied`.
- In mock mode shutdown and start with Windows do nothing, and data goes to a fresh throwaway file.
- Everything that touches the system is chosen in one file, `app/src/platform.rs`; a test keeps it so.
- The mock build has its own identifier, so it runs beside the real app, and its own target folder.
- **Sandbox:** `scripts/sandbox/run.ps1` builds with a static CRT, stages the app, the service and
  the two ignored DNS tests, and starts Windows Sandbox. Inside, it installs the service, runs the
  tests, writes `results.txt` to a shared folder and opens the app.

## Tasks

1. `MockSystem`, tests first.
2. `platform.rs`, the `mock` feature, architecture test, npm scripts.
3. Run the mock app, connect, and compare the real DNS before and after.
4. Sandbox scripts; check staging here (the Sandbox itself is not enabled on this machine).
5. `docs/testing.md`.
