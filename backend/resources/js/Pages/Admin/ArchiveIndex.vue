<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import { Link, router, useForm } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonCheckbox from '@/Components/HorizonCheckbox.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import ArchiveMediaPicker from './Components/ArchiveMediaPicker.vue'

const props = defineProps({
  categories: { type: Array, default: () => [] },
  topics: { type: Array, default: () => [] },
  categoryOptions: { type: Array, default: () => [] },
  rankOptions: { type: Array, default: () => [] },
  previewRankLevel: { type: [Number, null], default: null },
})

const topicDrawerOpen = ref(false)
const editingTopicId = ref(null)
const previewRank = ref(props.previewRankLevel)
const deleteTopicDialog = ref(null)
const topicPendingDelete = ref(null)
const openGroupKeys = ref(new Set())
const contentSearch = ref('')
const publicationFilter = ref('')

const openGroupStorageKey = 'admin.archive.index.open-groups'

const blankTopic = {
  archive_category_id: null,
  title: '',
  slug: '',
  description: '',
  card_image_path: '',
  banner_image_path: '',
  sort_order: 0,
  minimum_rank_level: null,
  is_published: true,
}

const topicForm = useForm({ ...blankTopic })

const categories = computed(() => props.categories ?? [])
const sortedTopics = computed(() => props.topics ?? [])
const categoryOptions = computed(() => props.categoryOptions ?? [])
const categoryPositionLookup = computed(() => {
  return new Map(categoryOptions.value.map((option, index) => [String(option.value), index]))
})
const groupedTopics = computed(() => {
  const groups = new Map()

  for (const category of categories.value) {
    const key = String(category.id)

    groups.set(key, {
      key,
      label: category.name,
      description: category.description,
      topics: [],
      directEntries: category.direct_entries ?? [],
      entriesAdminHref: category.entries_admin_href,
      createEntryAdminHref: category.create_entry_admin_href,
      publicHref: category.public_href,
    })
  }

  for (const topic of sortedTopics.value) {
    const key = String(topic.archive_category_id ?? topic.category_label ?? 'uncategorized')
    const label = topic.category_label || 'Uncategorized'

    if (!groups.has(key)) {
      groups.set(key, {
        key,
        label,
        description: null,
        topics: [],
        directEntries: [],
        entriesAdminHref: null,
        createEntryAdminHref: null,
        publicHref: null,
      })
    }

    const group = groups.get(key)
    group.topics.push(topic)
  }

  return Array.from(groups.values()).sort((left, right) => {
    const leftPosition = categoryPositionLookup.value.get(left.key) ?? Number.MAX_SAFE_INTEGER
    const rightPosition = categoryPositionLookup.value.get(right.key) ?? Number.MAX_SAFE_INTEGER

    if (leftPosition !== rightPosition) {
      return leftPosition - rightPosition
    }

    return left.label.localeCompare(right.label)
  })
})
const previewOptions = computed(() => props.rankOptions.map(option => option.value === null
  ? { ...option, label: 'No rank filter' }
  : option))
const previewLabel = computed(() => previewOptions.value.find(option => option.value === previewRank.value)?.label ?? 'No rank filter')
const publicationOptions = [
  { value: '', label: 'All statuses' },
  { value: 'published', label: 'Published' },
  { value: 'draft', label: 'Draft' },
]
const searchQuery = computed(() => contentSearch.value.trim().toLowerCase())
const hasFilters = computed(() => Boolean(searchQuery.value || publicationFilter.value))
const visibleGroups = computed(() => {
  if (!hasFilters.value) return groupedTopics.value

  return groupedTopics.value.flatMap(group => {
    const categoryMatches = matchesSearch(group.label, group.description)
    const matches = record => (!publicationFilter.value || record.is_published === (publicationFilter.value === 'published'))
      && (categoryMatches || matchesSearch(record.title, record.slug, record.description, record.excerpt))
    const topics = group.topics.filter(matches)
    const directEntries = group.directEntries.filter(matches)

    if (!topics.length && !directEntries.length && !(categoryMatches && !publicationFilter.value)) return []

    return [{ ...group, topics, directEntries }]
  })
})
const draftCount = computed(() => {
  const drafts = records => records.filter(record => !record.is_published).length
  const directEntries = new Map(groupedTopics.value.flatMap(group => group.directEntries.map(entry => [entry.id, entry])))

  return drafts(sortedTopics.value) + drafts([...directEntries.values()])
})
const editingTopic = computed(() => sortedTopics.value.find(topic => topic.id === editingTopicId.value) ?? null)
const isEditingTopic = computed(() => Boolean(editingTopicId.value))
const drawerTitle = computed(() => isEditingTopic.value ? 'Edit Archive Topic' : 'New Archive Topic')
const topicErrors = computed(() => [...new Set(Object.values(topicForm.errors).flat())])

