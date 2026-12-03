<script setup lang="ts">
import { ref } from "vue";
import { runAction } from "../lib/api";

const props = defineProps<{ open: boolean; doc: string; selection: { from: number; to: number } | null }>();
const emit = defineEmits<{ (e: "close"): void; (e: "apply", text: string): void }>();

const ids = ref("");
const log = ref<string[]>([]);
const busy = ref(false);

async function run() {
  const steps = ids.value.split(/[\n,]+/).map((s) => s.trim()).filter(Boolean);
  if (!steps.length) return;
  busy.value = true;
  log.value = [];
  try {
    const range = props.selection;
    const input = range ? props.doc.slice(range.from, range.to) : props.doc;
    let current = input;
    for (const id of steps) {
      const res = await runAction(id, current);
      if (res.kind === "validator" || res.kind === "inspector") {
        log.value.push(`${id}: ${res.info ?? "ok"}`);
        continue;
      }
      current = res.text;
      log.value.push(`${id}: done`);
    }
    emit("apply", current);
  } catch (e) {
    log.value.push(`error: ${e}`);
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div v-if="open" class="script-overlay" @click.self="emit('close')">
    <div class="script-modal">
      <div class="script-head">
        <h3>Workflow</h3>
        <button class="script-close" @click="emit('close')">×</button>
      </div>
      <textarea v-model="ids" class="script-src" placeholder="json-format\njson-minify" spellcheck="false" />
      <div class="script-actions">
        <button :disabled="busy || !ids.trim()" @click="run">{{ busy ? "Running…" : "Run workflow" }}</button>
      </div>
      <div v-if="log.length" class="script-output">
        <div v-for="(l, i) in log" :key="i" class="script-info">{{ l }}</div>
      </div>
    </div>
  </div>
</template>
