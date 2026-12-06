<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import type { ParamSpec } from "../lib/api";

const props = defineProps<{ open: boolean; actionName: string; params: ParamSpec[] }>();
const emit = defineEmits<{ (e: "close"): void; (e: "submit", params: Record<string, unknown>): void }>();

const values = reactive<Record<string, unknown>>({});
const error = ref<string | null>(null);

function tyOf(p: ParamSpec): string {
  return typeof p.ty === "string" ? p.ty : "Enum";
}

function enumValues(p: ParamSpec): string[] {
  return typeof p.ty === "object" ? p.ty.Enum : [];
}

function init() {
  for (const p of props.params) {
    if (p.default !== undefined) values[p.name] = p.default;
    else if (tyOf(p) === "Bool") values[p.name] = false;
    else if (tyOf(p) === "Int" || tyOf(p) === "Decimal") values[p.name] = p.min ?? 0;
    else if (tyOf(p) === "Enum") values[p.name] = enumValues(p)[0] ?? "";
    else values[p.name] = "";
  }
  error.value = null;
}

watch(() => props.open, (o) => { if (o) init(); });

function submit() {
  const out: Record<string, unknown> = {};
  for (const p of props.params) {
    const v = values[p.name];
    const t = tyOf(p);
    if (t === "Int" || t === "Decimal") {
      const n = Number(v);
      if (Number.isNaN(n)) { error.value = `${p.label}: must be a number`; return; }
      if (p.min !== undefined && n < p.min) { error.value = `${p.label}: must be >= ${p.min}`; return; }
      if (p.max !== undefined && n > p.max) { error.value = `${p.label}: must be <= ${p.max}`; return; }
      out[p.name] = n;
    } else if (t === "Bool") {
      out[p.name] = Boolean(v);
    } else {
      const s = String(v ?? "");
      if (p.required && !s.trim()) { error.value = `${p.label}: required`; return; }
      out[p.name] = s;
    }
  }
  emit("submit", out);
}
</script>

<template>
  <div v-if="open" class="script-overlay" @click.self="emit('close')">
    <div class="script-modal param-modal">
      <div class="script-head">
        <h3>{{ actionName }}</h3>
        <button class="script-close" @click="emit('close')">×</button>
      </div>
      <div class="param-body">
        <label v-for="p in params" :key="p.name" class="param-row">
          <span class="param-label">{{ p.label }}</span>
          <span v-if="p.description" class="param-desc">{{ p.description }}</span>
          <select v-if="tyOf(p) === 'Enum'" v-model="values[p.name]" class="param-input">
            <option v-for="o in enumValues(p)" :key="o" :value="o">{{ o }}</option>
          </select>
          <input v-else-if="tyOf(p) === 'Bool'" type="checkbox" v-model="values[p.name]" />
          <input v-else-if="tyOf(p) === 'Int' || tyOf(p) === 'Decimal'" type="number" v-model="values[p.name]" class="param-input" :min="p.min" :max="p.max" />
          <textarea v-else-if="tyOf(p) === 'Multiline'" v-model="values[p.name]" class="param-input param-textarea" rows="3" />
          <input v-else v-model="values[p.name]" class="param-input" :type="p.sensitive ? 'password' : 'text'" />
        </label>
      </div>
      <div v-if="error" class="script-error">{{ error }}</div>
      <div class="script-actions">
        <button @click="submit">Run</button>
        <button class="param-cancel" @click="emit('close')">Cancel</button>
      </div>
    </div>
  </div>
</template>