function matchesSearch(...values) {
  return values.some(value => String(value ?? '').toLowerCase().includes(searchQuery.value))
}

function clearFilters() {
  contentSearch.value = ''
  publicationFilter.value = ''
}

onMounted(() => {
  loadOpenGroupKeys()
})

watch(() => props.previewRankLevel, value => {
  previewRank.value = value
})

function changePreviewRank() {
  router.get(route('admin.archive.index'), {
    preview_rank_level: previewRank.value ?? '',
  }, {
    preserveScroll: true,
    preserveState: true,
    replace: true,
  })
}

function loadOpenGroupKeys() {
  if (typeof window === 'undefined') return

  try {
    const raw = window.localStorage.getItem(openGroupStorageKey)

    if (!raw) {
      openGroupKeys.value = new Set()
      return
    }

    const parsed = JSON.parse(raw)
    openGroupKeys.value = new Set(Array.isArray(parsed) ? parsed.map(value => String(value)) : [])
  } catch {
    openGroupKeys.value = new Set()
  }
}

function persistOpenGroupKeys() {
  if (typeof window === 'undefined') return

  window.localStorage.setItem(openGroupStorageKey, JSON.stringify(Array.from(openGroupKeys.value)))
}

function groupIsOpen(groupKey) {
  return hasFilters.value || openGroupKeys.value.has(String(groupKey))
}

function toggleGroup(groupKey) {
  const next = new Set(openGroupKeys.value)
  const normalizedKey = String(groupKey)

  if (next.has(normalizedKey)) {
    next.delete(normalizedKey)
  } else {
    next.add(normalizedKey)
  }

  openGroupKeys.value = next
  persistOpenGroupKeys()
}

function hydrateTopicForm(topic = null) {
  const source = topic ?? blankTopic

  topicForm.archive_category_id = source.archive_category_id ?? null
  topicForm.title = source.title ?? ''
  topicForm.slug = source.slug ?? ''
  topicForm.description = source.description ?? ''
  topicForm.card_image_path = source.card_image_path ?? ''
  topicForm.banner_image_path = source.banner_image_path ?? ''
  topicForm.sort_order = source.sort_order ?? 0
  topicForm.minimum_rank_level = source.minimum_rank_level ?? null
  topicForm.is_published = Boolean(source.is_published ?? true)
  topicForm.clearErrors()
}

function openCreateDrawer(categoryId = null) {
  editingTopicId.value = null
  hydrateTopicForm()
  topicForm.archive_category_id = categoryId
  topicDrawerOpen.value = true
}

function startEdit(topic) {
  editingTopicId.value = topic.id
  hydrateTopicForm(topic)
  topicDrawerOpen.value = true
}

function closeTopicDrawer() {
  topicDrawerOpen.value = false
  editingTopicId.value = null
  topicForm.reset()
  topicForm.clearErrors()
}

function submitTopic() {
  if (isEditingTopic.value && editingTopic.value) {
    topicForm.put(route('admin.archive.topics.update', editingTopic.value.id), {
      preserveScroll: true,
      onSuccess: () => closeTopicDrawer(),
    })
    return
  }

  topicForm.post(route('admin.archive.topics.store'), {
    preserveScroll: true,
    onSuccess: () => closeTopicDrawer(),
  })
}

function askDeleteTopic(topic) {
  topicPendingDelete.value = topic
  deleteTopicDialog.value?.show()
}

