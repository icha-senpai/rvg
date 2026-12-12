<script setup>
import { computed, ref, watch } from 'vue'
import { router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import ArchiveBreadcrumbs from './Components/ArchiveBreadcrumbs.vue'
import ArchiveDocumentList from './Components/ArchiveDocumentList.vue'

const props = defineProps({
  topic: Object,
  category: { type: Object, default: null },
  entries: { type: Array, default: () => [] },
  tagOptions: { type: Array, default: () => [] },
  filters: { type: Object, default: () => ({}) },
})

const search = ref(props.filters?.search ?? '')
const sort = ref(props.filters?.sort ?? 'default')
const tag = ref(props.filters?.tag ?? '')
let searchTimer = null

const hasActiveFilters = computed(() => Boolean(
  String(props.filters?.search ?? '').trim()
  || props.filters?.tag
  || (props.filters?.sort && props.filters.sort !== 'default')
))

const tagSelectOptions = computed(() => [
  { value: '', label: 'All tags' },
  ...(props.tagOptions ?? []).map(item => ({
    value: item.slug,
    label: `#${item.name} (${item.entries_count})`,
  })),
])

const sortOptions = [
  { value: 'default', label: 'Topic order' },
  { value: 'title', label: 'Title A-Z' },
  { value: 'recent', label: 'Recently updated' },
  { value: 'oldest', label: 'Oldest updated' },
]

function currentQuery(overrides = {}) {
  const next = {
    search: search.value,
    sort: sort.value,
    tag: tag.value,
    ...overrides,
  }

  const query = {}
  const trimmed = String(next.search ?? '').trim()

  if (trimmed) query.search = trimmed
  if (next.tag) query.tag = next.tag
  if (next.sort && next.sort !== 'default') query.sort = next.sort

  return query
}

function visitWithFilters(overrides = {}) {
  router.visit(route('archive.topic', props.topic.slug), {
    data: currentQuery(overrides),
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['entries', 'tagOptions', 'filters'],
  })
}

watch(search, value => {
  clearTimeout(searchTimer)
  searchTimer = setTimeout(() => {
    visitWithFilters({ search: value })
  }, 250)
})

function applyFilters() {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }

  visitWithFilters()
}

function clearFilters() {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }

  search.value = ''
  sort.value = 'default'
  tag.value = ''

  router.visit(route('archive.topic', props.topic.slug), {
    data: {},
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['entries', 'tagOptions', 'filters'],
  })
}
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-8">
      <ArchiveBreadcrumbs :parents="[{ label: category?.name, href: category?.href }]" :current="topic.title" />

      <header class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055]">
        <div class="pointer-events-none absolute inset-0 opacity-40">
          <div class="absolute left-8 top-0 h-px w-56 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute bottom-0 right-10 h-px w-72 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div v-if="topic.banner_image_path" class="relative h-28 overflow-hidden border-b border-white/10 sm:h-40 lg:h-48">
          <img :src="topic.banner_image_path" alt="" class="h-full w-full object-cover" />
          <div class="absolute inset-0 bg-gradient-to-t from-[color:var(--horizon-void-900)] via-[color:var(--horizon-void-900)]/55 to-transparent"></div>
        </div>

        <div class="relative p-4 sm:p-6">
          <h1 class="hz-page-title break-words">
            {{ topic.title }}
          </h1>

          <p v-if="topic.description" class="mt-3 max-w-3xl text-sm leading-6 text-text-secondary md:text-base">
            {{ topic.description }}
          </p>

          <div class="mt-3">
            <HorizonBadge variant="muted">{{ topic.minimum_rank_label }}</HorizonBadge>
          </div>
        </div>
      </header>

      <section class="space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 class="text-2xl font-black text-horizon-white">Documents</h2>
          <p class="text-sm tabular-nums text-text-secondary" role="status">{{ entries.length }} {{ hasActiveFilters ? 'matching ' : '' }}{{ entries.length === 1 ? 'document' : 'documents' }}</p>
        </div>

        <form role="search" aria-label="Search this topic" class="hz-surface-welcome flex flex-col gap-2 rounded-md border border-white/[0.055] p-3 lg:flex-row lg:items-center" @submit.prevent="applyFilters">
          <HorizonInput v-model="search" type="search" aria-label="Search this topic" placeholder="Search this topic..." class="lg:min-w-0 lg:flex-1" />
          <div class="grid grid-cols-2 gap-2 lg:min-w-76">
            <HorizonSelect v-model="tag" :options="tagSelectOptions" :aria-label="`Filter documents: ${tagSelectOptions.find(option => option.value === tag)?.label ?? 'All tags'}`" @update:model-value="applyFilters" class="min-w-0" />
            <HorizonSelect v-model="sort" :options="sortOptions" :aria-label="`Sort documents: ${sortOptions.find(option => option.value === sort)?.label ?? 'Topic order'}`" @update:model-value="applyFilters" class="min-w-0" />
          </div>
          <HorizonButton v-if="hasActiveFilters" type="button" size="sm" variant="ghost" @click="clearFilters">Clear Filters</HorizonButton>
        </form>

        <ArchiveDocumentList v-if="entries.length" :entries="entries" />
        <div v-else class="hz-surface-welcome rounded-md border border-dashed border-white/15 p-5 text-sm text-text-secondary">
          {{ hasActiveFilters ? 'No documents match these filters.' : 'No documents are visible in this topic.' }}
        </div>
      </section>
    </div>
  </HorizonContainer>
</template>
