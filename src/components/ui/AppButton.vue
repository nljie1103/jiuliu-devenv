<script setup lang="ts">
import { computed } from 'vue'
import { cn } from '@/lib/utils'

const props = withDefaults(
  defineProps<{
    variant?: 'default' | 'outline' | 'ghost' | 'destructive'
    size?: 'default' | 'sm' | 'icon'
    disabled?: boolean
    class?: string
  }>(),
  { variant: 'default', size: 'default', disabled: false, class: '' },
)

const classes = computed(() =>
  cn(
    'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50',
    props.variant === 'default' && 'bg-primary text-primary-foreground hover:bg-primary/90',
    props.variant === 'outline' && 'border border-border bg-background hover:bg-accent hover:text-accent-foreground',
    props.variant === 'ghost' && 'hover:bg-accent hover:text-accent-foreground',
    props.variant === 'destructive' && 'bg-destructive text-white hover:bg-destructive/90',
    props.size === 'default' && 'h-9 px-4 py-2',
    props.size === 'sm' && 'h-8 rounded-md px-3 text-xs',
    props.size === 'icon' && 'h-9 w-9',
    props.class,
  ),
)
</script>

<template>
  <button type="button" :disabled="disabled" :class="classes">
    <slot />
  </button>
</template>
