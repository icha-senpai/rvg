<script setup>
import { Link } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import ArchiveBreadcrumbs from './Components/ArchiveBreadcrumbs.vue'
import ArchiveDocumentList from './Components/ArchiveDocumentList.vue'

const props = defineProps({
  category: { type: Object, required: true },
  topics: { type: Array, default: () => [] },
  entries: { type: Array, default: () => [] },
})
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-8">
      <ArchiveBreadcrumbs :current="category.name" />

      <header class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055] p-4 sm:p-6">
        <div class="pointer-events-none absolute inset-0 opacity-40">
          <div class="absolute left-8 top-0 h-px w-56 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute bottom-0 right-10 h-px w-72 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div class="relative">
          <h1 class="hz-page-title break-words">
            {{ category.name }}
          </h1>

          <p v-if="category.description" class="mt-3 max-w-3xl text-sm leading-6 text-text-secondary md:text-base">
            {{ category.description }}
          </p>
        </div>
      </header>

      <section v-if="topics.length" class="space-y-4">
        <div class="flex items-center gap-3">
          <h2 class="text-2xl font-black text-horizon-white">Topics</h2>
          <HorizonBadge variant="muted">{{ topics.length }}</HorizonBadge>
        </div>

        <div class="grid gap-3 lg:grid-cols-2">
          <Link v-for="topic in topics" :key="topic.id" :href="topic.href" class="hz-surface-welcome group flex min-w-0 items-start gap-3 rounded-md border border-white/10 p-3 transition-colors hover:border-[color:var(--horizon-sunset-blue)]/45 sm:gap-4 sm:p-4">
              <div class="flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-md bg-[color:var(--horizon-void-800)] sm:size-20">
                <img v-if="topic.card_image_path" :src="topic.card_image_path" alt="" class="h-full w-full object-cover" loading="lazy" />
                <span v-else aria-hidden="true" class="text-2xl font-black text-[color:var(--horizon-sunset-blue)]">{{ topic.title.slice(0, 1).toUpperCase() }}</span>
              </div>

              <div class="min-w-0 flex-1">
                <h3 class="break-words text-lg font-black text-horizon-white group-hover:text-[color:var(--horizon-sunset-blue)]">{{ topic.title }}</h3>
                <p v-if="topic.description" class="mt-1 line-clamp-2 break-words text-sm leading-6 text-text-secondary">{{ topic.description }}</p>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-text-muted">
                  <HorizonBadge variant="muted" size="xs">{{ topic.minimum_rank_label }}</HorizonBadge>
                  <span>{{ topic.visible_entries_count }} {{ topic.visible_entries_count === 1 ? 'document' : 'documents' }}</span>
                </div>
              </div>
              <span aria-hidden="true" class="shrink-0 pt-1 text-sm text-text-muted group-hover:text-horizon-white">&rarr;</span>
          </Link>
        </div>

      </section>

      <section v-if="entries.length" class="space-y-4">
        <div class="flex flex-wrap items-center gap-3">
          <h2 class="text-2xl font-black text-horizon-white">Category Documents</h2>
          <HorizonBadge variant="muted">{{ entries.length }}</HorizonBadge>
        </div>
        <ArchiveDocumentList :entries="entries" />
      </section>

      <p v-if="!entries.length && !topics.length" class="hz-surface-welcome rounded-md border border-white/[0.055] p-6 text-sm text-text-secondary">
        No documents or topics are visible in this category.
      </p>
    </div>
  </HorizonContainer>
</template>
