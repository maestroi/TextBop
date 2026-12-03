# Development

## Prerequisites

- Rust stable (1.85+)
- Node 20+
- Tauri 2 system deps (webkit2gtk-4.1, gtk+-3.0) on Linux

## Workspace

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```

## Frontend

```bash
cd apps/desktop
npm install
npm run typecheck
npm test
npm run build
```

## Desktop

```bash
cargo run -p textbop-desktop
```

## CLI

```bash
cargo run -p textbop-cli -- list
cargo run -p textbop-cli -- describe <id>
echo 'input' | cargo run -p textbop-cli -- run <id>
```

## CI

GitHub Actions: fmt, clippy -D warnings, tests, frontend lint/typecheck/tests, builds, audit, license checks.
