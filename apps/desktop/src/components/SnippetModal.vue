<script setup lang="ts">
import { ref, watch } from "vue";

const props = defineProps<{ open: boolean }>();
const emit = defineEmits<{ (e: "close"): void; (e: "save", name: string): void }>();

const name = ref("");
const input = ref<HTMLInputElement | null>(null);

watch(() => props.open, (o) => {
  if (o) { name.value = ""; setTimeout(() => input.value?.focus(), 0); }
});

function submit() {
  const n = name.value.trim();
  if (!n) return;
  emit("save", n);
}
</script>

<template>
  <div v-if="open" class="script-overlay" @click.self="emit('close')">
    <div class="script-modal">
      <div class="script-head">
        <h3>New snippet</h3>
        <button class="script-close" @click="emit('close')">×</button>
      </div>
      <div class="param-body">
        <label class="param-row">
          <span class="param-label">Name</span>
          <input ref="input" v-model="name" class="param-input" placeholder="Snippet name"
                 @keydown.enter.prevent="submit" @keydown.escape="emit('close')" />
        </label>
      </div>
      <div class="script-actions">
        <button :disabled="!name.trim()" @click="submit">Save</button>
        <button class="param-cancel" @click="emit('close')">Cancel</button>
      </div>
    </div>
  </div>
</template>
