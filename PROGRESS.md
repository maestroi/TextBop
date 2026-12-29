# PROGRESS.md

## 2026-12-29

- Tab bar no longer wraps: tabs shrink to fit and titles truncate with an ellipsis; search button/palette de-slopped to a flat, theme-aware search field.
- Syntax highlighting for Rust/Python/Go/Bash with live re-detection (compartment) and explicit dark/light token palettes; status bar shows the detected language. Line-number gutter click/drag selects whole lines.
- Quick wins: Ctrl+F find & replace, Ctrl+T/Ctrl+D/Ctrl+Tab tab shortcuts, word-wrap setting, Ctrl+Shift+C copy result.
- Added a standalone [TextBop logo](docs/textbop-logo.png) with blue code braces and shifting text lines.
- Applied the logo to the desktop favicon and the Linux and macOS app bundles.

## 2026-12-12 (fourth batch)

- Update prompt now shows release notes: the release workflow fetches GitHub's generated notes after creating the release and folds them into latest.json (`notes`), re-uploading the asset; the desktop modal renders them through the existing `renderMarkdown` (marked + DOMPurify) and adds a line explaining updates are downloaded from GitHub and verified. Covered by a new component test.
- Dependabot cleared: `npm audit` went from 5 moderate to 0 via scoped overrides — glob ^14.0.6 under js-beautify and minimatch ^11.0.8 under editorconfig (both only in the @vue/test-utils dev chain; the app binary never ships them). eslint's own minimatch@3 stays put since it's outside the advisory range.
- Note: the `lint` script in apps/desktop has never worked (no eslint.config.js exists); CI doesn't run it, so it was left alone.

## 2026-12-12 (third batch)

- Restore-closed-tab: tabs are the user's temp storage, and closing one used to be permanent. The last closed tab is now persisted (survives restarts) and restorable from a "↩ title" button in the tab bar; single-slot by design, and "clear saved tabs" wipes it too. Covered by 3 tabs.ts tests + 1 shell component test.
- Release fix: v0.4.9's first build failed because `bundle.targets` in tauri.conf.json is Linux-only, so the macOS bundler produced nothing; the workflow now passes `--bundles app` on macOS.

## 2026-12-12 (second batch)

- macOS update channel closed: the release workflow now runs the Tauri bundler on macOS too, publishes the signed `.app.tar.gz` + `.sig`, and merges per-platform fragments into `latest.json` in the release job; `textbop update` selects the asset for the current OS/arch instead of hardcoding Linux.
- App shell now has component tests (rename flow + persistence, Escape, F2, gear, palette); they immediately caught a real bug: the rename input ref was an array (v-for refs), so select-all-on-rename never ran in production. Fixed.
- F2 added as the keyboard path to rename tabs; README and help modal document renaming.

## 2026-12-12

- UI polish: tabs are renameable (double-click → inline edit, persisted with tabs); toolbar rebuilt — search centered with undo/redo flanking it, wordmark dropped (redundant with the window title), gear button for Settings; buttons got a style pass (rounded corners, hover glow, focus rings, gradient accents) in both themes. Typecheck, 30 tests, and build pass.
- Update pipeline proven: cut v0.4.8 as a test release; the installed 0.4.7 app offered and installed it (signature-verified AppImage swap), and `textbop update` pulled the checksum-verified tarball. Fixed along the way: stale Cargo.lock carried serde_json 1.0.154 with three open advisories → bumped to 1.0.157, Audit workflow green.

## 2026-12-11

- Audit fixes (must-fix group):
  - Snippet palette no longer deletes snippets on Backspace/Delete while typing; delete stays on the explicit × button.
  - Inserting a snippet with no selection now inserts at the caret instead of replacing the whole document.
  - "New snippet" uses an inline modal (new `SnippetModal.vue`) instead of `window.prompt`, which Tauri webviews don't support.
  - Diff preview skipped above 2,000 lines (`canPreviewDiff` in `lib/diff.ts`); the `text-diff` action rejects the same limit instead of building an O(n·m) table. Tests added for both.
- Audit fixes (should-fix group):
  - Auto-update kept; docs (README, security, architecture) now state that update checks are the only network calls, and that tabs/snippets persist locally.
  - `textbop update` and `install.sh` verify SHA-256 checksums before installing; release workflow publishes `.sha256` next to each tarball.
  - `xml-format` no longer corrupts documents: text and attributes are re-escaped, entity refs are resolved and re-emitted (quick-xml splits them into separate events), comments/CDATA are echoed, XML-decl encoding/standalone preserved.
  - k8s secret actions use standard padded base64 (Kubernetes-compatible); decode warns about skipped lines instead of silently dropping them.
  - Deleted dead code: Rust fuzzy-search module/registry method/`search_actions` command/TS helper (palette uses Fuse.js), unused `tauri-plugin-opener` (dep + plugin + capability), unused `thiserror` in textbop-core.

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
