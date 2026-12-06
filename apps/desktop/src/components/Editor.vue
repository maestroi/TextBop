<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { EditorView, lineNumbers } from "@codemirror/view";
import { EditorState, Compartment } from "@codemirror/state";
import { json } from "@codemirror/lang-json";
import { history, undo, redo, undoDepth, redoDepth } from "@codemirror/commands";

const props = defineProps<{ value: string; fontSize: number; dark: boolean }>();
const emit = defineEmits<{ (e: "update:value", v: string): void; (e: "selection", sel: string | null): void; (e: "history"): void }>();

const host = ref<HTMLDivElement | null>(null);
let view: EditorView | null = null;
const themeCompartment = new Compartment();

function themeExtension() {
  return EditorView.theme({
    "&": { height: "100%", fontSize: `${props.fontSize}px`, background: "var(--bg)", color: "var(--text)" },
    ".cm-scroller": { overflow: "auto" },
    ".cm-content": { color: "var(--text)", caretColor: "var(--accent)" },
    ".cm-lineNumbers .cm-gutterElement": { padding: "0 8px 0 10px" },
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
  });
}

function emitSelection() {
  if (!view) return;
  const sel = view.state.selection.main;
  const text = sel.empty ? null : view.state.sliceDoc(sel.from, sel.to);
  emit("selection", text);
}

function createView() {
  const state = EditorState.create({
    doc: props.value,
    extensions: [
      json(),
      lineNumbers(),
      history(),
      EditorView.updateListener.of((u) => {
        if (u.docChanged) emit("update:value", u.state.doc.toString());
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

onMounted(createView);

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

watch(() => props.dark, () => {
  if (!view) return;
  view.dispatch({ effects: themeCompartment.reconfigure(themeExtension()) });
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
function doUndo() { if (view) undo(view); }
function doRedo() { if (view) redo(view); }
function canUndo() { return view ? undoDepth(view.state) > 0 : false; }
function canRedo() { return view ? redoDepth(view.state) > 0 : false; }

defineExpose({ getView, getSelection, getSelectionRange, getCaret, getDoc, replaceSelection, applyRange, selectRange, focus, doUndo, doRedo, canUndo, canRedo });

onBeforeUnmount(() => { view?.destroy(); view = null; });
</script>

<template>
  <div ref="host" class="editor-wrap" />
</template>
