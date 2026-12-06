# TASKS.md

## Milestones

- [x] 0. Bootstrap: workspace, crates, CI skeleton
- [x] 1. Core engine: Action trait, Registry, fuzzy search
- [x] 2. Built-in actions: JSON, encoding, text, hashing, generators, time, structured, DevOps, blockchain
- [x] 3. Scripting runtime: Boop-compatible QuickJS sandbox
- [x] 4. CLI: list/describe/run
- [x] 5. Desktop MVP: Vue 3 + CodeMirror + Tauri 2, palette, themes, settings
- [ ] 6. DevOps/blockchain polish + release readiness

## Open

- [x] CI workflows (fmt/clippy/tests/frontend/build)
- [x] Property/fuzz tests for core actions
- [x] Release workflow (tag-triggered, Linux + macOS binaries)
- [x] Linux installer + auto updater (Tauri updater + `textbop update`)
- [x] Pin the Linux release baseline and require an AppImage launch smoke test in CI
- [ ] Verify the signed release AppImage on a clean Mint 22 install with FUSE
- [x] Desktop: undo/redo wiring
- [x] Script runner UI

## Phase 1 (2026-12-04)

- [x] Script runtime: value bindings, validated ranges, caret insert, output cap
- [x] Editor transaction safety: revision tracking, stale detection, busy state, atomic apply
- [x] ActionKind model; validators/inspectors don't replace document
- [x] Native action hardening: no non-test unwraps, JSON depth cap, saturating math
- [x] Typed action parameters (ParamSpec/ParamType, CLI --json, run validation)
- [x] Tabs (scratchpad), diff preview, palette recents/favorites, format detection, shortcuts, portable config, CSP
- [x] Help modal: features list, actions by category, example scripts/workflows

## Scratchpad features (2026-12-07)

- [ ] Snippet library: named, tagged, reusable snippets (markdown, commands, scripts), searchable from palette, insertable into any tab
- [ ] Snippet export/import: share snippets across machines as a JSON file (no network)
- [ ] Search across all tabs: find a snippet in any tab from the palette
- [x] Markdown preview: rendered vs raw toggle for markdown snippets
- [ ] Snippet templates: starter templates (Ubuntu command, Markdown note, Script)
- [ ] Copy-as-command: copy just the command line (strip comments/whitespace)
- [ ] Snippet metadata: name + tags + description per snippet, shown in palette
