<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ family: string }>()
const label = computed(() => {
  const map: Record<string, string> = {
    Python: 'Py',
    'Node.js': 'JS',
    Java: 'Jv',
    PHP: 'PHP',
    Git: 'Git',
    'C/C++': 'C+',
    CMake: 'CM',
    Go: 'Go',
    Rust: 'Rs',
    '.NET': '.N',
  }
  return map[props.family] ?? props.family.slice(0, 2)
})
</script>

<template>
  <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-border bg-muted text-xs font-semibold text-foreground">
    {{ label }}
  </div>
</template>
