<script setup>
import { computed } from 'vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import { normalizeRichTextHtml } from '@/richText'
import ArchiveBreadcrumbs from './Components/ArchiveBreadcrumbs.vue'
import ArchiveDocumentList from './Components/ArchiveDocumentList.vue'

const props = defineProps({
  category: { type: Object, default: null },
  topic: Object,
  entry: Object,
  relatedEntries: { type: Array, default: () => [] },
})

const entryBodyHtml = computed(() => normalizeRichTextHtml(props.entry?.body))
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <article class="mx-auto max-w-5xl space-y-5">
      <ArchiveBreadcrumbs
        :parents="[{ label: category?.name, href: category?.href }, { label: topic?.title, href: topic?.href }]"
        :current="entry.title"
      />

      <div class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.08]">
        <div class="pointer-events-none absolute inset-0 opacity-40">
          <div class="absolute left-8 top-0 h-px w-56 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute bottom-0 right-10 h-px w-72 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div v-if="entry.banner_image_path" class="relative h-32 overflow-hidden border-b border-white/10 sm:h-44 lg:h-56">
          <img :src="entry.banner_image_path" alt="" class="h-full w-full object-cover" />
          <div class="absolute inset-0 bg-gradient-to-t from-[color:var(--horizon-void-900)] via-[color:var(--horizon-void-900)]/55 to-transparent"></div>
        </div>

        <header class="relative mx-auto max-w-[76ch] px-4 pt-5 sm:px-6 sm:pt-8">
          <h1 class="hz-page-title break-words">
            {{ entry.title }}
          </h1>

          <p v-if="entry.excerpt" class="mt-3 break-words text-base leading-7 text-text-secondary md:text-lg">
            {{ entry.excerpt }}
          </p>

          <div class="mt-4 flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-white/10 pb-4 text-xs font-semibold text-text-muted">
            <HorizonBadge v-if="entry.minimum_rank_label" variant="muted" size="xs">{{ entry.minimum_rank_label }}</HorizonBadge>
            <span v-if="entry.published_label">Published {{ entry.published_label }}</span>
            <span v-if="entry.updated_label && entry.updated_label !== entry.published_label">Updated {{ entry.updated_label }}</span>
            <HorizonBadge v-for="tag in entry.tags" :key="tag.id" variant="accent" size="xs" class="max-w-full break-all">#{{ tag.name }}</HorizonBadge>
          </div>
        </header>

        <div class="relative mx-auto max-w-[76ch] px-4 py-5 sm:px-6 sm:py-7">
          <div
            v-if="entryBodyHtml"
            class="hz-rte-content flow-root wrap-anywhere text-base [&_code]:rounded-md [&_code]:bg-bg-elevated [&_code]:px-1 [&_pre]:overflow-x-auto [&_pre]:rounded-md [&_pre]:bg-bg-elevated [&_pre]:p-3 [&_table]:table-fixed [&_td]:bg-bg-elevated [&_mark]:rounded-md [&_mark]:px-1"
            v-html="entryBodyHtml"
          />
          <p v-else class="text-sm text-text-secondary">No document content has been written yet.</p>
        </div>
      </div>

      <section v-if="relatedEntries.length" class="space-y-4">
        <h2 class="text-2xl font-black text-horizon-white">More from {{ topic?.title || category?.name || 'this archive area' }}</h2>

        <ArchiveDocumentList :entries="relatedEntries" />
      </section>
    </article>
  </HorizonContainer>
</template>

<style scoped>
:deep(.hz-rte-content .hz-rte-callout) {
  border-radius: 0 !important;
}
</style>
