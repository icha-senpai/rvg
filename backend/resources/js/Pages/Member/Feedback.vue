<script setup>
import { computed, ref } from 'vue'
import { Head, Link, router, useForm, usePage } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import operationRallyPoints from '@/operationRallyPoints.json'

const props = defineProps({
  submissions: { type: Object, required: true },
  reviewKinds: { type: Array, required: true },
  statuses: { type: Array, required: true },
  filters: { type: Object, required: true },
  feedbackUrl: { type: String, required: true },
})

const formTypes = {
  bug_report: {
    label: 'Bug Report',
    description: 'Keep passwords and other secrets out of your report.',
    prompt: 'What happened?',
  },
  operation_idea: {
    label: 'Operation Idea',
    description: 'Add a title, a briefing, and where the group should meet. A reviewer can fill in the rest.',
    prompt: 'Briefing',
    placeholder: 'What should the group do, and what would make it a success?',
  },
  website_idea: {
    label: 'Website Idea',
    description: 'Suggest a new feature or an improvement. Only you, Directors, and Tech Directors can read or reply.',
    prompt: 'What should change?',
    placeholder: 'Describe what you’d like to be able to do on Horizon.',
  },
}
const progressStatuses = ['planned', 'resolved', 'implemented']
const page = usePage()
const formatStatus = value => value.replaceAll('_', ' ')
const isInbox = computed(() => props.filters.view === 'inbox')
const kinds = computed(() => [
  { value: '', label: 'All types' },
  ...(isInbox.value ? props.reviewKinds : Object.keys(formTypes)).map(value => ({ value, label: formTypes[value].label })),
])
const statusOptions = computed(() => [{ value: '', label: 'All statuses' }, ...props.statuses.map(value => ({
  value, label: formatStatus(value).replace(/^./, first => first.toUpperCase()),
}))])

function filter(changes) {
  router.get(props.feedbackUrl, { ...props.filters, ...changes }, { preserveScroll: true, preserveState: true })
}

const editorOpen = ref(false)
const rallyPointOptions = operationRallyPoints.map(location => ({ label: location, value: location }))
const form = useForm({
  kind: '', title: '', body: '', steps: '', expected: '', page: '', benefit: '',
  gameplay_type: '', start_location: '', operation_location: '', roles: [],
})
let roleKey = 0
function openEditor(kind) {
  form.reset()
  form.clearErrors()
  form.kind = kind
  editorOpen.value = true
}

function addRole() {
  form.roles.push({ key: ++roleKey, role_display_name: '', capacity: 1 })
}

function submit() {
  if (form.processing) return

  form.transform(({ roles, ...data }) => ({
    ...data,
    roles: roles.map(({ role_display_name, capacity }) => ({ role_display_name, capacity })),
  })).post(props.feedbackUrl)
}
</script>

