<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import Editor from "./components/Editor.vue";
import ScriptRunner from "./components/ScriptRunner.vue";
import ParamModal from "./components/ParamModal.vue";
import MarkdownPreview from "./components/MarkdownPreview.vue";
import WorkflowRunner from "./components/WorkflowRunner.vue";
import HelpModal from "./components/HelpModal.vue";
import TabSearch, { type TabMatch } from "./components/TabSearch.vue";
import Snippets from "./components/Snippets.vue";
import SnippetModal from "./components/SnippetModal.vue";
import Palette, { type CommandInfo } from "./components/Palette.vue";
import StatusBar from "./components/StatusBar.vue";
import { listActions, runAction, listSnippets, addSnippet, deleteSnippet, type ActionInfo, type ActionResult, type Snippet } from "./lib/api";
import { loadSettings, saveSettings as persistSettings, type Settings } from "./lib/settings";
import { isStale, type TransformSnapshot } from "./lib/transform";
import { canPreviewDiff, diffLines, type DiffLine } from "./lib/diff";
import { detectFormat, detectLanguage } from "./lib/detect";
import { renderMarkdown } from "./lib/markdown";
import { loadTabs, loadActiveTabId, saveTabs, clearTabs, loadLastClosedTab, saveLastClosedTab } from "./lib/tabs";
import { extractCommand } from "./lib/command";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { getVersion } from "@tauri-apps/api/app";

interface Tab { id: string; title: string; text: string; revision: number; }

const savedTabs = loadTabs();
const tabs = ref<Tab[]>(savedTabs ?? [{ id: "t1", title: "Scratch", text: "", revision: 0 }]);
const savedActive = loadActiveTabId();
const activeTabId = ref(savedTabs?.some((t) => t.id === savedActive) ? savedActive! : tabs.value[0].id);
const lastClosed = ref<Tab | null>(loadLastClosedTab());
const actions = ref<ActionInfo[]>([]);
const commands: CommandInfo[] = [
  { id: "cmd:copy", name: "Copy", description: "Copy selection (or document) to clipboard", category: "Commands" },
  { id: "cmd:copy-command", name: "Copy as command", description: "Copy just the command line (strip comments/whitespace)", category: "Commands" },
  { id: "cmd:search-tabs", name: "Search tabs", description: "Find a match across all tabs", category: "Commands" },
  { id: "cmd:snippets", name: "Snippets", description: "Insert a saved snippet", category: "Commands" },
  { id: "cmd:new-snippet", name: "New snippet", description: "Save selection (or document) as a snippet", category: "Commands" },
  { id: "cmd:script", name: "Script", description: "Run a Boop-compatible script", category: "Commands" },
  { id: "cmd:workflow", name: "Workflow", description: "Run a workflow", category: "Commands" },
  { id: "cmd:help", name: "Help", description: "Help & features", category: "Commands" },
  { id: "cmd:check-updates", name: "Check for updates", description: "Check for a new version", category: "Commands" },
  { id: "cmd:settings", name: "Settings", description: "Open settings", category: "Commands" },
];
const paletteOpen = ref(false);
const settingsOpen = ref(false);
const settings = ref<Settings>(loadSettings());
const status = ref("Ready");
const statusKind = ref<"ok" | "err" | "info">("info");
const toast = ref<{ msg: string; kind: "ok" | "err" } | null>(null);
const editorRef = ref<InstanceType<typeof Editor> | null>(null);
const canUndo = ref(false);
const canRedo = ref(false);
const busy = ref(false);
const requestCounter = ref(0);
const staleResult = ref<{ snapshot: TransformSnapshot; result: ActionResult } | null>(null);
const diffPreview = ref<{ snapshot: TransformSnapshot; result: ActionResult; lines: DiffLine[] } | null>(null);
const recents = ref<string[]>(loadRecents());
const favorites = ref<string[]>(loadFavorites());
const lastActionId = ref<string | null>(null);
const scriptOpen = ref(false);
const paramModal = ref<{ id: string; name: string; params: import("./lib/api").ParamSpec[] } | null>(null);
const workflowOpen = ref(false);
const helpOpen = ref(false);
const searchOpen = ref(false);
const snippetsOpen = ref(false);
const snippetModalOpen = ref(false);
const snippets = ref<Snippet[]>([]);
const version = ref("");
const updateBusy = ref(false);
const pendingUpdateVersion = ref<string | null>(null);
const pendingUpdateNotes = ref<string | null>(null);
let pendingUpdate: { version: string; downloadAndInstall: () => Promise<void> } | null = null;
let pendingSnippetText: string | null = null;
let toastTimer: number | undefined;
let tabCounter = Math.max(0, ...tabs.value.map((t) => Number(t.id.replace(/\D/g, "")) || 0));

