# Markdown split-screen preview design

Auto-split editor/preview when the document or a selection is detected as markdown.

- Remove the "M" toggle button.
- `showPreview` computed: `detectFormat(text) === "markdown"` OR (selection && `detectFormat(selection) === "markdown"`).
- Layout: editor left, `MarkdownPreview` right (whole document). Editor stays editable.
- Reuses `detectFormat` + `MarkdownPreview`; no new deps.
