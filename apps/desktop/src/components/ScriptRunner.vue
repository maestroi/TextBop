<script setup lang="ts">
import { ref } from "vue";
import { runScript, type ScriptResult } from "../lib/api";
import { utf16ToUtf8Offset } from "../lib/transform";

const props = defineProps<{ open: boolean; doc: string; selection: { from: number; to: number } | null; caret: number }>();
const emit = defineEmits<{ (e: "close"): void; (e: "apply", text: string): void }>();

const source = ref("");
const output = ref<ScriptResult | null>(null);
const error = ref<string | null>(null);
const busy = ref(false);

async function run() {
  busy.value = true;
  error.value = null;
  output.value = null;
  try {
    const doc = props.doc;
    const sel = props.selection;
    const selStart = sel ? utf16ToUtf8Offset(doc, sel.from) : null;
    const selEnd = sel ? utf16ToUtf8Offset(doc, sel.to) : null;
    const caret = utf16ToUtf8Offset(doc, props.caret);
    output.value = await runScript(source.value, doc, selStart, selEnd, caret);
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

function apply() {
  if (output.value?.text != null) emit("apply", output.value.text);
}
</script>

<template>
  <div v-if="open" class="script-overlay" @click.self="emit('close')">
    <div class="script-modal">
      <div class="script-head">
        <h3>Script runner</h3>
        <button class="script-close" @click="emit('close')">×</button>
      </div>
      <textarea v-model="source" class="script-src" placeholder="// Boop-compatible script\n// return { text: ... } or { insert: ... }" spellcheck="false" />
      <div class="script-actions">
        <button :disabled="busy || !source.trim()" @click="run">{{ busy ? "Running…" : "Run" }}</button>
        <button v-if="output?.text != null" @click="apply">Apply result</button>
      </div>
      <div v-if="error" class="script-error">{{ error }}</div>
      <div v-if="output" class="script-output">
        <div v-if="output.info.length" class="script-info">{{ output.info.join("\n") }}</div>
        <div v-if="output.errors.length" class="script-error">{{ output.errors.join("\n") }}</div>
        <pre v-if="output.text != null" class="script-text">{{ output.text }}</pre>
      </div>
    </div>
  </div>
</template>