const activeTab = computed(() => tabs.value.find((t) => t.id === activeTabId.value) ?? tabs.value[0]);
const text = computed(() => activeTab.value.text);
const chars = computed(() => text.value.length);
const lines = computed(() => text.value.split("\n").length);
// Status label: detected code language when there is one, else the data format.
const format = computed(() => {
  const lang = detectLanguage(text.value);
  return lang !== "text" ? lang : detectFormat(text.value);
});
const showPreview = computed(() => format.value === "markdown" || (selection.value !== null && detectFormat(selection.value) === "markdown"));

function loadRecents(): string[] {
  try { return JSON.parse(localStorage.getItem("textbop.recents") ?? "[]"); } catch { return []; }
}
function loadFavorites(): string[] {
  try { return JSON.parse(localStorage.getItem("textbop.favorites") ?? "[]"); } catch { return []; }
}
function persistRecents() { localStorage.setItem("textbop.recents", JSON.stringify(recents.value.slice(0, 8))); }
function persistFavorites() { localStorage.setItem("textbop.favorites", JSON.stringify(favorites.value)); }

function showToast(msg: string, kind: "ok" | "err" = "ok") {
  toast.value = { msg, kind };
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => { toast.value = null; }, 2200);
}

function applyTheme() { document.documentElement.dataset.theme = settings.value.theme; }

function togglePalette() { paletteOpen.value = !paletteOpen.value; }

function captureSnapshot(): TransformSnapshot | null {
  const ed = editorRef.value;
  if (!ed) return null;
  const doc = ed.getDoc();
  const range = ed.getSelectionRange();
  const caret = ed.getCaret();
  const input = range ? doc.slice(range.from, range.to) : doc;
  return {
    requestId: ++requestCounter.value,
    actionId: "",
    docRevision: activeTab.value.revision,
    input,
    selection: range,
    caret,
  };
}

function applyResult(snapshot: TransformSnapshot, result: ActionResult) {
  const ed = editorRef.value;
  if (!ed) return;
  if (snapshot.selection) {
    ed.applyRange(snapshot.selection.from, snapshot.selection.to, result.text);
  } else {
    ed.applyRange(0, ed.getDoc().length, result.text);
  }
}

function recordRecent(id: string) {
  recents.value = [id, ...recents.value.filter((r) => r !== id)].slice(0, 8);
  persistRecents();
}

function toggleFavorite(id: string) {
  if (favorites.value.includes(id)) favorites.value = favorites.value.filter((f) => f !== id);
  else favorites.value = [...favorites.value, id];
  persistFavorites();
}

function runCommand(id: string) {
  paletteOpen.value = false;
  if (id === "cmd:copy") copyResult();
  else if (id === "cmd:copy-command") copyCommand();
  else if (id === "cmd:search-tabs") searchOpen.value = true;
  else if (id === "cmd:snippets") openSnippets();
  else if (id === "cmd:new-snippet") newSnippet();
  else if (id === "cmd:script") scriptOpen.value = true;
  else if (id === "cmd:workflow") workflowOpen.value = true;
  else if (id === "cmd:help") helpOpen.value = true;
  else if (id === "cmd:check-updates") checkForUpdates();
  else if (id === "cmd:settings") settingsOpen.value = true;
}

