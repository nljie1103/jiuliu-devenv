<script setup lang="ts">
import { computed } from 'vue'
import { cn } from '@/lib/utils'

const props = withDefaults(
  defineProps<{
    variant?: 'default' | 'secondary' | 'outline' | 'warning' | 'success' | 'danger'
    class?: string
  }>(),
  { variant: 'default', class: '' },
)

const classes = computed(() =>
  cn(
    'inline-flex items-center rounded-md border px-2 py-0.5 text-[11px] font-medium',
    props.variant === 'default' && 'border-transparent bg-primary text-primary-foreground',
    props.variant === 'secondary' && 'border-transparent bg-secondary text-secondary-foreground',
    props.variant === 'outline' && 'border-border text-foreground',
    props.variant === 'warning' && 'border-amber-500/20 bg-amber-500/10 text-amber-600 dark:text-amber-400',
    props.variant === 'success' && 'border-emerald-500/20 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400',
    props.variant === 'danger' && 'border-red-500/20 bg-red-500/10 text-red-600 dark:text-red-400',
    props.class,
  ),
)
</script>

<template>
  <span :class="classes"><slot /></span>
</template>
