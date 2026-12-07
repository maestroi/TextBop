# Markdown Split-Screen Preview Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Auto-split editor/preview when the document or a selection is detected as markdown.

**Architecture:** Compute `showPreview` from `detectFormat`; render editor left + `MarkdownPreview` right. Remove the "M" toggle.

**Tech Stack:** Vue 3, CodeMirror, marked/DOMPurify.

---

### Task 1: Auto split-screen preview

**Files:**
- Modify: `apps/desktop/src/App.vue`
- Modify: `apps/desktop/src/styles/main.css`

**Step 1:** Add `showPreview` computed: `detectFormat(text) === "markdown" || (selection && detectFormat(selection) === "markdown")`.

**Step 2:** Remove the "M" toggle button and `previewMode` ref; replace `v-if="!previewMode"` / `v-else` with a split layout: `<div class="split"><Editor .../><MarkdownPreview v-if="showPreview" :text="text"/></div>`.

**Step 3:** Add `.split` CSS (flex row, editor flex:1, preview flex:1, border-left).

**Step 4:** Run `npm run typecheck && npm test && npm run build`.

**Step 5:** Commit.