async function run(id: string, params: Record<string, unknown> = {}) {
  if (id.startsWith("cmd:")) { runCommand(id); return; }
  if (busy.value) return;
  const action = actions.value.find((a) => a.id === id);
  if (action && action.params.length > 0 && Object.keys(params).length === 0) {
    paletteOpen.value = false;
    paramModal.value = { id, name: action.name, params: action.params };
    return;
  }
  paletteOpen.value = false;
  const snapshot = captureSnapshot();
  if (!snapshot) return;
  snapshot.actionId = id;
  busy.value = true;
  try {
    const res = await runAction(id, snapshot.input, params);
    if (isStale(snapshot, activeTab.value.revision)) {
      staleResult.value = { snapshot, result: res };
      status.value = `${id}: document changed during execution`;
      statusKind.value = "err";
      return;
    }
    if (res.kind === "validator" || res.kind === "inspector") {
      status.value = `${id}: ${res.info ?? "ok"}`;
      statusKind.value = "ok";
      if (res.info) showToast(res.info, "ok");
      recordRecent(id);
      lastActionId.value = id;
      return;
    }
    recordRecent(id);
    lastActionId.value = id;
    if (res.text !== snapshot.input && settings.value.diffPreview) {
      if (canPreviewDiff(snapshot.input, res.text)) {
        diffPreview.value = { snapshot, result: res, lines: diffLines(snapshot.input, res.text) };
        return;
      }
      showToast("Diff preview skipped: too many lines", "ok");
    }
    applyResult(snapshot, res);
    status.value = `${id}: done`;
    statusKind.value = "ok";
    if (res.info) showToast(res.info, "ok");
    if (res.warnings.length) showToast(res.warnings[0], "err");
  } catch (e) {
    status.value = `${id}: ${e}`;
    statusKind.value = "err";
    showToast(String(e), "err");
  } finally {
    busy.value = false;
  }
}

function submitParams(params: Record<string, unknown>) {
  const pending = paramModal.value;
  paramModal.value = null;
  if (pending) run(pending.id, params);
}

function applyDiff() {
  if (!diffPreview.value) return;
  const { snapshot, result } = diffPreview.value;
  diffPreview.value = null;
  applyResult(snapshot, result);
  status.value = `${snapshot.actionId}: done`;
  statusKind.value = "ok";
}

function discardDiff() {
  diffPreview.value = null;
  status.value = "Diff discarded";
  statusKind.value = "info";
}

function applyStale() {
  if (!staleResult.value) return;
  const { snapshot, result } = staleResult.value;
  staleResult.value = null;
  applyResult(snapshot, result);
  status.value = `${snapshot.actionId}: applied stale result`;
  statusKind.value = "ok";
}

function discardStale() {
  staleResult.value = null;
  status.value = "Stale result discarded";
  statusKind.value = "info";
}

function applyScriptResult(text: string, label = "Script") {
  const ed = editorRef.value;
  if (!ed) return;
  const range = ed.getSelectionRange();
  if (range) ed.applyRange(range.from, range.to, text);
  else ed.applyRange(0, ed.getDoc().length, text);
  scriptOpen.value = false;
  workflowOpen.value = false;
  status.value = `${label} applied`;
  statusKind.value = "ok";
}

async function openSnippets() {
  try { snippets.value = await listSnippets(); } catch (e) { showToast(String(e), "err"); return; }
  snippetsOpen.value = true;
}

async function newSnippet() {
  const sel = editorRef.value?.getSelection();
  const text = sel ?? text.value;
  if (!text.trim()) { showToast("Nothing to save", "err"); return; }
  // window.prompt is not supported in Tauri webviews; capture the text and
  // ask for the name in a modal instead.
  pendingSnippetText = text;
  snippetModalOpen.value = true;
}

async function saveSnippet(name: string) {
  const text = pendingSnippetText;
  pendingSnippetText = null;
  snippetModalOpen.value = false;
  if (!text) return;
  try {
    await addSnippet(name, text);
    showToast("Snippet saved", "ok");
  } catch (e) { showToast(String(e), "err"); }
}

