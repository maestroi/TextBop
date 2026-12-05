# Linux Installer + Auto Updater Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Ship a one-line Linux installer (shell script + .deb/.AppImage) and auto-update for desktop (Tauri updater) and CLI (`textbop update`).

**Architecture:** `install.sh` downloads the latest GitHub release tarball and installs binaries + .desktop entry. Desktop app uses `tauri-plugin-updater` (GitHub releases, signed). CLI gains an `update` subcommand that downloads the release tarball and atomically replaces its own binary.

**Tech Stack:** Tauri 2, tauri-plugin-updater, clap, reqwest (CLI download), GitHub releases.

---

### Task 1: Generate Tauri updater keypair

**Steps:**
- Run `cargo tauri signer generate` (or `npx @tauri-apps/cli signer generate`) in `apps/desktop`.
- Public key → `apps/desktop/src-tauri/tauri.conf.json` under `plugins.updater.pubkey`.
- Private key → GitHub secret `TAURI_SIGNING_PRIVATE_KEY` (manual step, user adds).
- Commit config change.

### Task 2: Desktop updater wiring

**Files:** `apps/desktop/src-tauri/Cargo.toml`, `tauri.conf.json`, `src/lib.rs`, `src/main.rs`, frontend settings button.

- Add `tauri-plugin-updater = "2"` and `tauri-plugin-process = "2"` to Cargo.toml.
- Register plugins in lib.rs; add `updater:default` capability.
- Frontend: settings button calls `check()` then `downloadAndInstall()` + `relaunch()`.
- `tauri.conf.json`: `bundle.targets: ["deb","appimage"]`, `plugins.updater.endpoints: ["https://github.com/<owner>/<repo>/releases/latest/download/latest.json"]`.
- Release CI: emit `latest.json` (updater manifest) + `.sig` files via `tauri-action` or manual step.

### Task 3: CLI `update` subcommand

**Files:** `crates/textbop-cli/src/main.rs` (+ new `update.rs`), `Cargo.toml` (reqwest, tar, flate2).

- `textbop update`: GET `https://api.github.com/repos/<owner>/<repo>/releases/latest`, find `textbop-linux-x86_64.tar.gz`, download, extract `textbop`, atomic replace own binary (backup to `.bak`, rollback on failure).
- Test: unit test for URL/asset selection logic (no network).

### Task 4: install.sh

**Files:** `install.sh` (repo root), README section.

- `curl -fsSL https://raw.githubusercontent.com/<owner>/<repo>/main/install.sh | bash`
- Downloads latest release tarball, installs to `~/.local/bin` (sudo fallback `/usr/local/bin`), writes `~/.local/share/applications/textbop.desktop` + icon.

### Task 5: Release CI updates

**Files:** `.github/workflows/release.yml`

- Add `.deb`/`.AppImage` bundling (tauri-action or `cargo tauri build`).
- Emit `latest.json` + `.sig` for updater.

### Task 6: Verify + docs

- `cargo fmt && cargo clippy --workspace --all-targets && cargo test --workspace`
- `npm run typecheck && npm test && npm run build`
- Update TASKS.md, PROGRESS.md, README.
