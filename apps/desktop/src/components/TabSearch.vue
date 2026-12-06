<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { searchTabs, type TabInfo, type TabMatch } from "../lib/tabsearch";

export type { TabInfo, TabMatch };

const props = defineProps<{ open: boolean; tabs: TabInfo[] }>();
const emit = defineEmits<{ (e: "close"): void; (e: "select", m: TabMatch): void }>();

const query = ref("");
const active = ref(0);
const input = ref<HTMLInputElement | null>(null);

const results = computed<TabMatch[]>(() => searchTabs(props.tabs, query.value));

watch(query, () => { active.value = 0; });
watch(() => props.open, (o) => {
  if (o) { query.value = ""; active.value = 0; setTimeout(() => input.value?.focus(), 0); }
});

function onKey(e: KeyboardEvent) {
  if (e.key === "ArrowDown") { e.preventDefault(); active.value = Math.min(active.value + 1, results.value.length - 1); }
  else if (e.key === "ArrowUp") { e.preventDefault(); active.value = Math.max(active.value - 1, 0); }
  else if (e.key === "Enter") { e.preventDefault(); const r = results.value[active.value]; if (r) emit("select", r); }
  else if (e.key === "Escape") { emit("close"); }
}
</script>

<template>
  <div v-if="open" class="palette-overlay" @click.self="emit('close')">
    <div class="palette">
      <input ref="input" v-model="query" placeholder="Search all tabs…" @keydown="onKey" />
      <div class="palette-list">
        <div v-for="(m, i) in results" :key="m.tabId + ':' + m.offset" class="palette-item" :class="{ active: i === active }"
             @mouseenter="active = i" @click="emit('select', m)">
          <div>
            <div class="name">{{ m.tabTitle }} <span class="cat">line {{ m.line }}</span></div>
            <div class="desc">{{ m.snippet }}</div>
          </div>
        </div>
        <div v-if="query.trim() && results.length === 0" class="palette-item"><div class="desc">No matches</div></div>
      </div>
    </div>
  </div>
</template>