function insertSnippet(s: Snippet) {
  const ed = editorRef.value;
  if (!ed) return;
  // replaceSelection inserts at the caret when nothing is selected;
  // replacing the whole document here would destroy the user's text.
  ed.replaceSelection(s.text);
  snippetsOpen.value = false;
  status.value = `Snippet "${s.name}" inserted`;
  statusKind.value = "ok";
}

async function removeSnippet(id: string) {
  try {
    await deleteSnippet(id);
    snippets.value = snippets.value.filter((s) => s.id !== id);
  } catch (e) { showToast(String(e), "err"); }
}

function onTabMatch(m: TabMatch) {
  searchOpen.value = false;
  if (m.tabId !== activeTabId.value) switchTab(m.tabId);
  nextTick(() => editorRef.value?.selectRange(m.offset, m.offset + m.length));
}

function copyCommand() {
  const sel = editorRef.value?.getSelection();
  const out = extractCommand(sel ?? text.value);
  if (!out) { showToast("Nothing to copy", "err"); return; }
  navigator.clipboard.writeText(out).then(
    () => showToast("Copied command", "ok"),
    () => showToast("Clipboard unavailable", "err"),
  );
}

function copyResult() {
  const sel = editorRef.value?.getSelection();
  const out = sel ?? text.value;
  navigator.clipboard.writeText(out).then(
    () => showToast("Copied", "ok"),
    () => showToast("Clipboard unavailable", "err"),
  );
}

watch([tabs, activeTabId], () => saveTabs(tabs.value, activeTabId.value), { deep: true });

function clearSavedTabs() {
  clearTabs();
  tabs.value = [{ id: "t1", title: "Scratch", text: "", revision: 0 }];
  activeTabId.value = "t1";
  lastClosed.value = null;
  tabCounter = 1;
  staleResult.value = null;
  diffPreview.value = null;
  showToast("Saved tabs cleared", "ok");
}

function addTab() {
  tabCounter++;
  const id = `t${tabCounter}`;
  tabs.value.push({ id, title: `Tab ${tabCounter}`, text: "", revision: 0 });
  activeTabId.value = id;
}

function duplicateTab() {
  const src = activeTab.value;
  tabCounter++;
  const id = `t${tabCounter}`;
  tabs.value.push({ id, title: `${src.title} copy`, text: src.text, revision: 0 });
  activeTabId.value = id;
}

function stepTab(delta: number) {
  const idx = tabs.value.findIndex((t) => t.id === activeTabId.value);
  if (idx === -1 || tabs.value.length <= 1) return;
  switchTab(tabs.value[(idx + delta + tabs.value.length) % tabs.value.length].id);
}

const editingTabId = ref<string | null>(null);
const editingTitle = ref("");
// Refs inside v-for are arrays even when a single element matches.
const renameInput = ref<HTMLInputElement[]>([]);

function startRename(t: Tab) {
  editingTabId.value = t.id;
  editingTitle.value = t.title;
  nextTick(() => renameInput.value[0]?.select());
}

function commitRename() {
  const id = editingTabId.value;
  editingTabId.value = null;
  if (!id) return;
  const tab = tabs.value.find((t) => t.id === id);
  const title = editingTitle.value.trim();
  // Empty name keeps the old title; tabs persist via the deep watch on tabs.
  if (tab && title) tab.title = title;
}

function closeTab(id: string) {
  if (tabs.value.length <= 1) return;
  const idx = tabs.value.findIndex((t) => t.id === id);
  const [closed] = tabs.value.splice(idx, 1);
  lastClosed.value = closed;
  saveLastClosedTab(closed);
  if (activeTabId.value === id) {
    activeTabId.value = tabs.value[Math.max(0, idx - 1)].id;
  }
  staleResult.value = null;
  diffPreview.value = null;
}

function restoreClosedTab() {
  const t = lastClosed.value;
  if (!t) return;
  tabs.value.push({ ...t });
  activeTabId.value = t.id;
  lastClosed.value = null;
  saveLastClosedTab(null);
}

function switchTab(id: string) {
  if (id === activeTabId.value) return;
  activeTabId.value = id;
  staleResult.value = null;
  diffPreview.value = null;
}