function confirmDeleteTopic({ close }) {
  if (!topicPendingDelete.value) return

  router.delete(route('admin.archive.topics.destroy', topicPendingDelete.value.id), {
    preserveScroll: true,
    onFinish: () => {
      topicPendingDelete.value = null
      close()
    },
  })
}
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-5">
      <header class="hz-surface-welcome relative rounded-md border border-white/[0.08] p-4 sm:p-6">
        <div aria-hidden="true" class="pointer-events-none absolute inset-x-5 top-0 h-px bg-linear-to-r from-[color:var(--horizon-sunset-blue)]/60 via-white/10 to-[color:var(--horizon-sunset-magenta)]/60"></div>
        <div class="flex flex-wrap items-end justify-between gap-4">
          <div class="min-w-0">
            <Link :href="route('admin.dashboard')" class="rounded-md text-xs font-bold uppercase tracking-wider text-text-secondary hover:text-horizon-white">Admin Dashboard</Link>
            <h1 class="hz-page-title mt-2 break-words">Archive Management</h1>
            <p class="mt-2 text-sm tabular-nums text-text-secondary">{{ groupedTopics.length }} categories &middot; {{ sortedTopics.length }} topics &middot; {{ draftCount }} {{ draftCount === 1 ? 'draft' : 'drafts' }} in this workspace</p>
          </div>
          <HorizonButton type="button" size="sm" @click="openCreateDrawer()">New Topic</HorizonButton>
        </div>
        <nav aria-label="Archive admin destinations" class="mt-5 flex flex-wrap gap-2 border-t border-white/10 pt-3">
          <Link :href="route('admin.archive.taxonomy.index')" class="hz-btn hz-btn-sm hz-btn-ghost rounded-md">Categories &amp; Tags</Link>
          <Link :href="route('admin.archive.trash.index')" class="hz-btn hz-btn-sm hz-btn-ghost rounded-md">Trash</Link>
          <Link :href="route('admin.archive.audit.index')" class="hz-btn hz-btn-sm hz-btn-ghost rounded-md">Audit Log</Link>
          <Link :href="route('archive.index')" class="hz-btn hz-btn-sm hz-btn-ghost rounded-md">View Archive <span aria-hidden="true">&rarr;</span></Link>
        </nav>
      </header>

      <section aria-labelledby="archive-content-heading" class="space-y-3">
        <div class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.08] p-4">
          <div class="flex flex-wrap justify-between gap-2">
            <h2 id="archive-content-heading" class="hz-title-lg">Archive Content</h2>
            <span class="text-sm tabular-nums text-text-secondary" role="status">{{ visibleGroups.length }} {{ hasFilters ? 'matching ' : '' }}{{ visibleGroups.length === 1 ? 'category' : 'categories' }}</span>
          </div>
          <div class="grid gap-2 lg:grid-cols-[minmax(0,1fr)_10rem_12rem_auto] lg:items-end">
            <HorizonInput v-model="contentSearch" type="search" label="Find Content" aria-label="Find Archive content" placeholder="Category, topic, or direct document..." />
            <HorizonSelect v-model="publicationFilter" label="Publication" :options="publicationOptions" />
            <HorizonSelect v-model="previewRank" label="Rank Preview" :options="previewOptions" @update:model-value="changePreviewRank" />
            <HorizonButton v-if="hasFilters" type="button" variant="ghost" size="sm" @click="clearFilters">Clear Filters</HorizonButton>
          </div>
          <p class="text-xs text-text-secondary">
            {{ previewRank !== null ? `Showing visibility for ${previewLabel}. This does not change access.` : 'Rank preview labels who can see published content without changing access.' }}
            Search covers topics and direct documents; documents inside a topic are managed from that topic.
          </p>
        </div>

        <section v-for="group in visibleGroups" :key="group.key" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div class="min-w-0">
              <h3 class="break-words text-lg font-black text-horizon-white">{{ group.label }}</h3>
              <p class="mt-1 text-xs tabular-nums text-text-secondary">{{ group.topics.length }} {{ group.topics.length === 1 ? 'topic' : 'topics' }} &middot; {{ group.directEntries.length }} direct {{ group.directEntries.length === 1 ? 'document' : 'documents' }}</p>
            </div>
            <HorizonButton
              v-if="!hasFilters"
              type="button"
              size="sm"
              variant="ghost"
              :aria-label="`${groupIsOpen(group.key) ? 'Hide' : 'Show'} contents of ${group.label}`"
              :aria-expanded="groupIsOpen(group.key)"
              :aria-controls="`archive-group-${group.key}`"
              @click="toggleGroup(group.key)"
            >
              {{ groupIsOpen(group.key) ? 'Hide Contents' : 'Show Contents' }}
            </HorizonButton>
          </div>

          <div :id="`archive-group-${group.key}`" :hidden="!groupIsOpen(group.key)" class="mt-4 space-y-4 border-t border-white/10 pt-3">
            <p v-if="group.description" class="break-words text-sm text-text-secondary">{{ group.description }}</p>
            <div v-if="group.entriesAdminHref" class="flex flex-wrap gap-1.5">
              <HorizonButton type="button" size="xs" variant="ghost" @click="openCreateDrawer(Number(group.key))">New Topic Here</HorizonButton>
              <Link :href="group.createEntryAdminHref" class="hz-btn hz-btn-xs hz-btn-ghost rounded-md">New Direct Document</Link>
              <Link :href="group.entriesAdminHref" class="hz-btn hz-btn-xs hz-btn-ghost rounded-md">Manage Direct Documents</Link>
              <Link :href="group.publicHref" class="hz-btn hz-btn-xs hz-btn-ghost rounded-md">View Category</Link>
            </div>

            <section v-if="group.topics.length" class="space-y-1">
              <h4 class="text-xs font-bold uppercase tracking-widest text-text-muted">Topics</h4>
              <ul class="divide-y divide-white/[0.08] rounded-md border border-white/[0.08] bg-white/[0.018] px-3">
                <li v-for="topic in group.topics" :key="topic.id" class="grid gap-2 py-3 lg:grid-cols-[minmax(0,1fr)_auto] lg:items-center">
                  <div class="min-w-0">
                    <Link :href="topic.entries_admin_href" class="break-words font-bold text-horizon-white underline decoration-white/25 underline-offset-4 hover:text-[color:var(--horizon-sunset-blue)]">{{ topic.title }}</Link>
                    <div class="mt-1.5 flex flex-wrap items-center gap-1.5 text-xs text-text-secondary">
                      <HorizonBadge size="xs" :variant="topic.is_published ? 'success' : 'warning'">{{ topic.is_published ? 'Published' : 'Draft' }}</HorizonBadge>
                      <HorizonBadge size="xs" variant="muted">{{ topic.minimum_rank_label }}</HorizonBadge>
                      <HorizonBadge v-if="previewRank !== null" size="xs" :variant="topic.preview_visible ? 'info' : 'muted'">{{ topic.preview_visible ? 'Visible to rank' : 'Hidden from rank' }}</HorizonBadge>
                      <span>{{ topic.entries_count }} {{ topic.entries_count === 1 ? 'document' : 'documents' }}</span>
                    </div>
                  </div>
                  <div class="flex flex-wrap gap-1">
                    <Link v-if="topic.is_published" :href="topic.public_href" class="hz-btn hz-btn-xs hz-btn-ghost rounded-md" :aria-label="`View topic ${topic.title}`">View</Link>
                    <HorizonButton type="button" variant="ghost" size="xs" :aria-label="`Edit topic ${topic.title}`" @click="startEdit(topic)">Edit Topic</HorizonButton>
                    <HorizonButton type="button" variant="ghostDanger" size="xs" :aria-label="`Move topic ${topic.title} to trash`" @click="askDeleteTopic(topic)">Move to Trash</HorizonButton>
                  </div>
                </li>
              </ul>
            </section>

            <section v-if="group.directEntries.length" class="space-y-1">
              <h4 class="text-xs font-bold uppercase tracking-widest text-text-muted">Direct Documents</h4>
              <ul class="divide-y divide-white/[0.08] rounded-md border border-white/[0.08] bg-white/[0.018] px-3">
                <li v-for="entry in group.directEntries" :key="entry.id" class="grid gap-2 py-3 lg:grid-cols-[minmax(0,1fr)_auto] lg:items-center">
                  <div class="min-w-0">
                    <Link :href="entry.edit_admin_href" class="break-words font-bold text-horizon-white underline decoration-white/25 underline-offset-4 hover:text-[color:var(--horizon-sunset-blue)]">{{ entry.title }}</Link>
                    <div class="mt-1.5 flex flex-wrap items-center gap-1.5">
                      <HorizonBadge size="xs" :variant="entry.is_published ? 'success' : 'warning'">{{ entry.is_published ? 'Published' : 'Draft' }}</HorizonBadge>
                      <HorizonBadge size="xs" variant="muted">{{ entry.minimum_rank_label }}</HorizonBadge>
                      <HorizonBadge v-if="previewRank !== null" size="xs" :variant="entry.preview_visible ? 'info' : 'muted'">{{ entry.preview_visible ? 'Visible to rank' : 'Hidden from rank' }}</HorizonBadge>
                    </div>
                  </div>
                  <Link v-if="entry.is_published" :href="entry.public_href" class="hz-btn hz-btn-xs hz-btn-ghost w-fit rounded-md" :aria-label="`View document ${entry.title}`">View</Link>
                </li>
              </ul>
            </section>

            <p v-if="!group.topics.length && !group.directEntries.length" class="text-sm text-text-secondary">
              {{ hasFilters ? 'No matching content in this category.' : 'No topics or direct documents yet.' }}
            </p>
          </div>
        </section>

        <p v-if="!visibleGroups.length" class="hz-surface-welcome rounded-md border border-dashed border-white/15 p-5 text-sm text-text-secondary">
          {{ hasFilters ? 'No categories, topics, or direct documents match these filters.' : 'Create a category in Categories & Tags to start organizing the Archive.' }}
        </p>
      </section>

      <Teleport to="body">
      <HorizonDrawer v-if="topicDrawerOpen" close-label="Close archive topic drawer" @close="closeTopicDrawer">
        <template #header>
          <h2 class="text-xl font-black text-horizon-white">{{ drawerTitle }}</h2>
          <p v-if="editingTopic" class="mt-1 break-words text-sm text-text-secondary">{{ editingTopic.title }}</p>
        </template>

        <form id="archive-topic-form" class="space-y-4" @submit.prevent="submitTopic">
          <section class="space-y-3 rounded-md border border-white/[0.08] p-4">
            <h3 class="text-sm font-black text-horizon-white">Topic Details</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <HorizonInput v-model="topicForm.title" label="Title" aria-label="Topic title" :aria-invalid="Boolean(topicForm.errors.title)" />
              <HorizonSelect v-model="topicForm.archive_category_id" label="Category" :options="categoryOptions" placeholder="Choose a category" />
              <HorizonInput v-model="topicForm.slug" label="Slug" aria-label="Topic slug" placeholder="Generated from title if left blank" />
              <HorizonInput v-model="topicForm.sort_order" label="Sort Order" aria-label="Sort order" type="number" min="0" />
            </div>
            <HorizonInput v-model="topicForm.description" label="Description" aria-label="Topic description" type="textarea" rows="4" />
          </section>

          <section class="space-y-3 rounded-md border border-white/[0.08] p-4">
            <h3 class="text-sm font-black text-horizon-white">Publishing &amp; Visibility</h3>
            <div class="grid gap-3 sm:grid-cols-2 sm:items-end">
              <HorizonSelect v-model="topicForm.minimum_rank_level" label="Minimum Rank" :options="rankOptions" />
              <HorizonCheckbox v-model="topicForm.is_published" variant="toggle" label="Published" />
            </div>
            <p class="text-xs text-text-secondary">Turn off Published to keep this topic as a draft.</p>
          </section>

          <section class="space-y-3 rounded-md border border-white/[0.08] p-4">
            <h3 class="text-sm font-black text-horizon-white">Topic Artwork</h3>
            <div class="grid gap-4 xl:grid-cols-2">
              <ArchiveMediaPicker v-model="topicForm.card_image_path" label="Topic Card Image" />
              <ArchiveMediaPicker v-model="topicForm.banner_image_path" label="Topic Banner Image" />
            </div>
          </section>
        </form>

        <template #footer>
          <ul v-if="topicErrors.length" role="alert" class="mb-3 max-h-28 space-y-1 overflow-y-auto rounded-md border border-red-300/25 bg-red-300/10 p-3 text-sm text-red-100">
            <li v-for="error in topicErrors" :key="error">{{ error }}</li>
          </ul>
          <div class="flex flex-wrap justify-end gap-2">
            <HorizonButton type="button" variant="ghost" @click="closeTopicDrawer">Cancel</HorizonButton>
            <HorizonButton type="submit" form="archive-topic-form" :disabled="topicForm.processing">
              {{ topicForm.processing ? 'Saving...' : isEditingTopic ? 'Save Topic' : 'Create Topic' }}
            </HorizonButton>
          </div>
        </template>
      </HorizonDrawer>

      <HorizonConfirmDialog
        ref="deleteTopicDialog"
        title="Move Archive Topic to Trash"
        confirm-label="Move to Trash"
        cancel-label="Cancel"
        variant="danger"
        :close-on-confirm="false"
        :message="`Move '${topicPendingDelete?.title ?? ''}' and its documents to Trash?`"
        @confirm="confirmDeleteTopic"
      />
      </Teleport>
    </div>
  </HorizonContainer>
</template>
