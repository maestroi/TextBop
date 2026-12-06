<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Fuse from "fuse.js";
import type { ActionInfo } from "../lib/api";

export interface CommandInfo { id: string; name: string; description: string; category: string; }

const props = defineProps<{
  open: boolean;
  actions: ActionInfo[];
  commands: CommandInfo[];
  recents: string[];
  favorites: string[];
}>();
const emit = defineEmits<{
  (e: "select", id: string): void;
  (e: "close"): void;
  (e: "toggle-favorite", id: string): void;
}>();

const query = ref("");
const active = ref(0);
const input = ref<HTMLInputElement | null>(null);

const all = computed(() => [...props.commands, ...props.actions]);

const fuse = computed(() => new Fuse(all.value, {
  keys: ["name", "id", "description", "tags", "aliases", "category"],
  threshold: 0.35,
  ignoreLocation: true,
}));

const results = computed(() => {
  if (!query.value.trim()) {
    const fav = props.favorites.map((id) => props.actions.find((a) => a.id === id)).filter(Boolean) as ActionInfo[];
    const rec = props.recents.map((id) => props.actions.find((a) => a.id === id)).filter(Boolean) as ActionInfo[];
    const seen = new Set<string>();
    const merged: (ActionInfo | CommandInfo)[] = [];
    for (const a of [...props.commands, ...fav, ...rec]) {
      if (!seen.has(a.id)) { seen.add(a.id); merged.push(a); }
    }
    return merged.slice(0, 12);
  }
  return fuse.value.search(query.value).slice(0, 12).map((r) => r.item);
});

watch(query, () => { active.value = 0; });
watch(() => props.open, (o) => {
  if (o) { query.value = ""; active.value = 0; setTimeout(() => input.value?.focus(), 0); }
});

function onKey(e: KeyboardEvent) {
  if (e.key === "ArrowDown") { e.preventDefault(); active.value = Math.min(active.value + 1, results.value.length - 1); }
  else if (e.key === "ArrowUp") { e.preventDefault(); active.value = Math.max(active.value - 1, 0); }
  else if (e.key === "Enter") { e.preventDefault(); const r = results.value[active.value]; if (r) emit("select", r.id); }
  else if (e.key === "Escape") { emit("close"); }
}
</script>

<template>
  <div v-if="open" class="palette-overlay" @click.self="emit('close')">
    <div class="palette">
      <input ref="input" v-model="query" placeholder="Search actions…" @keydown="onKey" />
      <div class="palette-list">
        <div v-for="(a, i) in results" :key="a.id" class="palette-item" :class="{ active: i === active }"
             @mouseenter="active = i" @click="emit('select', a.id)">
          <div>
            <div class="name">{{ a.name }}</div>
            <div class="desc">{{ a.description }}</div>
          </div>
          <button v-if="!a.id.startsWith('cmd:')" class="fav" :class="{ on: favorites.includes(a.id) }" title="Toggle favorite"
                  @click.stop="emit('toggle-favorite', a.id)">★</button>
          <div class="cat">{{ a.category }}</div>
        </div>
        <div v-if="results.length === 0" class="palette-item"><div class="desc">No matches</div></div>
      </div>
    </div>
  </div>
</template>
