<script setup>
import { Link } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'

defineProps({
  entries: { type: Array, required: true },
  showLocation: { type: Boolean, default: false },
})
</script>

<template>
  <ul class="hz-surface-welcome divide-y divide-white/[0.08] rounded-md border border-white/[0.08]">
    <li v-for="entry in entries" :key="entry.id">
      <Link
        :href="entry.href"
        class="group flex items-start gap-3 rounded-md px-4 py-4 transition-colors hover:bg-white/[0.04] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[color:var(--horizon-sunset-blue)] sm:gap-4 sm:px-5"
      >
        <div aria-hidden="true" class="grid size-9 shrink-0 place-items-center rounded-md border border-white/10 bg-white/[0.035] text-[color:var(--horizon-sunset-blue)]">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" class="size-4">
            <path d="M7 3h7l4 4v14H7zM14 3v5h4M10 12h5m-5 4h5" stroke-linejoin="round" stroke-linecap="round" />
          </svg>
        </div>
        <div class="min-w-0 flex-1">
          <p v-if="showLocation && (entry.topic?.title || entry.category?.name)" class="mb-1 break-words text-xs font-semibold text-text-muted">
            {{ entry.topic?.title || entry.category?.name }}
          </p>
          <h3 class="break-words text-base font-black text-horizon-white group-hover:text-[color:var(--horizon-sunset-blue)]">{{ entry.title }}</h3>
          <p v-if="entry.excerpt" class="mt-1 line-clamp-2 break-words text-sm leading-6 text-text-secondary">{{ entry.excerpt }}</p>
          <div v-if="entry.minimum_rank_label || entry.tags?.length || entry.updated_label" class="mt-2 flex flex-wrap items-center gap-1.5">
            <HorizonBadge v-if="entry.minimum_rank_label" variant="muted" size="xs">{{ entry.minimum_rank_label }}</HorizonBadge>
            <HorizonBadge v-for="tag in entry.tags" :key="tag.id" variant="accent" size="xs" class="max-w-full break-all">#{{ tag.name }}</HorizonBadge>
            <span v-if="entry.updated_label" class="text-xs text-text-muted">Updated {{ entry.updated_label }}</span>
          </div>
        </div>
        <span aria-hidden="true" class="shrink-0 pt-1 text-sm font-bold text-text-muted group-hover:text-horizon-white">&rarr;</span>
      </Link>
    </li>
  </ul>
</template>
