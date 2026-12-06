<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { Snippet } from "../lib/api";

const props = defineProps<{ open: boolean; snippets: Snippet[] }>();
const emit = defineEmits<{ (e: "close"): void; (e: "insert", s: Snippet): void; (e: "delete", id: string): void }>();

const query = ref("");
const active = ref(0);
const input = ref<HTMLInputElement | null>(null);

const results = computed(() => {
  const q = query.value.trim().toLowerCase();
  if (!q) return props.snippets;
  return props.snippets.filter((s) => s.name.toLowerCase().includes(q) || s.text.toLowerCase().includes(q));
});

watch(query, () => { active.value = 0; });
watch(() => props.open, (o) => {
  if (o) { query.value = ""; active.value = 0; setTimeout(() => input.value?.focus(), 0); }
});

function onKey(e: KeyboardEvent) {
  if (e.key === "ArrowDown") { e.preventDefault(); active.value = Math.min(active.value + 1, results.value.length - 1); }
  else if (e.key === "ArrowUp") { e.preventDefault(); active.value = Math.max(active.value - 1, 0); }
  else if (e.key === "Enter") { e.preventDefault(); const r = results.value[active.value]; if (r) emit("insert", r); }
  else if (e.key === "Delete" || e.key === "Backspace") { e.preventDefault(); const r = results.value[active.value]; if (r) emit("delete", r.id); }
  else if (e.key === "Escape") { emit("close"); }
}
</script>

<template>
  <div v-if="open" class="palette-overlay" @click.self="emit('close')">
    <div class="palette">
      <input ref="input" v-model="query" placeholder="Search snippets…" @keydown="onKey" />
      <div class="palette-list">
        <div v-for="(s, i) in results" :key="s.id" class="palette-item" :class="{ active: i === active }"
             @mouseenter="active = i" @click="emit('insert', s)">
          <div>
            <div class="name">{{ s.name }}</div>
            <div class="desc">{{ s.text.split("\n")[0] }}</div>
          </div>
          <button class="fav" title="Delete snippet" @click.stop="emit('delete', s.id)">×</button>
        </div>
        <div v-if="results.length === 0" class="palette-item"><div class="desc">No snippets</div></div>
      </div>
    </div>
  </div>
</template>
