<script setup lang="ts">
defineProps<{
  chars: number;
  lines: number;
  selection: number;
  format: string;
  status: string;
  statusKind: "ok" | "err" | "info";
}>();
</script>

<template>
  <div class="statusbar">
    <span>{{ chars }} chars</span>
    <span>{{ lines }} lines</span>
    <span v-if="selection > 0">{{ selection }} selected</span>
    <span class="fmt">{{ format }}</span>
    <span class="spacer" style="flex:1" />
    <span :class="statusKind === 'ok' ? 'ok' : statusKind === 'err' ? 'err' : ''">{{ status }}</span>
  </div>
</template>
