# Changelog

## 0.4.11

- Syntax highlighting for Rust, Python, Go and Bash, detected live as you type/paste, with dark/light token palettes; the status bar now shows the detected language
- Tab bar stays on one line: tabs shrink to fit and long titles truncate with an ellipsis
- Search button/palette restyled to a flat, theme-aware search field
- Find & replace (Ctrl+F), word-wrap setting, Ctrl+T / Ctrl+D / Ctrl+Tab tab shortcuts, Ctrl+Shift+C copy result
- Clicking (and dragging across) line numbers selects whole lines, ready to copy
- New TextBop logo applied to the favicon and the Linux/macOS app bundles

## 0.4.10

- Restore closed tabs: the last closed tab persists and can be brought back from the tab bar
- Update prompt shows the release notes and a note that updates are verified before installing
- Dependency cleanup: npm audit clean via scoped overrides (glob/minimatch in the test-tooling chain)

## 0.4.9

- macOS update channel: signed darwin updater bundle published; latest.json now carries both platforms
- `textbop update` picks the release asset for the current OS/arch instead of Linux-only
- F2 renames the active tab; renaming now selects the old name
- App shell component tests added (rename, F2, gear, palette)

## 0.4.8

- (test release for updater verification)

## 0.4.7

- Snippet safety: palette no longer deletes snippets on Backspace/Delete; insert goes at the caret; naming uses an inline modal
- Diff preview and `text-diff` capped at 2,000 lines to prevent O(n·m) freezes
- `textbop update` and install.sh verify SHA-256 checksums; releases publish `.sha256` assets
- xml-format keeps entity references, comments, CDATA and XML-decl attributes instead of corrupting them
- k8s secret actions use standard padded base64; decode warns on skipped lines
- Desktop UI: renameable tabs (double-click), centered toolbar with undo/search/redo and a settings gear, button style pass
- Removed dead code: Rust fuzzy search, tauri-plugin-opener, unused thiserror in core

## 0.4.6

- Fix updater: keep update object out of Vue ref

## 0.4.5

- (test release for updater)

## 0.4.4

- Detect markdown before yaml

## 0.4.3

- Auto split-screen markdown preview (editor left, preview right)

## 0.4.2

- Move check-for-updates into search actions

## 0.4.1

- Show current version in Settings panel

## 0.4.0

- Copy-as-command palette command: copy just the command line (strip comments/whitespace)
- Search tabs palette command: find a match across all tabs, jump to it
- Snippet library: named snippets stored as JSON via Tauri, searchable from palette, insertable into any tab

## 0.3.3

- Settings panel: grid layout for action buttons, full-width Close
- Startup update check now asks before installing (modal)
- Toolbar: search button is the single primary action; Copy/Script/Workflow/Help/Settings moved into the search palette

## 0.2.0

- Editor line numbers
- Dark/light editor theme wired to settings (Compartment reconfigure)
- Fix settings persistence (shadowed saveSettings import)

## 0.1.0 (released 2026-12-04)

- Core engine: Action trait, Registry, fuzzy search
- 86 built-in actions across 9 groups
- Boop-compatible QuickJS scripting runtime
- CLI: list/describe/run
- Desktop MVP: Vue 3 + CodeMirror 6 + Tauri 2

## Unreleased

- Script runtime: value bindings instead of string interpolation; validated selection ranges; caret insertion; output size cap
- Editor: revision tracking, stale-response detection, busy state, atomic single-transaction apply
- ActionKind (transform/generator/validator/inspector); validators/inspectors preserve document
- Native actions: no non-test unwraps; JSON format depth cap; saturating SOL math
- Typed action parameter specs; CLI `list --json` / `describe --json`; `run` validates params
- eth-units: integer arithmetic (no float precision loss)
- Scratchpad tabs; diff preview before applying transforms; palette favorites/recents; format detection; Ctrl+Enter re-run; portable config export/import; CSP
- Help modal: features, actions by category, example scripts/workflows
- Fix script prelude: `state.text`/`state.selection` returned undefined when no selection (undefined !== null)
- v0.3.0: Help modal, keyboard apply/discard, window on-screen clamp, script prelude null-selection fix, auto-run removed
