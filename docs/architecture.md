# Architecture

## Layers

```
apps/desktop (Tauri 2 + Vue 3)
        │ invoke
        ▼
textbop-core (Action trait, Registry)
        ▲
textbop-actions (built-in transformations)
textbop-scripting (Boop-compatible QuickJS runtime)
textbop-cli (Clap CLI, stdin/stdout)
```

- **textbop-core**: `Action` trait (`id/name/description/category/tags/aliases/bias/kind/params/run`), `ActionOutput{text,info,warnings}`, `ActionError`, `ActionKind` (transform/generator/validator/inspector), `ParamSpec`/`ParamType`, `Registry`. No Tauri/GUI/OS deps.
- **textbop-actions**: closure-backed `SimpleAction` per action, one module per group.
- **textbop-scripting**: QuickJS sandbox; metadata comment parsing; `state` prelude; timeout + memory limit.
- **textbop-cli**: Clap subcommands `list`, `describe`, `run` (`--json`, `--params` with validation).
- **apps/desktop**: Tauri commands (`list_actions`, `run_action`, `run_script`) + Vue 3 frontend (tabs, diff preview, palette favorites/recents, script runner, workflow runner).

## Data flow

1. User pastes text into the editor.
2. Palette (Ctrl+B) fuzzy-searches actions client-side (Fuse.js over `list_actions`).
3. `run_action` invokes the action on the selection (or full text).
4. Result replaces the selection (or the whole document) — validators/inspectors never replace the document.
5. Editor tracks revisions; stale results are held for apply/discard.

## Invariants

- Core never touches Tauri, the frontend, or the OS clipboard.
- Scripts never touch network/fs/shell/env/DOM.
- No telemetry. The only network calls are update checks: the desktop app checks GitHub on launch and on demand, `textbop update` / `install.sh` download releases over HTTPS and verify SHA-256 checksums.
