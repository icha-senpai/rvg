<script setup>
import { computed } from 'vue'
import { Link } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

const props = defineProps({
  parents: { type: Array, default: () => [] },
  current: { type: String, required: true },
})

const trail = computed(() => [
  { label: 'Horizon Archive', href: route('archive.index') },
  ...props.parents.filter(parent => parent?.href && parent?.label),
  { label: props.current },
])
</script>

<template>
  <nav aria-label="Archive breadcrumb">
    <ol class="flex flex-wrap items-center gap-x-1 gap-y-1 text-sm font-semibold text-text-secondary">
      <li v-for="(crumb, index) in trail" :key="index" class="flex min-w-0 items-center gap-1">
        <span v-if="index" aria-hidden="true" class="shrink-0 px-1 text-text-muted">/</span>
        <Link
          v-if="crumb.href"
          :href="crumb.href"
          class="min-w-0 break-words rounded-md px-2 py-1.5 underline decoration-white/25 underline-offset-4 transition hover:bg-white/[0.055] hover:text-horizon-white focus-visible:outline-2 focus-visible:outline-[color:var(--horizon-sunset-blue)]"
        >
          {{ crumb.label }}
        </Link>
        <span v-else aria-current="page" class="min-w-0 break-words px-2 py-1.5 text-horizon-white">{{ crumb.label }}</span>
      </li>
    </ol>
  </nav>
</template>
