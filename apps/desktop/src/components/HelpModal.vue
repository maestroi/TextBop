<script setup lang="ts">
import { computed } from "vue";
import type { ActionInfo } from "../lib/api";

const props = defineProps<{ open: boolean; actions: ActionInfo[] }>();
const emit = defineEmits<{ (e: "close"): void }>();

const grouped = computed(() => {
  const map = new Map<string, ActionInfo[]>();
  for (const a of props.actions) {
    if (!map.has(a.category)) map.set(a.category, []);
    map.get(a.category)!.push(a);
  }
  return [...map.entries()].sort(([a], [b]) => a.localeCompare(b));
});

const exampleScripts = [
  { title: "Uppercase selection", code: 'function main(state) {\n  state.text = state.selection.toUpperCase();\n}' },
  { title: "Reverse lines", code: 'function main(state) {\n  state.fullText = state.fullText.split("\\n").reverse().join("\\n");\n}' },
  { title: "Insert at caret", code: 'function main(state) {\n  state.insert("// TODO\\n");\n}' },
  { title: "JSON pretty-print", code: 'function main(state) {\n  state.text = JSON.stringify(JSON.parse(state.text), null, 2);\n}' },
];

const exampleWorkflows = [
  { title: "JSON cleanup", code: "json-format\\njson-minify" },
  { title: "Text normalize", code: "trim\\nremove-empty-lines\\nsort-lines-asc" },
  { title: "Hash pipeline", code: "sha256" },
];
</script>

<template>
  <div v-if="open" class="script-overlay" @click.self="emit('close')">
    <div class="script-modal help-modal">
      <div class="script-head">
        <h3>Help &amp; features</h3>
        <button class="script-close" @click="emit('close')">×</button>
      </div>
      <div class="help-body">
        <section>
          <h4>Features</h4>
          <ul>
            <li>Scratchpad tabs with per-tab revision tracking</li>
            <li>Rename tabs (double-click or F2)</li>
            <li>Search actions (Ctrl+B) with favorites &amp; recents</li>
            <li>Diff preview before applying transforms</li>
            <li>Script runner (Boop-compatible QuickJS)</li>
            <li>Workflow runner (chain of actions)</li>
            <li>Format detection in status bar</li>
            <li>Ctrl+Enter re-runs last action</li>
            <li>Ctrl+T new tab · Ctrl+D duplicate · Ctrl+Tab next tab · Ctrl+Shift+C copy result · Ctrl+F find/replace</li>
            <li>Portable config export/import</li>
          </ul>
        </section>
        <section>
          <h4>Actions ({{ actions.length }})</h4>
          <div v-for="[cat, list] in grouped" :key="cat" class="help-group">
            <div class="help-cat">{{ cat }}</div>
            <div class="help-items">
              <span v-for="a in list" :key="a.id" class="help-item">{{ a.name }}</span>
            </div>
          </div>
        </section>
        <section>
          <h4>Example scripts</h4>
          <div v-for="s in exampleScripts" :key="s.title" class="help-example">
            <div class="help-example-title">{{ s.title }}</div>
            <pre>{{ s.code }}</pre>
          </div>
        </section>
        <section>
          <h4>Example workflows</h4>
          <div v-for="w in exampleWorkflows" :key="w.title" class="help-example">
            <div class="help-example-title">{{ w.title }}</div>
            <pre>{{ w.code }}</pre>
          </div>
        </section>
      </div>
    </div>
  </div>
</template>