function onKeydown(e: KeyboardEvent) {
  if (diffPreview.value) {
    if (e.key === "Enter") { e.preventDefault(); applyDiff(); }
    else if (e.key === "Escape") { e.preventDefault(); discardDiff(); }
    return;
  }
  if (staleResult.value) {
    if (e.key === "Enter") { e.preventDefault(); applyStale(); }
    else if (e.key === "Escape") { e.preventDefault(); discardStale(); }
    return;
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f" && !isEditorFocused()) { e.preventDefault(); editorRef.value?.openFind(); }
  else if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "c") { e.preventDefault(); copyResult(); }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "t") { e.preventDefault(); addTab(); }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "d") { e.preventDefault(); duplicateTab(); }
  else if ((e.ctrlKey || e.metaKey) && (e.key === "Tab" || e.key === "PageUp" || e.key === "PageDown")) {
    e.preventDefault();
    stepTab(e.key === "Tab" ? (e.shiftKey ? -1 : 1) : e.key === "PageUp" ? -1 : 1);
  }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") { e.preventDefault(); togglePalette(); }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === ",") { e.preventDefault(); settingsOpen.value = !settingsOpen.value; }
  else if ((e.ctrlKey || e.metaKey) && e.key === "Enter") { e.preventDefault(); if (lastActionId.value) run(lastActionId.value); }
  else if ((e.ctrlKey || e.metaKey) && /^[1-9]$/.test(e.key)) {
    const idx = Number(e.key) - 1;
    if (tabs.value[idx]) { e.preventDefault(); switchTab(tabs.value[idx].id); }
  }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "w") { e.preventDefault(); closeTab(activeTabId.value); }
  else if (e.key === "F2" && !isEditorFocused()) { e.preventDefault(); startRename(activeTab.value); }
  else if (e.key === "Escape") { paletteOpen.value = false; settingsOpen.value = false; }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z" && !(e.shiftKey)) {
    if (!isEditorFocused()) { e.preventDefault(); doUndo(); }
  }
  else if ((e.ctrlKey || e.metaKey) && (e.key.toLowerCase() === "y" || (e.key.toLowerCase() === "z" && e.shiftKey))) {
    if (!isEditorFocused()) { e.preventDefault(); doRedo(); }
  }
}
function isEditorFocused() {
  const el = document.activeElement;
  return !!el && !!el.closest(".editor-wrap");
}

function onEditorSelection(sel: string | null) {
  selection.value = sel;
}
function onEditorHistory() {
  canUndo.value = editorRef.value?.canUndo() ?? false;
  canRedo.value = editorRef.value?.canRedo() ?? false;
}
function doUndo() { editorRef.value?.doUndo(); }
function doRedo() { editorRef.value?.doRedo(); }
const selection = ref<string | null>(null);

function onEditorValue(v: string) {
  const tab = activeTab.value;
  tab.text = v;
  tab.revision++;
}

async function checkForUpdates() {
  if (updateBusy.value) return;
  updateBusy.value = true;
  try {
    const update = await check();
    if (!update) { showToast("You are up to date."); return; }
    pendingUpdate = update;
    pendingUpdateVersion.value = update.version;
    pendingUpdateNotes.value = update.notes ?? null;
    showToast(`Update ${update.version} available`);
  } catch (e) {
    showToast(`Update check failed: ${e}`, "err");
  } finally {
    updateBusy.value = false;
  }
}

async function installUpdate() {
  const update = pendingUpdate;
  if (!update || updateBusy.value) return;
  updateBusy.value = true;
  showToast(`Downloading ${update.version}…`);
  try {
    await update.downloadAndInstall();
    showToast("Installing…");
    await relaunch();
  } catch (e) {
    showToast(`Update failed: ${e}`, "err");
    pendingUpdate = null;
    pendingUpdateVersion.value = null;
    pendingUpdateNotes.value = null;
  } finally {
    updateBusy.value = false;
  }
}

function dismissUpdate() {
  pendingUpdate = null;
  pendingUpdateVersion.value = null;
  pendingUpdateNotes.value = null;
  showToast("Update available — skipped");
}

