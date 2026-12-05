# Linux installer + auto updater

## Installer
- `install.sh` (repo root): curl-pipe-bash; downloads latest release tarball from GitHub; installs `textbop` + `textbop-desktop` to `~/.local/bin` (or `/usr/local/bin` with sudo); writes `.desktop` entry + icon (existing `apps/desktop/src-tauri/icons/icon.png`).
- Release CI: tauri-bundler emits `.deb` + `.AppImage` alongside tarballs.

## Updater
- Desktop: `tauri-plugin-updater` + `tauri-plugin-process`; check on startup + manual button; download/install/restart.
- CLI: `textbop update` subcommand — fetch latest release, download tarball, atomic replace of own binary with backup + rollback.
- Signing: Tauri updater keypair generated; public key in `tauri.conf.json`, private key in GitHub secrets (manual step).

## Out of scope
macOS/Windows updater, notarization.
