# Snippet Library Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Palette-driven snippet library stored as JSON via Tauri.

**Architecture:** Rust commands in `apps/desktop/src-tauri/src/lib.rs` read/write `snippets.json` in app data dir. Frontend adds two palette commands ("New snippet", "Snippets") and a `Snippets.vue` overlay.

**Tech Stack:** Tauri 2, Vue 3, TypeScript, vitest.

---

### Task 1: Rust snippet storage

**Files:** Modify `apps/desktop/src-tauri/src/lib.rs`

- Add `#[derive(Serialize, Deserialize)] struct Snippet { id: String, name: String, text: String, created_at: u64 }`
- `fn snippets_path(app: &tauri::AppHandle) -> PathBuf` → `app.path().app_data_dir()/snippets.json`
- Commands: `list_snippets`, `add_snippet(name, text)` (id = timestamp+random, created_at = now), `delete_snippet(id)`
- Register in `invoke_handler`

### Task 2: Frontend API + overlay

**Files:** Modify `apps/desktop/src/lib/api.ts`, create `apps/desktop/src/components/Snippets.vue`, modify `apps/desktop/src/App.vue`

- api.ts: `listSnippets()`, `addSnippet(name, text)`, `deleteSnippet(id)`
- Snippets.vue: searchable list (reuse palette styles), Enter inserts (replace selection or append), Del deletes, Esc closes
- App.vue: commands `cmd:new-snippet` (capture selection/doc, `window.prompt` for name, addSnippet) and `cmd:snippets` (open overlay)

### Task 3: Tests + verify

- `apps/desktop/src/lib/snippets.test.ts` for a pure filter helper if added
- `npm run typecheck && npm test && npm run build`; `cargo test --workspace`