function saveSettings() { persistSettings(settings.value); applyTheme(); }

function resetSettings() {
  settings.value = { theme: "dark", fontSize: 14, diffPreview: true };
  saveSettings();
  showToast("Settings reset", "ok");
}

function exportConfig() {
  const data = { settings: settings.value, recents: recents.value, favorites: favorites.value };
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url; a.download = "textbop-config.json"; a.click();
  URL.revokeObjectURL(url);
  showToast("Config exported", "ok");
}

function importConfig() {
  const input = document.createElement("input");
  input.type = "file"; input.accept = "application/json";
  input.onchange = async () => {
    const f = input.files?.[0];
    if (!f) return;
    try {
      const data = JSON.parse(await f.text());
      if (data.settings) { settings.value = { ...settings.value, ...data.settings }; saveSettings(); }
      if (Array.isArray(data.recents)) { recents.value = data.recents; persistRecents(); }
      if (Array.isArray(data.favorites)) { favorites.value = data.favorites; persistFavorites(); }
      showToast("Config imported", "ok");
    } catch { showToast("Invalid config file", "err"); }
  };
  input.click();
}

onMounted(async () => {
  applyTheme();
  try { actions.value = await listActions(); } catch (e) { status.value = String(e); statusKind.value = "err"; }
  window.addEventListener("keydown", onKeydown);
  checkForUpdates();
  getVersion().then((v) => (version.value = v)).catch(() => {});
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
  window.clearTimeout(toastTimer);
});
</script>

