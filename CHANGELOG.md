# Changelog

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
