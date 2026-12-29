<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { EditorView, lineNumbers, keymap } from "@codemirror/view";
import { EditorState, Compartment } from "@codemirror/state";
import type { Extension } from "@codemirror/state";
import { search, searchKeymap, openSearchPanel } from "@codemirror/search";
import { StreamLanguage, syntaxHighlighting, HighlightStyle } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import { json } from "@codemirror/lang-json";
import { rust } from "@codemirror/lang-rust";
import { python } from "@codemirror/lang-python";
import { go } from "@codemirror/lang-go";
import { shell } from "@codemirror/legacy-modes/mode/shell";
import { history, undo, redo, undoDepth, redoDepth } from "@codemirror/commands";
import { detectLanguage } from "../lib/detect";

// Plain text gets no highlighting. The language is re-detected as you type/paste
// (see the updateListener), not just when a tab opens.
const languageCompartment = new Compartment();
const highlightCompartment = new Compartment();
const wrapCompartment = new Compartment();
let currentLanguage = "text";

// Explicit palettes: defaultHighlightStyle is light-theme tuned and renders
// nearly unreadable on the dark background. `standard` covers shell builtins
// (echo, ls, …) via the legacy mode's token mapping.
function highlightStyle(dark: boolean) {
  return HighlightStyle.define([
    { tag: tags.keyword, color: dark ? "#c4b5fd" : "#7c3aed" },
    { tag: tags.string, color: dark ? "#86efac" : "#15803d" },
    { tag: [tags.number, tags.unit, tags.regexp, tags.escape], color: dark ? "#fcd34d" : "#b45309" },
    { tag: tags.comment, color: dark ? "#8b93a5" : "#64748b", fontStyle: "italic" },
    { tag: [tags.typeName, tags.className, tags.namespace, tags.attributeName, tags.standard(tags.variableName)], color: dark ? "#7dd3fc" : "#2563eb" },
    { tag: [tags.definition(tags.variableName), tags.definition(tags.propertyName), tags.propertyName], color: dark ? "#f9a8d4" : "#be185d" },
    { tag: [tags.local(tags.variableName), tags.variableName], color: dark ? "#e6e8ee" : "#1c2330" },
    { tag: tags.macroName, color: dark ? "#f0abfc" : "#a21caf" },
    { tag: [tags.bool, tags.atom, tags.labelName], color: dark ? "#f472b6" : "#be185d" },
    { tag: [tags.operator, tags.punctuation], color: dark ? "#8b93a5" : "#475569" },
    { tag: tags.meta, color: dark ? "#8b93a5" : "#64748b" },
    { tag: tags.invalid, color: dark ? "#f87171" : "#dc2626" },
  ], { themeType: dark ? "dark" : "light" });
}

function languageExtension(text: string): Extension {
  switch (detectLanguage(text)) {
    case "rust": return rust();
    case "python": return python();
    case "go": return go();
    case "bash": return StreamLanguage.define(shell);
    case "json": return json();
    default: return [];
  }
}

const props = defineProps<{ value: string; fontSize: number; dark: boolean; wrap: boolean }>();
const emit = defineEmits<{ (e: "update:value", v: string): void; (e: "selection", sel: string | null): void; (e: "history"): void }>();

const host = ref<HTMLDivElement | null>(null);
let view: EditorView | null = null;
const themeCompartment = new Compartment();
// Line number the user pressed; drag over more numbers to extend the selection.
let gutterDragAnchor: number | null = null;

function selectLineRange(v: EditorView, fromLine: number, toLine: number, scroll: boolean) {
  const doc = v.state.doc;
  const first = doc.line(Math.min(fromLine, toLine));
  const last = doc.line(Math.max(fromLine, toLine));
  v.dispatch({
    selection: { anchor: first.from, head: last.to },
    ...(scroll ? { effects: EditorView.scrollIntoView(first.from, { y: "center" }) } : {}),
  });
}

function onWindowMouseUp() { gutterDragAnchor = null; }

function themeExtension() {
  return EditorView.theme({
    "&": { height: "100%", fontSize: `${props.fontSize}px`, background: "var(--bg)", color: "var(--text)" },
    ".cm-scroller": { overflow: "auto" },
    ".cm-content": { color: "var(--text)", caretColor: "var(--accent)" },
    ".cm-lineNumbers .cm-gutterElement": { padding: "0 8px 0 10px", cursor: "pointer" },
  }, { dark: props.dark });
}

function baseThemeExtension() {
  return EditorView.baseTheme({
    "&dark .cm-gutters": { background: "var(--panel)", color: "var(--muted)", borderRight: "1px solid var(--border)" },
    "&light .cm-gutters": { background: "var(--panel)", color: "var(--muted)", borderRight: "1px solid var(--border)" },
    "&dark .cm-activeLine": { background: "var(--panel-2)" },
    "&light .cm-activeLine": { background: "var(--panel-2)" },
    "&dark .cm-activeLineGutter": { background: "var(--panel-2)", color: "var(--text)" },
    "&light .cm-activeLineGutter": { background: "var(--panel-2)", color: "var(--text)" },
    "&dark .cm-cursor": { borderLeftColor: "var(--accent)" },
    "&light .cm-cursor": { borderLeftColor: "var(--accent)" },
    "&dark .cm-selectionBackground": { background: "rgba(110,168,254,0.25)" },
    "&light .cm-selectionBackground": { background: "rgba(37,99,235,0.2)" },
    // Find/replace panel (@codemirror/search) themed to match.
    "& .cm-panel": { background: "var(--panel)", color: "var(--text)", borderBottom: "1px solid var(--border)" },
    "& .cm-panel .cm-textfield": { background: "var(--panel-2)", color: "var(--text)", border: "1px solid var(--border)" },
    "& .cm-panel .cm-button": { background: "var(--panel-2)", color: "var(--text)", border: "1px solid var(--border)" },
    "& .cm-panel label": { color: "var(--muted)" },
  });
}

