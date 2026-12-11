# Security

- No network access in core/actions/scripting.
- Scripts run in a QuickJS sandbox: 2s timeout, 64 MiB memory, no network/fs/shell/env/DOM.
- The only external calls are update checks: the desktop app checks GitHub on launch and on demand; `textbop update` and `install.sh` download releases over HTTPS and verify SHA-256 checksums (not signatures — a fully compromised release channel is out of scope).
- No telemetry, no analytics.
- Settings persist theme/fontSize/diffPreview. Tab content and snippets are stored locally (localStorage / app-data dir) and never leave the machine.
- CSP set in tauri.conf.json (default-src 'self').
- Script runner passes UTF-8 byte offsets; selection/caret validated.
- MD5/SHA1 actions emit a warning that they are not suitable for security-sensitive integrity.
- Dependencies are pinned via Cargo.lock and package-lock.json; CI runs `cargo audit`.
