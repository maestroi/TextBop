<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import Editor from "./components/Editor.vue";
import Palette from "./components/Palette.vue";
import StatusBar from "./components/StatusBar.vue";
import { listActions, runAction, type ActionInfo } from "./lib/api";
import { loadSettings, saveSettings as persistSettings, type Settings } from "./lib/settings";

const text = ref("");
const selection = ref<string | null>(null);
const actions = ref<ActionInfo[]>([]);
const paletteOpen = ref(false);
const settingsOpen = ref(false);
const settings = ref<Settings>(loadSettings());
const status = ref("Ready");
const statusKind = ref<"ok" | "err" | "info">("info");
const toast = ref<{ msg: string; kind: "ok" | "err" } | null>(null);
const editorRef = ref<InstanceType<typeof Editor> | null>(null);
let toastTimer: number | undefined;

const chars = computed(() => text.value.length);
const lines = computed(() => text.value.split("\n").length);

function showToast(msg: string, kind: "ok" | "err" = "ok") {
  toast.value = { msg, kind };
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => { toast.value = null; }, 2200);
}

function applyTheme() {
  document.documentElement.dataset.theme = settings.value.theme;
}

function togglePalette() { paletteOpen.value = !paletteOpen.value; }

async function run(id: string) {
  paletteOpen.value = false;
  const sel = editorRef.value?.getSelection() ?? null;
  const input = sel ?? text.value;
  try {
    const res = await runAction(id, input);
    if (sel) {
      editorRef.value?.replaceSelection(res.text);
    } else {
      text.value = res.text;
    }
    status.value = `${id}: done`;
    statusKind.value = "ok";
    if (res.info) showToast(res.info, "ok");
    if (res.warnings.length) showToast(res.warnings[0], "err");
  } catch (e) {
    status.value = `${id}: ${e}`;
    statusKind.value = "err";
    showToast(String(e), "err");
  }
}

async function copyResult() {
  const sel = editorRef.value?.getSelection();
  const out = sel ?? text.value;
  try {
    await navigator.clipboard.writeText(out);
    showToast("Copied", "ok");
  } catch {
    showToast("Clipboard unavailable", "err");
  }
}

function onKeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") { e.preventDefault(); togglePalette(); }
  else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === ",") { e.preventDefault(); settingsOpen.value = !settingsOpen.value; }
  else if (e.key === "Escape") { paletteOpen.value = false; settingsOpen.value = false; }
}

function onEditorSelection(sel: string | null) { selection.value = sel; }

function onEditorValue(v: string) { text.value = v; }

function saveSettings() { persistSettings(settings.value); applyTheme(); }

onMounted(async () => {
  applyTheme();
  try { actions.value = await listActions(); } catch (e) { status.value = String(e); statusKind.value = "err"; }
  window.addEventListener("keydown", onKeydown);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
  window.clearTimeout(toastTimer);
});
</script>

<template>
  <div class="app">
    <div class="toolbar">
      <strong>TextBop</strong>
      <button @click="togglePalette">Search actions (Ctrl+B)</button>
      <button @click="copyResult">Copy</button>
      <button @click="settingsOpen = !settingsOpen">Settings</button>
      <span class="spacer" />
      <span style="color: var(--muted); font-size: 12px">{{ actions.length }} actions</span>
    </div>
    <Editor ref="editorRef" :value="text" :font-size="settings.fontSize" :dark="settings.theme === 'dark'"
            @update:value="onEditorValue" @selection="onEditorSelection" />
    <StatusBar :chars="chars" :lines="lines" :selection="selection?.length ?? 0"
               :status="status" :status-kind="statusKind" />
    <Palette :open="paletteOpen" :actions="actions" @select="run" @close="paletteOpen = false" />
    <div v-if="settingsOpen" class="settings-panel">
      <h2>Settings</h2>
      <label>Theme</label>
      <select :value="settings.theme" @change="settings.theme = $event.target.value; saveSettings()">
        <option value="dark">Dark</option>
        <option value="light">Light</option>
      </select>
      <label>Font size</label>
      <input :value="settings.fontSize" type="number" min="10" max="32" @change="settings.fontSize = Number($event.target.value); saveSettings()" />
      <div class="row">
        <button @click="settingsOpen = false">Close</button>
      </div>
    </div>
    <div v-if="toast" class="toast" :class="toast.kind">{{ toast.msg }}</div>
  </div>
</template>
