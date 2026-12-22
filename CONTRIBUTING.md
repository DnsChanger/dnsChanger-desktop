Folder structure of version 3 (Rust):

- `src/renderer`: the screens (React), shared with version 2
- `app`: the entry point of the screens in version 3
- `rust/crates/core`: rules, with no access to the system
- `rust/crates/infrastructure`: Windows, network, files
- `rust/crates/app`: the window (Tauri)
- `rust/crates/service`: the Windows service that changes DNS
- `rust/crates/cli`: the command line

Version 2 (Electron) keeps its main process in `src/main`.

---

1. Fork this repo (Button at top Right Corner) and clone

2.

```bash
npm install
```

You also need [Rust](https://rustup.rs) for version 3.

3. Develop. `npm run app:mock` runs the app against a pretend computer, so nothing on yours changes (see [docs/testing.md](docs/testing.md)). Before you send it:

```bash
npm run app:test
```

```bash
sh rust/check.sh
```

4. Commit your Changes to your Fork and then Create a Pull Request to this Repo.

5. Sit Back and Relax... and kudos for your contibution! Your effort and contribution will benefit lots of people. 🙏😊