<template>
  <Head title="Feedback" />
  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8">
    <div class="mx-auto max-w-6xl space-y-4">
      <header class="hz-surface-welcome flex flex-wrap items-center justify-between gap-x-6 gap-y-3 rounded-md border border-white/[0.08] px-4 py-3 sm:px-6 sm:py-4">
        <h1 class="hz-page-title">Feedback</h1>
        <div role="group" aria-label="Submit feedback" class="flex flex-wrap gap-2">
          <HorizonButton size="sm" variant="primary" @click="openEditor('bug_report')">Report a Bug</HorizonButton>
          <HorizonButton size="sm" variant="primary" @click="openEditor('operation_idea')">Suggest an Operation</HorizonButton>
          <HorizonButton size="sm" variant="primary" @click="openEditor('website_idea')">Suggest a Website Idea</HorizonButton>
        </div>
      </header>

      <section class="hz-surface-welcome space-y-4 rounded-md border border-white/[0.08] p-4 sm:p-6" aria-label="Submissions">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <h2 class="hz-title-lg">{{ isInbox ? 'Review Inbox' : 'My Submissions' }}</h2>
          <nav v-if="reviewKinds.length" aria-label="Feedback views" class="flex flex-wrap gap-2">
            <HorizonButton variant="ghost" size="sm" :aria-pressed="!isInbox" @click="filter({ view: 'mine', kind: '', status: '' })">
              My Submissions
              <span v-if="page.props.unreadFeedback?.mine" class="ml-1 inline-block size-2 rounded-md bg-red-500"><span class="sr-only">Unread replies</span></span>
            </HorizonButton>
            <HorizonButton variant="ghost" size="sm" :aria-pressed="isInbox" @click="filter({ view: 'inbox', kind: '', status: '' })">
              Review Inbox
              <span v-if="page.props.unreadFeedback?.inbox" class="ml-1 inline-block size-2 rounded-md bg-red-500"><span class="sr-only">Unread replies</span></span>
            </HorizonButton>
          </nav>
        </div>
        <div class="grid gap-3 sm:grid-cols-2">
          <HorizonSelect aria-label="Feedback type" size="sm" :options="kinds" :model-value="filters.kind" @update:model-value="filter({ kind: $event })" />
          <HorizonSelect aria-label="Feedback status" size="sm" :options="statusOptions" :model-value="filters.status" @update:model-value="filter({ status: $event })" />
        </div>
        <ul v-if="submissions.data.length" class="divide-y divide-white/[0.08]">
          <li v-for="item in submissions.data" :key="item.id">
            <Link :href="item.url" class="flex flex-wrap items-center justify-between gap-2 rounded-md px-2 py-3 hover:bg-white/[0.05]">
              <span class="min-w-0">
                <span class="block text-xs font-bold uppercase tracking-wider text-text-secondary">{{ formTypes[item.kind].label }}</span>
                <span class="mt-1 block wrap-anywhere font-bold text-horizon-white">
                  {{ item.title }}
                  <span v-if="item.has_unread_replies" class="ml-1 inline-block size-2 rounded-md bg-red-500"><span class="sr-only">Unread replies</span></span>
                </span>
                <span class="block text-xs text-text-secondary">{{ isInbox ? `${item.author} · ` : '' }}{{ item.replies_count }} {{ item.replies_count === 1 ? 'reply' : 'replies' }}</span>
              </span>
              <HorizonBadge :variant="progressStatuses.includes(item.status) ? 'success' : 'muted'" class="capitalize">{{ formatStatus(item.status) }}</HorizonBadge>
            </Link>
          </li>
        </ul>
        <p v-else class="rounded-md border border-dashed border-white/10 p-4 text-sm text-text-secondary">No submissions match this view.</p>
        <nav v-if="submissions.last_page > 1" aria-label="Submission pages" class="flex items-center justify-between gap-2 text-xs text-text-secondary">
          <Link v-if="submissions.prev_page_url" :href="submissions.prev_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Previous</Link>
          <span>Page {{ submissions.current_page }} of {{ submissions.last_page }}</span>
          <Link v-if="submissions.next_page_url" :href="submissions.next_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Next</Link>
        </nav>
      </section>
    </div>
  </HorizonContainer>

  <HorizonDrawer v-if="editorOpen" close-label="Close feedback form" @close="editorOpen = false">
    <template #header>
      <h2 class="hz-title-lg">{{ formTypes[form.kind].label }}</h2>
      <p class="mt-1 text-sm text-text-secondary">{{ formTypes[form.kind].description }}</p>
    </template>
    <form id="feedback-form" class="space-y-4" @submit.prevent="submit">
      <HorizonInput v-model="form.title" label="Title (required)" aria-label="Title" aria-required="true" maxlength="255" />
      <HorizonInput v-model="form.body" type="textarea" :label="`${formTypes[form.kind].prompt} (required)`" :aria-label="formTypes[form.kind].prompt" aria-required="true" :placeholder="formTypes[form.kind].placeholder" maxlength="5000" />
      <template v-if="form.kind === 'bug_report'">
        <HorizonInput v-model="form.steps" type="textarea" label="Steps to reproduce" aria-label="Steps to reproduce" maxlength="5000" />
        <HorizonInput v-model="form.expected" label="What did you expect?" aria-label="What did you expect?" maxlength="2000" />
        <HorizonInput v-model="form.page" label="Page or URL (optional)" aria-label="Page or URL" maxlength="2048" />
      </template>
      <template v-else-if="form.kind === 'website_idea'">
        <HorizonInput v-model="form.benefit" type="textarea" label="Why would it help? (optional)" aria-label="Why would it help?" placeholder="What’s difficult today, or who would use it?" maxlength="2000" />
        <HorizonInput v-model="form.page" label="Related page or URL (optional)" aria-label="Related page or URL" placeholder="e.g. Member Directory" maxlength="2048" />
      </template>
      <template v-else-if="form.kind === 'operation_idea'">
        <HorizonInput v-model="form.gameplay_type" label="Gameplay type (optional)" aria-label="Gameplay type" placeholder="Escort, mining, logistics..." maxlength="255" />
        <section class="hz-surface-soft space-y-4 rounded-md p-4" aria-label="Suggested locations">
          <div class="space-y-2">
            <HorizonSelect
              v-model="form.start_location"
              label="Rally point (required)"
              placeholder="Choose where everyone meets"
              :options="rallyPointOptions"
              searchable
              search-placeholder="Search stations, cities, or systems..."
              @update:model-value="form.clearErrors('start_location')"
            />
            <p v-if="form.errors.start_location" role="alert" class="text-sm text-red-300">{{ form.errors.start_location }}</p>
          </div>
          <div class="space-y-1">
            <HorizonInput v-model="form.operation_location" label="Operation area or route (optional)" aria-label="Operation area or route" placeholder="e.g. Everus Harbor to Lorville" maxlength="2000" />
            <p class="text-xs text-text-secondary">Leave this blank if it’s the same as the rally point or you haven’t decided.</p>
          </div>
        </section>
        <section class="hz-surface-soft space-y-3 rounded-md p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h3 class="font-bold text-horizon-white">Suggested Roles <span class="text-xs font-normal text-text-secondary">(optional)</span></h3>
            <HorizonButton type="button" size="sm" variant="ghost" :disabled="form.roles.length >= 20" @click="addRole">Add Role</HorizonButton>
          </div>
          <div v-for="(role, index) in form.roles" :key="role.key" class="grid gap-3 sm:grid-cols-[minmax(0,1fr)_6rem_auto] sm:items-end">
            <HorizonInput v-model="role.role_display_name" label="Role name" :aria-label="`Role ${index + 1} name`" maxlength="255" />
            <HorizonInput v-model="role.capacity" type="number" label="Slots" :aria-label="`Role ${index + 1} slots`" min="1" max="1000" />
            <HorizonButton type="button" size="sm" variant="ghost" :aria-label="`Remove role ${index + 1}`" @click="form.roles.splice(index, 1)">Remove</HorizonButton>
          </div>
        </section>
      </template>
    </form>
    <template #footer>
      <ul v-if="Object.keys(form.errors).some(field => field !== 'start_location')" role="alert" class="mb-3 space-y-1 text-sm text-red-300">
        <template v-for="(error, field) in form.errors" :key="field">
          <li v-if="field !== 'start_location'">{{ error }}</li>
        </template>
      </ul>
      <HorizonButton type="submit" form="feedback-form" :disabled="form.processing">Submit {{ formTypes[form.kind].label }}</HorizonButton>
    </template>
  </HorizonDrawer>
</template>
