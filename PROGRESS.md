# PROGRESS.md

## 2026-12-03

- Workspace scaffolded (core, actions, scripting, cli, desktop).
- Core engine: Action trait, Registry, fuzzy search (exact > prefix > subsequence + bias).
- 86 built-in actions across 9 groups, all with unit tests.
- Scripting runtime: QuickJS sandbox (2s timeout, 64 MiB memory, no network/fs/shell/env/DOM).
- CLI: `textbop list`, `textbop describe <id>`, `textbop run <id>` (stdin→stdout).
- Desktop: Tauri 2 + Vue 3 + CodeMirror 6, fuzzy palette (Ctrl+B), selection transform, themes, settings persistence. Builds and tests pass.
- Added release workflow (tag-triggered, Linux + macOS binaries) and nightly audit workflow.
- Remaining: property tests, release signing.
- 2026-12-04: Fixed editor theme propagation — reconfigure theme via Compartment instead of destroy/recreate (avoids style-module leakage). Build + tests pass.
- 2026-12-04: Phase 1 — script runtime rewritten (value bindings, validated ranges, caret insert, output cap); editor transaction safety (revision/request-id/stale/busy/atomic apply); ActionKind model; native action hardening. All tests pass.
- 2026-12-04: Typed action parameters (ParamSpec/ParamType), CLI list/describe --json, run param validation; eth-units integer math.
- 2026-12-04: Tabs, diff preview (LCS line diff), palette favorites/recents, format detection, Ctrl+Enter re-run, autoRun, portable config export/import, CSP.
- 2026-12-04: Help modal (features, actions by category, example scripts/workflows); fixed script prelude null-selection bug (state.text returned undefined when no selection).

## 2026-12-06
- CLI: `textbop script <file>` runs a Boop-compatible script against stdin.
- Desktop: param form modal for actions with typed params (Enum/Int/Decimal/Bool/String/Multiline), params exposed via list/search commands.
- Desktop undo/redo: toolbar buttons + Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y (global when editor not focused; CodeMirror historyKeymap when focused). Tab switch recreates the editor view so history is per-tab.

## 2026-12-05
- Linux installer (install.sh + .deb/.AppImage) and auto updater (Tauri updater + `textbop update`)
- Pin Linux releases to Ubuntu 24.04 LTS and run the packaged AppImage under Xvfb before artifact upload. Manual workflow runs build and test without creating a release.