<template>
  <div class="app">
    <div class="toolbar">
      <span />
      <div class="toolbar-center">
        <button class="icon-btn" :disabled="!canUndo" title="Undo (Ctrl+Z)" @click="doUndo">↶</button>
        <button class="search-btn" title="Search actions (Ctrl+B)" @click="togglePalette">&#x2315; Search actions <kbd>Ctrl+B</kbd></button>
        <button class="icon-btn" :disabled="!canRedo" title="Redo (Ctrl+Shift+Z)" @click="doRedo">↷</button>
      </div>
      <div class="toolbar-right">
        <span v-if="busy" class="busy">Running…</span>
        <span class="count">{{ actions.length }} actions</span>
        <button class="icon-btn" title="Settings (Ctrl+,)" @click="settingsOpen = !settingsOpen">&#x2699;&#xFE0E;</button>
      </div>
    </div>
    <div class="tabs">
      <div v-for="t in tabs" :key="t.id" class="tab" :class="{ active: t.id === activeTabId }" @click="switchTab(t.id)">
        <input v-if="editingTabId === t.id" ref="renameInput" class="tab-rename" v-model="editingTitle"
               @keydown.enter.stop="commitRename" @keydown.esc.stop="editingTabId = null" @blur="commitRename" />
        <span v-else class="tab-title" :title="`${t.title} · Double-click to rename`" @dblclick.stop="startRename(t)">{{ t.title }}</span>
        <button v-if="tabs.length > 1" class="tab-close" @click.stop="closeTab(t.id)">×</button>
      </div>
      <button class="tab-add" @click="addTab">+</button>
      <button v-if="lastClosed" class="tab-restore" :title="`Restore '${lastClosed.title}'`" @click="restoreClosedTab">&#x21A9; {{ lastClosed.title }}</button>
    </div>
    <div class="split">
      <Editor ref="editorRef" :value="text" :font-size="settings.fontSize" :dark="settings.theme === 'dark'" :wrap="settings.wordWrap"
              @update:value="onEditorValue" @selection="onEditorSelection" @history="onEditorHistory" />
      <MarkdownPreview v-if="showPreview" :text="text" />
    </div>
    <StatusBar :chars="chars" :lines="lines" :selection="selection?.length ?? 0" :format="format"
               :status="status" :status-kind="statusKind" />
    <Snippets :open="snippetsOpen" :snippets="snippets" @close="snippetsOpen = false" @insert="insertSnippet" @delete="removeSnippet" />
    <SnippetModal :open="snippetModalOpen" @close="snippetModalOpen = false" @save="saveSnippet" />
    <TabSearch :open="searchOpen" :tabs="tabs" @close="searchOpen = false" @select="onTabMatch" />
    <HelpModal :open="helpOpen" :actions="actions" @close="helpOpen = false" />
    <WorkflowRunner :open="workflowOpen" :doc="text" :selection="editorRef?.getSelectionRange() ?? null"
                    @close="workflowOpen = false" @apply="(t) => applyScriptResult(t, 'Workflow')" />
    <ParamModal :open="paramModal !== null" :action-name="paramModal?.name ?? ''" :params="paramModal?.params ?? []"
                @close="paramModal = null" @submit="submitParams" />
    <ScriptRunner :open="scriptOpen" :doc="text" :selection="editorRef?.getSelectionRange() ?? null" :caret="editorRef?.getCaret() ?? 0"
                  @close="scriptOpen = false" @apply="applyScriptResult" />
    <Palette :open="paletteOpen" :actions="actions" :commands="commands" :recents="recents" :favorites="favorites"
             @select="run" @close="paletteOpen = false" @toggle-favorite="toggleFavorite" />
    <div v-if="staleResult" class="stale-panel">
      <span>Document changed during execution. Enter apply · Esc discard</span>
      <button @click="applyStale">Apply result</button>
      <button @click="discardStale">Discard</button>
    </div>
    <div v-if="diffPreview" class="diff-overlay" @click.self="discardDiff">
      <div class="diff-modal">
        <h3>Diff preview</h3>
        <div class="diff-body">
          <div v-for="(l, i) in diffPreview.lines" :key="i" class="diff-line" :class="l.type">
            <span class="diff-marker">{{ l.type === "add" ? "+" : l.type === "del" ? "-" : " " }}</span>{{ l.text }}
          </div>
        </div>
        <div class="diff-actions">
          <span class="diff-hint">Enter apply · Esc discard</span>
          <button @click="applyDiff">Apply</button>
          <button @click="discardDiff">Discard</button>
        </div>
      </div>
    </div>
    <div v-if="settingsOpen" class="settings-panel">
      <h2>Settings</h2>
      <div class="version-line">v{{ version }}</div>
      <label>Theme</label>
      <select :value="settings.theme" @change="settings.theme = $event.target.value; saveSettings()">
        <option value="dark">Dark</option>
        <option value="light">Light</option>
      </select>
      <label>Font size</label>
      <input :value="settings.fontSize" type="number" min="10" max="32" @change="settings.fontSize = Number($event.target.value); saveSettings()" />
      <label class="check"><input type="checkbox" :checked="settings.diffPreview" @change="settings.diffPreview = $event.target.checked; saveSettings()" /> Diff preview before applying</label>
      <label class="check"><input type="checkbox" :checked="settings.wordWrap" @change="settings.wordWrap = $event.target.checked; saveSettings()" /> Word wrap</label>
      <div class="btn-grid">
        <button @click="exportConfig">Export config</button>
        <button @click="importConfig">Import config</button>
        <button @click="clearSavedTabs">Clear saved tabs</button>
        <button @click="resetSettings">Reset settings</button>
      </div>
      <button class="btn-block btn-close" @click="settingsOpen = false">Close</button>
    </div>
    <div v-if="pendingUpdateVersion" class="script-overlay" @click.self="dismissUpdate">
      <div class="script-modal update-modal">
        <div class="script-head">
          <h3>Update available</h3>
          <button class="script-close" @click="dismissUpdate">×</button>
        </div>
        <div class="update-body">
          <p>TextBop {{ pendingUpdateVersion }} is available. Update now?</p>
          <div v-if="pendingUpdateNotes" class="update-notes" v-html="renderMarkdown(pendingUpdateNotes)"></div>
          <p class="update-hint">Updates are downloaded from GitHub and verified before installing.</p>
          <div class="script-actions">
            <button @click="dismissUpdate">Later</button>
            <button class="btn-primary" @click="installUpdate" :disabled="updateBusy">Update now</button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="toast" class="toast" :class="toast.kind">{{ toast.msg }}</div>
  </div>
</template>
