# Security

- No network access in core/actions/scripting.
- Scripts run in a QuickJS sandbox: 2s timeout, 64 MiB memory, no network/fs/shell/env/DOM.
- No telemetry, no analytics, no external calls.
- Settings persist only theme/fontSize/autoRun — never editor content.
- MD5/SHA1 actions emit a warning that they are not suitable for security-sensitive integrity.
- Dependencies are pinned via Cargo.lock and package-lock.json; CI runs `cargo audit` and license checks.
