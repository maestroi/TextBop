# AGENTS.md

Guidance for AI agents working in this repo.

## Layout

- `crates/textbop-core` — Action trait, Registry. No Tauri/GUI/OS deps.
- `crates/textbop-actions` — built-in transformations. One module per group; each action is a `SimpleAction` closure.
- `crates/textbop-scripting` — Boop-compatible QuickJS runtime.
- `crates/textbop-cli` — Clap CLI.
- `apps/desktop` — Tauri 2 + Vue 3 + CodeMirror 6.

## Rules

- Core engine must not depend on Tauri, the frontend, or OS clipboard/GUI.
- Every action needs a unit test in its module.
- Keep `TASKS.md` and `PROGRESS.md` updated.
- Run `cargo fmt --all && cargo clippy --workspace --all-targets && cargo test --workspace` before committing.
- Frontend: `npm run typecheck && npm test && npm run build`.
- Do not push/publish without explicit authorization.
- No network access in core/actions/scripting.

## Conventions

- Rust: edition 2021, plain `ActionError` (no `thiserror` except `textbop-scripting`'s `ScriptError`), no `unwrap` in library code paths.
- TypeScript: strict, no `any` except in the `.vue` shim.
- Commits: short imperative subject lines.
