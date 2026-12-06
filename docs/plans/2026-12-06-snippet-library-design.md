# Snippet library design

Palette-driven snippet library, stored as JSON via Tauri.

- Rust: `snippets.json` in app data dir; commands `list_snippets`, `add_snippet(name, text)`, `delete_snippet(id)`. Snippet = { id, name, text, createdAt }.
- Frontend: palette commands "New snippet" (captures selection or document, name via prompt) and "Snippets" (searchable overlay; Enter inserts replacing selection, Del deletes).
- Insert: replace selection, or append if no selection.
