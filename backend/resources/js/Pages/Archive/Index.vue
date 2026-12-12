<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import { Link, router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import ArchiveDocumentList from './Components/ArchiveDocumentList.vue'

const props = defineProps({
  categories: { type: Array, default: () => [] },
  entries: { type: Array, default: () => [] },
  filters: { type: Object, default: () => ({}) },
})

const search = ref(props.filters?.search ?? '')
const sort = ref(props.filters?.sort ?? 'recent')
const openCategoryKeys = ref(new Set())
let searchDebounceId = null

const openCategoryStorageKey = 'archive.index.open-categories'

const hasSearch = computed(() => String(props.filters?.search ?? '').trim().length > 0)
const categoryGroups = computed(() => props.categories ?? [])
const topicCount = computed(() => categoryGroups.value.reduce((count, category) => count + Number(category.visible_topics_count ?? category.topics?.length ?? 0), 0))
const categoryCount = computed(() => categoryGroups.value.length)
const resultCount = computed(() => props.entries.length)

const sortOptions = [
  { value: 'recent', label: 'Recently updated' },
  { value: 'title', label: 'Title A-Z' },
  { value: 'oldest', label: 'Oldest updated' },
]

onMounted(() => {
  loadOpenCategoryKeys()
})

function currentQuery(overrides = {}) {
  const next = {
    search: search.value,
    sort: sort.value,
    ...overrides,
  }

  const query = {}
  const trimmed = String(next.search ?? '').trim()

  if (trimmed) query.search = trimmed
  if (next.sort && next.sort !== 'recent') query.sort = next.sort

  return query
}

function loadOpenCategoryKeys() {
  if (typeof window === 'undefined') return

  try {
    const raw = window.localStorage.getItem(openCategoryStorageKey)

    if (!raw) {
      openCategoryKeys.value = new Set()
      return
    }

    const parsed = JSON.parse(raw)
    openCategoryKeys.value = new Set(Array.isArray(parsed) ? parsed.map(value => String(value)) : [])
  } catch {
    openCategoryKeys.value = new Set()
  }
}

function persistOpenCategoryKeys() {
  if (typeof window === 'undefined') return

  window.localStorage.setItem(openCategoryStorageKey, JSON.stringify(Array.from(openCategoryKeys.value)))
}

function categoryIsOpen(categoryId) {
  return openCategoryKeys.value.has(String(categoryId))
}

function toggleCategory(categoryId) {
  const next = new Set(openCategoryKeys.value)
  const normalizedId = String(categoryId)

  if (next.has(normalizedId)) {
    next.delete(normalizedId)
  } else {
    next.add(normalizedId)
  }

  openCategoryKeys.value = next
  persistOpenCategoryKeys()
}

function runSearch(value = search.value) {
  search.value = value

  router.visit(route('archive.index'), {
    data: currentQuery({ search: value }),
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['categories', 'entries', 'filters'],
  })
}

function applySearch() {
  if (searchDebounceId) {
    clearTimeout(searchDebounceId)
    searchDebounceId = null
  }

  runSearch(search.value)
}

function applySort() {
  router.visit(route('archive.index'), {
    data: currentQuery(),
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['categories', 'entries', 'filters'],
  })
}

function clearSearch() {
  if (searchDebounceId) {
    clearTimeout(searchDebounceId)
    searchDebounceId = null
  }

  search.value = ''
  sort.value = 'recent'
  router.visit(route('archive.index'), {
    data: {},
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['categories', 'entries', 'filters'],
  })
}

watch(search, value => {
  if (searchDebounceId) clearTimeout(searchDebounceId)
  searchDebounceId = setTimeout(() => runSearch(value), 250)
})
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-8">
      <section class="hz-surface-welcome relative rounded-md border border-white/[0.055] p-4 sm:p-6 md:p-8">
        <div class="pointer-events-none absolute inset-0 overflow-hidden rounded-md opacity-40">
          <div class="absolute left-8 top-0 h-px w-48 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute bottom-0 right-10 h-px w-64 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div class="relative space-y-5">
          <div class="flex flex-wrap items-end justify-between gap-2">
            <h1 class="hz-page-title">Horizon Archive</h1>
            <p class="text-sm tabular-nums text-text-secondary">{{ categoryCount }} categories &middot; {{ topicCount }} topics</p>
          </div>

          <form role="search" aria-label="Search the Archive" class="border-t border-white/[0.08] pt-4" @submit.prevent="applySearch">
            <div class="flex flex-col gap-2 sm:flex-row sm:items-center">
              <HorizonInput v-model="search" type="search" aria-label="Search archive documents" placeholder="Search archive documents..." class="sm:min-w-0 sm:flex-1" />
              <HorizonSelect v-if="hasSearch" v-model="sort" :options="sortOptions" placeholder="Sort" :aria-label="`Sort search results: ${sortOptions.find(option => option.value === sort)?.label ?? 'Recently updated'}`" @update:model-value="applySort" class="sm:w-44" />
              <div class="flex gap-2">
                <HorizonButton type="submit" size="sm">Search</HorizonButton>
                <HorizonButton v-if="hasSearch" type="button" variant="ghost" size="sm" @click="clearSearch">Clear</HorizonButton>
              </div>
            </div>
          </form>
        </div>
      </section>

      <section v-if="hasSearch" class="space-y-4">
        <div class="flex items-center justify-between gap-4">
          <div>
            <h2 class="text-2xl font-black text-horizon-white">Search Results</h2>
            <p class="mt-1 text-sm text-text-secondary" role="status">{{ resultCount }} {{ resultCount === 1 ? 'document matches' : 'documents match' }} <span class="break-all font-semibold text-horizon-white">&ldquo;{{ filters.search }}&rdquo;</span></p>
          </div>
        </div>

        <ArchiveDocumentList v-if="entries.length" :entries="entries" show-location />
        <div v-else class="hz-surface-welcome rounded-md border border-dashed border-white/15 p-5 text-sm text-text-secondary">Try a shorter phrase, a topic name, or a tag.</div>
      </section>

      <section class="space-y-4">
        <h2 class="text-2xl font-black text-horizon-white">Browse Categories</h2>

        <div v-if="categoryGroups.length" class="space-y-6">
          <section v-for="group in categoryGroups" :key="group.id" class="hz-surface-welcome rounded-md border border-white/[0.055] p-5 md:p-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
              <div class="min-w-0">
                <h3 class="break-words text-xl font-black text-horizon-white">
                  <Link :href="group.href" class="rounded-md underline decoration-white/25 underline-offset-4 hover:text-[color:var(--horizon-sunset-blue)]">
                    {{ group.name }}
                  </Link>
                </h3>
                <p v-if="group.description" class="mt-2 max-w-3xl text-sm leading-6 text-text-secondary">{{ group.description }}</p>
                <div class="mt-3 flex flex-wrap gap-2">
                  <HorizonBadge variant="muted">{{ group.visible_topics_count }} topic{{ group.visible_topics_count === 1 ? '' : 's' }}</HorizonBadge>
                  <HorizonBadge variant="muted">{{ group.visible_direct_entries_count }} document{{ group.visible_direct_entries_count === 1 ? '' : 's' }}</HorizonBadge>
                </div>
              </div>

              <HorizonButton
                type="button"
                variant="ghost"
                size="sm"
                :aria-expanded="categoryIsOpen(group.id)"
                :aria-controls="`archive-category-preview-${group.id}`"
                :aria-label="`${categoryIsOpen(group.id) ? 'Hide preview of' : 'Preview contents of'} ${group.name}`"
                @click="toggleCategory(group.id)"
              >
                {{ categoryIsOpen(group.id) ? 'Hide Preview' : 'Preview Contents' }}
              </HorizonButton>
            </div>

            <div :id="`archive-category-preview-${group.id}`" :hidden="!categoryIsOpen(group.id)" class="mt-4 border-t border-white/[0.08] pt-4">
              <div v-if="group.direct_entries?.length" class="mt-5 space-y-3">
                <div class="text-xs font-bold uppercase tracking-[0.2em] text-text-muted">Documents</div>
                <ArchiveDocumentList :entries="group.direct_entries" />
              </div>

              <div v-if="group.topics?.length" class="space-y-2" :class="group.direct_entries?.length ? 'mt-4' : ''">
                <div class="text-xs font-bold uppercase tracking-[0.2em] text-text-muted">Topics</div>
                <ul class="divide-y divide-white/[0.08]">
                  <li v-for="topic in group.topics" :key="topic.id">
                    <Link :href="topic.href" class="group flex min-w-0 flex-wrap items-center justify-between gap-2 rounded-md px-2 py-2 text-sm font-semibold hover:bg-white/[0.042]">
                      <span class="min-w-0 break-words text-horizon-white group-hover:text-[color:var(--horizon-sunset-blue)]">{{ topic.title }}</span>
                      <span class="text-xs text-text-muted">{{ topic.visible_entries_count }} {{ topic.visible_entries_count === 1 ? 'document' : 'documents' }} <span aria-hidden="true">&rarr;</span></span>
                    </Link>
                  </li>
                </ul>
              </div>

              <div v-if="!group.topics?.length && !group.direct_entries?.length" class="hz-surface-welcome mt-5 rounded-2xl border border-white/[0.055] p-6 text-sm text-text-secondary">
                No visible archive content is currently available in this category.
              </div>
            </div>
          </section>
        </div>

        <div v-else class="hz-surface-welcome rounded-2xl border border-white/[0.055] p-6 text-sm text-text-secondary">No archive categories are currently visible to your rank.</div>
      </section>
    </div>
  </HorizonContainer>
</template>
