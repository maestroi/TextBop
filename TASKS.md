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
- [x] Create a standalone TextBop logo asset
- [x] Apply the TextBop logo to the desktop app and favicon

## Update channel, tests, rename key (2026-12-12)

- [x] Release notes in the update prompt: workflow folds GitHub's generated notes into latest.json; modal renders them with the existing markdown sanitizer + a verification hint line
- [x] Dependabot: scoped npm overrides (glob/minimatch under the @vue/test-utils chain) → `npm audit` 0 vulnerabilities; eslint's minimatch untouched
- [x] Restore-closed-tab: last closed tab persists in localStorage; "↩ title" button in the tab bar brings it back (also cleared by "clear saved tabs")
- [x] macOS update channel: release workflow builds/signs the darwin updater bundle, publishes both platforms into latest.json; `textbop update` picks the tarball for the current OS/arch
- [x] Shell component tests (tab rename incl. persistence, Escape cancel, F2, gear, palette) via @vue/test-utils + jsdom
- [x] F2 renames the active tab; fixed rename-input ref (v-for refs are arrays) so select-all actually works in the browser
- [x] README + help modal mention tab renaming

## UI polish (2026-12-12)

- [x] Tabs can be renamed: double-click a tab title, Enter saves, Esc cancels
- [x] Toolbar: undo/search/redo centered; wordmark removed (window title already shows the name); gear button opens Settings
- [x] Buttons styled better: rounded, hover glow/lift, focus-visible rings, gradient primary + search buttons, pill undo/redo buttons
- [x] Update flow verified end-to-end: v0.4.8 test release; desktop auto-update (signature-verified AppImage swap) and `textbop update` (SHA-256 verified tarball) both work on the user's machine
- [x] serde_json bumped to 1.0.157 (three RustSec advisories); Audit workflow green again

## Bug fixes (2026-12-11)

- [x] Snippet palette: Backspace/Delete no longer deletes the highlighted snippet
- [x] Snippet insert: caret insert instead of whole-document replace when nothing is selected
- [x] Snippet naming: inline modal replaces unsupported `window.prompt`
- [x] Diff preview: line cap (2,000) prevents O(n·m) freeze on large documents (app + `text-diff` action)
- [x] xml-format: re-escapes text/attribute values, keeps entity references, comments, CDATA and XML-decl attributes (was corrupting/dropping them)
- [x] k8s-secret actions: standard padded base64 (what Kubernetes uses), decode warns on skipped lines instead of dropping silently
- [x] CLI updater + install.sh verify SHA-256 checksums of downloaded archives; release workflow publishes `.sha256` assets
- [x] Removed dead Rust fuzzy-search path (palette uses Fuse.js client-side) and unused `tauri-plugin-opener`
- [x] Removed unused `thiserror` dependency from textbop-core
- [x] Docs now state the truth about network activity (update checks) and local persistence (tabs/snippets)

## Phase 1 (2026-12-04)

- [x] Script runtime: value bindings, validated ranges, caret insert, output cap
- [x] Editor transaction safety: revision tracking, stale detection, busy state, atomic apply
- [x] ActionKind model; validators/inspectors don't replace document
- [x] Native action hardening: no non-test unwraps, JSON depth cap, saturating math
- [x] Typed action parameters (ParamSpec/ParamType, CLI --json, run validation)
- [x] Tabs (scratchpad), diff preview, palette recents/favorites, format detection, shortcuts, portable config, CSP
- [x] Help modal: features list, actions by category, example scripts/workflows

## Scratchpad features (2026-12-07)

- [x] Snippet library: named, tagged, reusable snippets (markdown, commands, scripts), searchable from palette, insertable into any tab
- [ ] Snippet export/import: share snippets across machines as a JSON file (no network)
- [x] Search across all tabs: find a snippet in any tab from the palette
- [x] Markdown preview: rendered vs raw toggle for markdown snippets
- [ ] Snippet templates: starter templates (Ubuntu command, Markdown note, Script)
- [x] Copy-as-command: copy just the command line (strip comments/whitespace)
- [ ] Snippet metadata: name + tags + description per snippet, shown in palette