function emitSelection() {
  if (!view) return;
  const sel = view.state.selection.main;
  const text = sel.empty ? null : view.state.sliceDoc(sel.from, sel.to);
  emit("selection", text);
}

function createView() {
  currentLanguage = detectLanguage(props.value);
  const state = EditorState.create({
    doc: props.value,
    extensions: [
      highlightCompartment.of(syntaxHighlighting(highlightStyle(props.dark))),
      languageCompartment.of(languageExtension(props.value)),
      wrapCompartment.of(props.wrap ? EditorView.lineWrapping : []),
      search({ top: true }),
      keymap.of(searchKeymap),
      lineNumbers({
        domEventHandlers: {
          mousedown(v, block) {
            const lineNo = v.state.doc.lineAt(block.from).number;
            gutterDragAnchor = lineNo;
            selectLineRange(v, lineNo, lineNo, true);
            v.focus();
            return true;
          },
          mouseover(v, block) {
            if (gutterDragAnchor === null) return false;
            selectLineRange(v, gutterDragAnchor, v.state.doc.lineAt(block.from).number, false);
            return true;
          },
        },
      }),
      history(),
      EditorView.updateListener.of((u) => {
        if (u.docChanged) {
          emit("update:value", u.state.doc.toString());
          const lang = detectLanguage(u.state.doc.toString());
          if (lang !== currentLanguage) {
            currentLanguage = lang;
            u.view.dispatch({ effects: languageCompartment.reconfigure(languageExtension(u.state.doc.toString())) });
          }
        }
        if (u.selectionSet || u.docChanged) emitSelection();
        emit("history");
      }),
      themeCompartment.of(themeExtension()),
      baseThemeExtension(),
    ],
  });
  view = new EditorView({ state, parent: host.value! });
  emitSelection();
}

onMounted(() => {
  createView();
  window.addEventListener("mouseup", onWindowMouseUp);
});

watch(() => props.value, (v) => {
  if (!view) return;
  if (view.state.doc.toString() !== v) {
    // Tab switch: recreate the view so history starts fresh per tab
    view.destroy();
    createView();
  }
});

watch(() => props.fontSize, () => {
  if (!view) return;
  view.dispatch({ effects: themeCompartment.reconfigure(themeExtension()) });
});

watch(() => props.wrap, (w) => {
  if (!view) return;
  view.dispatch({ effects: wrapCompartment.reconfigure(w ? EditorView.lineWrapping : []) });
});

watch(() => props.dark, () => {
  if (!view) return;
  view.dispatch({
    effects: [themeCompartment.reconfigure(themeExtension()), highlightCompartment.reconfigure(syntaxHighlighting(highlightStyle(props.dark)))],
  });
});

function getView() { return view; }
function getSelection(): string | null {
  if (!view) return null;
  const sel = view.state.selection.main;
  return sel.empty ? null : view.state.sliceDoc(sel.from, sel.to);
}
function getSelectionRange(): { from: number; to: number } | null {
  if (!view) return null;
  const sel = view.state.selection.main;
  return sel.empty ? null : { from: sel.from, to: sel.to };
}
function getCaret(): number {
  if (!view) return 0;
  return view.state.selection.main.head;
}
function getDoc(): string {
  return view?.state.doc.toString() ?? "";
}
function replaceSelection(text: string) {
  if (!view) return;
  const sel = view.state.selection.main;
  view.dispatch({ changes: { from: sel.from, to: sel.to, insert: text }, selection: { anchor: sel.from + text.length } });
}
function applyRange(from: number, to: number, text: string) {
  if (!view) return;
  view.dispatch({ changes: { from, to, insert: text }, selection: { anchor: from + text.length } });
}
function selectRange(from: number, to: number) {
  if (!view) return;
  view.dispatch({ selection: { anchor: from, head: to }, effects: EditorView.scrollIntoView(from, { y: "center" }) });
  view.focus();
}
function focus() { view?.focus(); }
function openFind() { if (view) { openSearchPanel(view); view.focus(); } }
function doUndo() { if (view) undo(view); }
function doRedo() { if (view) redo(view); }
function canUndo() { return view ? undoDepth(view.state) > 0 : false; }
function canRedo() { return view ? redoDepth(view.state) > 0 : false; }

defineExpose({ getView, getSelection, getSelectionRange, getCaret, getDoc, replaceSelection, applyRange, selectRange, focus, openFind, doUndo, doRedo, canUndo, canRedo });

onBeforeUnmount(() => {
  window.removeEventListener("mouseup", onWindowMouseUp);
  gutterDragAnchor = null;
  view?.destroy();
  view = null;
});
</script>

<template>
  <div ref="host" class="editor-wrap" />
</template>
