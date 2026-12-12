<script setup>
import { computed, defineAsyncComponent, onUnmounted, ref, watch } from 'vue'
import { router, usePage } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import { Ziggy } from '../../ziggy'

import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import OperationDrawer from '@/Pages/Operations/Components/OperationDrawer.vue'
import OperationModal from '@/Pages/Operations/Components/OperationModal.vue'
import { canCreateOperation as userCanCreateOperation, isDirectorLike as userIsDirectorLike } from '@/auth'

const AfterActionReportSection = defineAsyncComponent(() => import('@/Components/AfterActionReportSection.vue'))
const OperationSettlementSection = defineAsyncComponent(() => import('@/Components/OperationSettlementSection.vue'))
const MissionEditorForm = defineAsyncComponent(() => import('@/Pages/Operations/Components/MissionEditorForm.vue'))
const MissionShowPanel = defineAsyncComponent(() => import('@/Pages/Operations/Components/MissionShowPanel.vue'))

const page = usePage()

const props = defineProps({
  operations: {
    type: [Array, Object],
    required: true,
  },
  afterActionOperations: {
    type: Array,
    default: null,
  },
  operationSettlementLootOptions: {
    type: Object,
    default: null,
  },
  verifiedMembers: {
    type: Array,
    default: () => [],
  },
  filters: {
    type: Object,
    default: () => ({}),
  },
})

const todayLabel = computed(() => {
  return new Date().toLocaleDateString(undefined, {
    weekday: 'long',
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  })
})

const filteredAfterActionOperations = computed(() => {
  const searchTerm = search.value.toLowerCase().trim()
  const operationId = searchTerm.match(/^#?(\d+)$/)?.[1]

  return (props.afterActionOperations ?? [])
    .filter(operation => !searchTerm
      || (operationId && Number(operation.id) === Number(operationId))
      || (operation?.title ?? '').toLowerCase().includes(searchTerm)
      || (operation?.description ?? '').toLowerCase().includes(searchTerm)
      || (operation?.squadron?.name ?? '').toLowerCase().includes(searchTerm)
      || (operation?.creator?.rsi_handle ?? '').toLowerCase().includes(searchTerm))
    .map(operation => {
      const reportMissing = !String(operation.after_action_report ?? '').trim()
      const settlement = operation.operation_settlement
      const settlementOpen = settlement?.is_available && !settlement.is_finalized

      return {
        operation,
        reportMissing,
        settlementLabel: !settlement?.is_available
          ? 'Settlement unavailable'
          : settlement.is_finalized ? 'Settlement finalized' : 'Settlement open',
        settlementVariant: settlementOpen ? 'warning' : settlement?.is_finalized ? 'success' : 'muted',
        needsAttention: reportMissing || settlementOpen,
      }
    })
    .sort((left, right) => Number(right.needsAttention) - Number(left.needsAttention))
})

const afterActionAttentionCount = computed(() => filteredAfterActionOperations.value.filter(row => row.needsAttention).length)
const onlyNeedsAttention = ref(false)
const visibleAfterActionRows = computed(() => onlyNeedsAttention.value
  ? filteredAfterActionOperations.value.filter(row => row.needsAttention)
  : filteredAfterActionOperations.value)

const createDrawerOpen = ref(false)
const createEditorSquadronId = ref(null)
const editorPrefillTemplateId = ref(null)
const templateToolsOpen = ref(false)

const templates = computed(() => page.props?.operationTemplates ?? [])
const activeOperation = computed(() => page.props?.activeOperation ?? null)
const editingOperation = computed(() => page.props?.editingOperation ?? null)
const drawerOpen = computed(() => createDrawerOpen.value || editingOperation.value !== null)
const editingMission = computed(() => editingOperation.value?.mission ?? null)
const editorSquadronId = computed(() =>
  editingOperation.value?.squadronId ?? createEditorSquadronId.value
)

const createTemplateId = ref('')
const transitionProcessingIds = ref(new Set())
const activeDashboardSection = ref('board')
const afterActionLoading = ref(false)
let refreshAfterAction = false
const openAfterActionOperationId = ref(null)
const attendanceDraftMembersByOperationId = ref({})

const startConfirmDialog = ref(null)
const pendingStartOperation = ref(null)

const completeConfirmDialog = ref(null)
const pendingCompleteOperation = ref(null)
const pendingCompleteOutcome = ref(null)

const cancelConfirmDialog = ref(null)
const pendingCancelOperation = ref(null)

const completionOutcomeByOpId = ref({})

const completionOutcomeOptions = [
  { label: 'Success', value: 'success' },
  { label: 'Failed', value: 'failed' },
]

const startConfirmMessage = computed(() => {
  const op = pendingStartOperation.value

  if (!op) {
    return 'You are about to start this operation.'
  }

  return `You are about to mark "${op.title}" as In Progress.`
})

const completeConfirmMessage = computed(() => {
  const op = pendingCompleteOperation.value

  if (!op) {
    return 'You are about to complete this operation.'
  }

  return `Mark "${op.title}" as completed?`
})

function isTransitionProcessing(operationId) {
  return transitionProcessingIds.value.has(Number(operationId))
}

function setTransitionProcessing(operationId, value) {
  const id = Number(operationId)
  const next = new Set(transitionProcessingIds.value)

  if (value) {
    next.add(id)
  } else {
    next.delete(id)
  }

  transitionProcessingIds.value = next
}

const templateOptions = computed(() => {
  return (templates.value ?? []).map(template => {
    const scopeLabel = template.scope === 'personal'
      ? 'Personal'
      : template.scope === 'squadron'
        ? 'Squadron'
        : 'Global'

    return {
      label: `${scopeLabel}: ${template.name}`,
      value: template.id,
    }
  })
})

function handleTemplateSaved(template) {
  const newId = template?.id

  if (newId) {
    createTemplateId.value = newId
  }
}

function handleTemplateUpdated(template) {
  const id = template?.id

  if (id) {
    createTemplateId.value = id
  }
}

function handleTemplateDeleted(payload) {
  const deletedId = payload?.id

  if (deletedId && Number(createTemplateId.value) === Number(deletedId)) {
    createTemplateId.value = ''
  }
}

const modalHeaderOperation = computed(() => {
  return activeOperation.value?.operation ?? null
})

function operationTitlePrefix(kind) {
  switch (kind) {
    case 'squadron_training': return 'Squadron Training'
    case 'wing_training': return 'Wing Training'
    default: return ''
  }
}

function operationKindLabel(kind) {
  switch (kind) {
    case 'operation': return 'Operation'
    case 'squadron_training': return 'Squadron Training'
    case 'wing_training': return 'Wing Training'
    case 'roleplay': return 'Roleplay'
    case 'meeting': return 'Meeting'
    case 'event': return 'Event'
    default: return 'Operation'
  }
}

function operationDisplayTitle(op) {
  const title = op?.title ?? ''
  const prefix = operationTitlePrefix(op?.operation_type ?? op?.operation_kind)

  return prefix ? `${prefix}: ${title}` : title
}

const operationsPaginator = computed(() => {
  return Array.isArray(props.operations) ? null : props.operations
})

const operationsList = computed(() => {
  if (Array.isArray(props.operations)) {
    return props.operations ?? []
  }

  return props.operations?.data ?? []
})

function getCurrentQueryParams() {
  const url = new URL(window.location.href)
  const out = {}

  for (const [key, value] of url.searchParams.entries()) {
    out[key] = value
  }

  return out
}

function refreshOperations({ resetPage = false } = {}) {
  const query = {
    ...getCurrentQueryParams(),
    status: statusFilter.value,
    search: search.value,
  }

  if (resetPage) {
    delete query.page
  }

  if (!query.search) delete query.search
  if (!query.status) delete query.status

  const loadAfterAction = activeDashboardSection.value === 'aar'
    && (refreshAfterAction || props.afterActionOperations === null)
  const only = ['operations']
  if (loadAfterAction) {
    only.push('afterActionOperations')
    if (props.operationSettlementLootOptions === null) {
      only.push('operationSettlementLootOptions', 'verifiedMembers')
    }
  }

  router.get(route('operations.index', {}, Ziggy), query, {
    only,
    preserveScroll: true,
    preserveState: true,
    onStart: () => { afterActionLoading.value = loadAfterAction },
    onSuccess: () => {
      if (loadAfterAction) refreshAfterAction = false
    },
    onFinish: () => { afterActionLoading.value = false },
  })
}

function goToUrl(url) {
  if (!url) return

  router.get(url, {}, {
    only: ['operations', 'activeOperation', 'editingOperation'],
    preserveScroll: true,
    preserveState: true,
  })
}

function visitDashboard(query, only = ['operations', 'activeOperation', 'editingOperation']) {
  router.get(route('operations.index', {}, Ziggy), query, {
    only,
    preserveScroll: true,
    preserveState: true,
  })
}

function openCreateDrawer() {
  createDrawerOpen.value = true
  createEditorSquadronId.value = null
  editorPrefillTemplateId.value = null
  templateToolsOpen.value = false

  const query = {
    ...getCurrentQueryParams(),
  }

  delete query.edit

  visitDashboard(query, ['editingOperation'])
}

function openCreateDrawerFromTemplate() {
  const id = createTemplateId.value
  if (!id) return

  const template = (templates.value ?? []).find(item => Number(item?.id) === Number(id))

  createDrawerOpen.value = true
  createEditorSquadronId.value = template?.squadron_id ?? null
  editorPrefillTemplateId.value = id
  templateToolsOpen.value = true

  const query = {
    ...getCurrentQueryParams(),
  }

  delete query.edit

  visitDashboard(query, ['editingOperation'])
}

function openEditDrawer(op) {
  createDrawerOpen.value = false
  createEditorSquadronId.value = null
  editorPrefillTemplateId.value = null
  templateToolsOpen.value = false

  const query = {
    ...getCurrentQueryParams(),
    edit: op.id,
  }

  delete query.operation

  visitDashboard(query, ['editingOperation'])
}

function closeDrawer() {
  createDrawerOpen.value = false
  createEditorSquadronId.value = null
  editorPrefillTemplateId.value = null

  if (!editingOperation.value) return

  const query = {
    ...getCurrentQueryParams(),
  }

  delete query.edit

  visitDashboard(query, ['editingOperation'])
}

function toggleTemplateTools() {
  templateToolsOpen.value = !templateToolsOpen.value
}

function handleDrawerSaved(payload) {
  const operationId = payload?.id
  if (!operationId) return

  createDrawerOpen.value = false
  createEditorSquadronId.value = null
  editorPrefillTemplateId.value = null

  const query = {
    ...getCurrentQueryParams(),
    operation: operationId,
  }

  delete query.edit

  visitDashboard(query)
}

function handleDrawerDeleted() {
  createDrawerOpen.value = false
  createEditorSquadronId.value = null
  editorPrefillTemplateId.value = null

  const query = {
    ...getCurrentQueryParams(),
  }

  delete query.edit

  visitDashboard(query)
}

function openViewModal(op) {
  const query = {
    ...getCurrentQueryParams(),
    operation: op.id,
  }

  delete query.edit

  visitDashboard(query, ['activeOperation'])
}

function closeViewModal() {
  const query = {
    ...getCurrentQueryParams(),
  }

  delete query.operation

  visitDashboard(query, ['activeOperation'])
}

/* ----------------------------------------
   User + permissions
---------------------------------------- */

const user = computed(() => page.props.auth?.user ?? null)

const isDirectorLike = computed(() => {
  return userIsDirectorLike(user.value)
})

const canCreateOperation = computed(() => {
  return userCanCreateOperation(user.value)
})

function canManageOperation(op) {
  if (isDirectorLike.value) return true

  const squadronId = op?.squadron?.id

  if (!squadronId) {
    const creatorId = op?.creator?.id ?? op?.created_by ?? null

    return !!creatorId && Number(creatorId) === Number(user.value?.id)
  }

  const squadronLeaderId = op?.squadron?.leader?.id

  if (squadronLeaderId && squadronLeaderId === user.value?.id) {
    return true
  }

  const membership = user.value?.squadrons?.find(squadron => Number(squadron?.id) === Number(squadronId))
  if (!membership) return false

  const membershipStatus = membership.pivot?.membership_status
  if (membershipStatus && membershipStatus !== 'active') return false

  const role = membership.pivot?.role

  return role === 'leader' || role === 'lieutenant'
}

function ownershipLabel(op) {
  if (!op?.squadron?.id) {
    return 'Global Op'
  }

  return op?.squadron?.name
    ? `${op.squadron.name} Squadron Op`
    : 'Squadron Op'
}

function creatorName(op) {
  return op?.creator?.rsi_handle
    ?? op?.creator?.discord_name
    ?? op?.creator?.display_name
    ?? op?.creator?.name
    ?? 'TBD'
}

/* ----------------------------------------
   Lifecycle actions
---------------------------------------- */

function askStartOperation(op) {
  pendingStartOperation.value = op
  startConfirmDialog.value?.show()
}

function confirmStartOperation({ close, finish }) {
  const op = pendingStartOperation.value

  if (!op?.id) {
    finish()
    return
  }

  setTransitionProcessing(op.id, true)

  router.post(route('operations.start', op.id, Ziggy), {}, {
    preserveScroll: true,
    preserveState: true,
    only: ['operations', 'activeOperation'],

    onSuccess: () => {
      close()
      pendingStartOperation.value = null
    },

    onError: () => {
      window.hzNotifyError({ message: 'Failed to start operation.' })
      finish()
    },

    onFinish: () => {
      setTransitionProcessing(op.id, false)
    },
  })
}

function askCompleteOperation(op, outcome) {
  if (!op?.id) return
  if (isTransitionProcessing(op.id)) return
  if (!outcome) return

  pendingCompleteOperation.value = op
  pendingCompleteOutcome.value = outcome
  completeConfirmDialog.value?.show()
}

function confirmCompleteOperation({ close, finish }) {
  const op = pendingCompleteOperation.value
  const outcome = pendingCompleteOutcome.value

  if (!op?.id || !outcome) {
    finish()
    return
  }

  setTransitionProcessing(op.id, true)

  router.post(route('operations.complete', op.id, Ziggy), {
    outcome,
  }, {
    preserveScroll: true,
    preserveState: true,
    only: ['operations', 'activeOperation'],

    onSuccess: () => {
      close()
      pendingCompleteOperation.value = null
      pendingCompleteOutcome.value = null
    },

    onError: () => {
      window.hzNotifyError({ message: 'Failed to complete operation.' })
      finish()
    },

    onFinish: () => {
      setTransitionProcessing(op.id, false)
    },
  })
}

function askCancelOperation(op) {
  if (!op?.id) return
  if (isTransitionProcessing(op.id)) return

  pendingCancelOperation.value = op
  cancelConfirmDialog.value?.show()
}

function confirmCancelOperation({ close, finish, text }) {
  const op = pendingCancelOperation.value

  if (!op?.id) {
    finish()
    return
  }

  setTransitionProcessing(op.id, true)

  router.post(route('operations.cancel', op.id, Ziggy), {
    reason: text,
  }, {
    preserveScroll: true,
    preserveState: true,
    only: ['operations', 'activeOperation'],

    onSuccess: () => {
      close()
      pendingCancelOperation.value = null
    },

    onError: () => {
      window.hzNotifyError({ message: 'Failed to cancel operation.' })
      finish()
    },

    onFinish: () => {
      setTransitionProcessing(op.id, false)
    },
  })
}

/* ----------------------------------------
   Filtering
---------------------------------------- */

const statusFilters = [
  { label: 'Active', value: 'active' },
  { label: 'All', value: 'all' },
  { label: 'Draft', value: 'draft' },
  { label: 'Published', value: 'published' },
  { label: 'In Progress', value: 'in_progress' },
  { label: 'Completed', value: 'completed' },
  { label: 'Canceled', value: 'canceled' },
]

const statusFilter = ref(props.filters?.status ?? 'active')
const search = ref(props.filters?.search ?? '')

const boardGroups = computed(() => {
  const now = Date.now()
  const groups = [
    { key: 'live', title: 'Running Now', variant: 'success', rows: [] },
    { key: 'upcoming', title: 'Coming Up', variant: 'info', rows: [] },
    { key: 'waiting', title: 'Awaiting Start', variant: 'warning', rows: [] },
    { key: 'other', title: 'Other Operations', variant: 'muted', rows: [] },
  ]
  for (const op of operationsList.value) {
    const startsAt = toDate(op.starts_at)?.getTime()
    const index = op.status === 'in_progress' ? 0
      : op.status !== 'published' ? 3
      : startsAt != null && startsAt >= now ? 1 : 2
    groups[index].rows.push(op)
  }
  return groups.filter(group => group.rows.length)
})

let filterRefreshTimeout = null

onUnmounted(() => clearTimeout(filterRefreshTimeout))

function queueRefreshOperations() {
  if (filterRefreshTimeout) {
    clearTimeout(filterRefreshTimeout)
  }

  filterRefreshTimeout = setTimeout(() => {
    refreshOperations({ resetPage: true })
  }, 220)
}

function selectDashboardSection(section) {
  if (activeDashboardSection.value === section) return

  activeDashboardSection.value = section
  afterActionLoading.value = section === 'aar' && props.afterActionOperations === null
  if (section === 'aar') {
    refreshAfterAction = true
    clearTimeout(filterRefreshTimeout)
    refreshOperations({ resetPage: search.value.trim() !== (getCurrentQueryParams().search ?? '') })
  }
}

function toggleAfterActionOperation(operationId) {
  openAfterActionOperationId.value = Number(openAfterActionOperationId.value) === Number(operationId)
    ? null
    : Number(operationId)
}

function updateAttendanceDraftMembers(operationId, members = []) {
  const id = Number(operationId)
  if (!Number.isFinite(id)) return

  attendanceDraftMembersByOperationId.value = {
    ...attendanceDraftMembersByOperationId.value,
    [id]: members,
  }
}

function attendanceDraftMembers(operation) {
  const id = Number(operation?.id)

  if (!Number.isFinite(id)) {
    return []
  }

  return attendanceDraftMembersByOperationId.value[id] ?? operation?.after_action_attendance ?? []
}

watch(statusFilter, () => {
  clearTimeout(filterRefreshTimeout)
  refreshOperations({ resetPage: true })
})

watch(search, () => {
  queueRefreshOperations()
})

/* ----------------------------------------
   Stats
---------------------------------------- */

const statusFilterLabel = computed(() => {
  return statusFilters.find(item => item.value === statusFilter.value)?.label ?? 'All'
})

/* ----------------------------------------
   Display helpers
---------------------------------------- */

function formatEnumLabel(value, fallback) {
  const raw = value ?? fallback

  const normalized = String(raw)
    .replace(/[_-]+/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()

  if (!normalized) return ''

  return normalized
    .split(' ')
    .map(word => (word ? word[0].toUpperCase() + word.slice(1).toLowerCase() : ''))
    .join(' ')
}

function toDate(value) {
  if (!value) return null

  let normalized = String(value).trim()

  normalized = normalized.replace(' ', 'T')
  normalized = normalized.replace(/\.(\d{3})\d+Z$/i, '.$1Z')
  normalized = normalized.replace(/\.(\d{3})\d+$/i, '.$1')

  const hasTimezone = /([zZ]|[+-]\d{2}:\d{2})$/.test(normalized)
  if (!hasTimezone) normalized = `${normalized}Z`

  const date = new Date(normalized)

  return Number.isNaN(date.getTime()) ? null : date
}

function formatDate(value) {
  const date = toDate(value)

  if (!date) return 'TBD'

  const dateText = new Intl.DateTimeFormat('en-GB', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }).format(date)

  const timeText = new Intl.DateTimeFormat('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).format(date)

  return `${dateText} ${timeText}`
}

</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-5">
      <section class="hz-surface-welcome relative z-30 rounded-md border border-white/[0.08]">
        <div class="pointer-events-none absolute inset-0 opacity-20">
          <div class="absolute inset-x-8 top-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute inset-x-10 bottom-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div class="relative flex flex-wrap items-center justify-between gap-4 p-4 md:p-5">
            <div class="min-w-0">
              <h1 class="hz-page-title">
                Operations Dashboard
              </h1>
              <p class="mt-1 text-xs text-text-muted">{{ todayLabel }}</p>
            </div>

            <div v-if="canCreateOperation" class="flex flex-wrap items-center gap-2">
              <HorizonButton
                size="sm"
                @click="openCreateDrawer"
              >
                Create Operation
              </HorizonButton>

              <HorizonButton
                variant="ghost"
                size="sm"
                :aria-expanded="templateToolsOpen"
                @click="toggleTemplateTools"
              >
                {{ templateToolsOpen ? 'Hide Template' : 'Use Template' }}
              </HorizonButton>
            </div>
        </div>

        <div
          v-if="canCreateOperation && templateToolsOpen"
          class="relative border-t border-white/[0.055] px-6 pb-6 pt-4"
        >
          <div class="hz-surface-welcome rounded-md border border-white/[0.055] bg-white/[0.02] p-4">
            <div class="grid gap-3 xl:grid-cols-[minmax(0,1fr)_auto] xl:items-end">
              <div class="min-w-0">
                <label class="mb-2 block text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                  Create From Template
                </label>

                <HorizonSelect
                  v-model="createTemplateId"
                  :options="templateOptions"
                />
              </div>

              <div class="flex flex-wrap gap-2 xl:justify-end">
                <HorizonButton
                  variant="ghost"
                  size="sm"
                  :disabled="!createTemplateId"
                  @click="openCreateDrawerFromTemplate"
                >
                  Create From Template
                </HorizonButton>
              </div>
            </div>
          </div>
        </div>
        <div class="flex flex-wrap items-center justify-between gap-3 border-t border-white/[0.08] p-3 md:px-5">
          <nav class="flex flex-wrap gap-1" aria-label="Dashboard views">
            <HorizonButton size="sm" :variant="activeDashboardSection === 'board' ? 'primary' : 'ghost'" :aria-pressed="activeDashboardSection === 'board'" @click="selectDashboardSection('board')">
              Command Board
            </HorizonButton>
            <HorizonButton size="sm" :variant="activeDashboardSection === 'aar' ? 'primary' : 'ghost'" :aria-pressed="activeDashboardSection === 'aar'" @click="selectDashboardSection('aar')">
              After Action
            </HorizonButton>
          </nav>
          <HorizonInput v-model="search" type="search" aria-label="Search operations" placeholder="Search operations..." class="w-full sm:w-64" />
        </div>
      </section>

      <section v-if="activeDashboardSection === 'board'" aria-label="Command Board" class="space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-2 px-1">
          <p class="text-xs text-text-muted" role="status">{{ operationsPaginator?.total ?? operationsList.length }} {{ statusFilterLabel.toLowerCase() }} operations</p>
          <HorizonSelect v-model="statusFilter" :options="statusFilters" aria-label="Operation status filter" size="sm" class="min-w-36" />
        </div>

        <section v-for="group in boardGroups" :key="group.key" :aria-label="group.title" class="hz-surface-welcome rounded-md border border-white/[0.08]">
          <header class="flex items-center gap-2 border-b border-white/[0.08] px-4 py-3 md:px-5">
            <span class="size-2 rounded-md" :class="group.variant === 'success' ? 'bg-emerald-300' : group.variant === 'warning' ? 'bg-amber-300' : group.variant === 'info' ? 'bg-[var(--horizon-sunset-blue)]' : 'bg-white/30'" aria-hidden="true"></span>
            <h2 class="text-base font-bold text-horizon-white">{{ group.title }}</h2>
            <HorizonBadge :variant="group.variant" size="xs">{{ group.rows.length }}</HorizonBadge>
          </header>
          <div class="divide-y divide-white/[0.08]">
            <article v-for="op in group.rows" :key="op.id" class="grid gap-3 px-4 py-3.5 md:px-5 lg:grid-cols-[minmax(0,1fr)_minmax(11rem,0.55fr)_auto] lg:items-center">
              <div class="min-w-0">
                <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-text-muted">
                  <span class="font-mono">#{{ op.id }}</span>
                  <span>{{ operationKindLabel(op.operation_type ?? op.operation_kind) }}</span>
                  <HorizonBadge v-if="group.key === 'other'" variant="muted" size="xs">{{ formatEnumLabel(op.status, 'draft') }}</HorizonBadge>
                </div>
                <h3 class="mt-1 break-words text-base font-bold text-horizon-white">{{ operationDisplayTitle(op) }}</h3>
                <p v-if="op.description" class="mt-1 line-clamp-1 break-words text-xs text-text-secondary">{{ op.description }}</p>
              </div>

              <div class="min-w-0 space-y-1 text-xs text-text-secondary">
                <p v-if="op.starts_at" class="font-semibold text-horizon-white">
                  <template v-if="group.key === 'live'">Scheduled: </template><time :datetime="op.starts_at">{{ formatDate(op.starts_at) }}</time>
                </p>
                <p v-else>Start time not set</p>
                <p class="break-words">{{ ownershipLabel(op) }} &middot; {{ creatorName(op) }}</p>
              </div>

              <div class="flex flex-wrap gap-1.5 lg:justify-end">
                <a v-if="canManageOperation(op) && ['published', 'in_progress'].includes(op.status)" :href="route('operations.run', op.id, Ziggy)" class="hz-btn hz-btn-sm min-h-9" :class="group.key === 'live' ? 'hz-btn-primary' : 'hz-btn-ghost'">
                  Open Run Tool
                </a>
                <HorizonButton v-if="canManageOperation(op)" size="sm" :variant="op.status === 'draft' ? 'primary' : 'ghost'" @click="openEditDrawer(op)">Edit</HorizonButton>
                <HorizonButton size="sm" :variant="canManageOperation(op) && (group.key === 'live' || op.status === 'draft') ? 'ghost' : 'primary'" @click="openViewModal(op)">View</HorizonButton>
              </div>
            </article>
          </div>
        </section>

        <div v-if="!operationsList.length" class="rounded-md border border-dashed border-white/15 p-6 text-center">
          <h2 class="text-base font-bold text-horizon-white">No Operations Found</h2>
          <p class="mt-1 text-sm text-text-secondary">Try a different search or status.</p>
        </div>

        <div
          v-if="operationsPaginator && operationsPaginator.last_page > 1"
          class="mt-6 flex items-center justify-between border-t border-white/10 pt-5"
        >
          <HorizonButton
            size="sm"
            variant="ghost"
            :disabled="!operationsPaginator.prev_page_url"
            @click="goToUrl(operationsPaginator.prev_page_url)"
          >
            Prev
          </HorizonButton>

          <div class="text-xs font-semibold uppercase tracking-[0.16em] text-text-muted">
            Page {{ operationsPaginator.current_page }} of {{ operationsPaginator.last_page }}
          </div>

          <HorizonButton
            size="sm"
            variant="ghost"
            :disabled="!operationsPaginator.next_page_url"
            @click="goToUrl(operationsPaginator.next_page_url)"
          >
            Next
          </HorizonButton>
        </div>
      </section>

      <section v-else aria-label="After Action" class="hz-surface-welcome rounded-md border border-white/[0.08]">
        <header class="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.08] p-4 md:px-5">
          <div>
            <h2 class="text-base font-bold text-horizon-white">Recent Completed Operations</h2>
            <p v-if="afterActionOperations !== null" class="mt-1 text-xs text-text-muted" role="status">
              {{ afterActionAttentionCount }} of {{ filteredAfterActionOperations.length }} need attention
            </p>
          </div>
          <div v-if="afterActionOperations !== null" class="flex flex-wrap gap-1">
            <HorizonButton size="xs" :variant="!onlyNeedsAttention ? 'primary' : 'ghost'" :aria-pressed="!onlyNeedsAttention" @click="onlyNeedsAttention = false">All Recent</HorizonButton>
            <HorizonButton size="xs" :variant="onlyNeedsAttention ? 'primary' : 'ghost'" :aria-pressed="onlyNeedsAttention" @click="onlyNeedsAttention = true">Needs Attention</HorizonButton>
          </div>
        </header>

        <div v-if="afterActionOperations === null" class="p-5 text-sm text-text-secondary" role="status">
          <span v-if="afterActionLoading">Loading completed operations...</span>
          <HorizonButton v-else size="sm" @click="refreshOperations()">Retry Loading</HorizonButton>
        </div>

        <div v-else-if="visibleAfterActionRows.length" class="divide-y divide-white/[0.08]">
          <article v-for="{ operation, reportMissing, settlementLabel, settlementVariant } in visibleAfterActionRows" :key="operation.id" class="p-4 md:px-5">
            <div class="grid gap-3 lg:grid-cols-[minmax(0,1fr)_auto] lg:items-center">
              <div class="min-w-0">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-mono text-xs text-text-muted">#{{ operation.id }}</span>
                  <HorizonBadge :variant="operation.completion_outcome === 'failed' ? 'danger' : 'success'" size="xs">
                    {{ formatEnumLabel(operation.completion_outcome, 'completed') }}
                  </HorizonBadge>
                  <h3 class="min-w-0 break-words text-base font-bold text-horizon-white">{{ operation.title }}</h3>
                </div>
                <p class="mt-1 break-words text-xs text-text-secondary">
                  {{ ownershipLabel(operation) }} &middot; {{ creatorName(operation) }} &middot; {{ formatDate(operation.ends_at ?? operation.starts_at) }}
                </p>
              </div>
              <div class="flex flex-wrap items-center gap-2 lg:justify-end">
                <HorizonBadge :variant="reportMissing ? 'warning' : 'muted'" size="xs">{{ reportMissing ? 'AAR missing' : 'AAR on file' }}</HorizonBadge>
                <HorizonBadge :variant="settlementVariant" size="xs">{{ settlementLabel }}</HorizonBadge>
                <HorizonButton size="sm" variant="ghost" :aria-expanded="openAfterActionOperationId === operation.id" @click="toggleAfterActionOperation(operation.id)">
                  {{ openAfterActionOperationId === operation.id ? 'Close AAR' : 'Open AAR' }}
                </HorizonButton>
              </div>
            </div>
            <div v-if="openAfterActionOperationId === operation.id" class="mt-4 space-y-4">
              <AfterActionReportSection
                :operation="operation"
                :verified-members="verifiedMembers"
                :can-manage="!!operation?.permissions?.can_manage_aar"
                :reload-only="['afterActionOperations']"
                :compact="true"
                @attendance-draft-change="updateAttendanceDraftMembers(operation.id, $event)"
              />

              <OperationSettlementSection
                :operation="operation"
                :shared-loot-options="operationSettlementLootOptions"
                :attendance-draft-members="attendanceDraftMembers(operation)"
                :reload-only="['afterActionOperations']"
                :compact="true"
              />
            </div>
          </article>
        </div>
        <p v-else class="p-5 text-sm text-text-secondary">
          {{ onlyNeedsAttention ? 'No matching operations need attention.' : 'No recent completed operations match this search.' }}
        </p>
      </section>

      <OperationDrawer
        v-if="drawerOpen"
        @close="closeDrawer"
      >
        <template #header>
          <div>
            <div v-if="editingMission" class="text-xs font-bold uppercase tracking-[0.24em] text-[color:var(--horizon-text-secondary)]">
              Edit Operation
            </div>

            <h1 class="break-words text-xl font-black text-horizon-white md:text-2xl" :class="editingMission ? 'mt-1' : ''">
              {{ editingMission ? editingMission.title : 'Create Operation' }}
            </h1>
          </div>
        </template>

        <MissionEditorForm
          :embedded="true"
          :mission="editingMission"
          :squadron-id="editorSquadronId"
          :prefill-template-id="editorPrefillTemplateId"
          @template-saved="handleTemplateSaved"
          @template-updated="handleTemplateUpdated"
          @template-deleted="handleTemplateDeleted"
          @cancel="closeDrawer"
          @deleted="handleDrawerDeleted"
          @saved="handleDrawerSaved"
        />
      </OperationDrawer>

      <OperationModal
        v-if="activeOperation"
        @close="closeViewModal"
      >
        <template #header>
          <div class="min-w-0">
            <div class="text-xs font-bold uppercase tracking-[0.22em] text-[color:var(--horizon-text-secondary)]">
              {{ operationKindLabel(modalHeaderOperation?.operation_type ?? modalHeaderOperation?.operation_kind) }}
            </div>

            <div class="mt-1 break-words text-xl font-black text-horizon-white sm:text-2xl">
              {{ operationDisplayTitle(modalHeaderOperation) }}
            </div>
          </div>
        </template>

        <MissionShowPanel
          :key="`${activeOperation.operation.id}-${activeOperation.operation.status}-${activeOperation.operation.after_action_report_updated_at ?? 'na'}`"
          :operation="activeOperation.operation"
          :participants="activeOperation.participants"
          :participants-by-slot="activeOperation.participantsBySlot"
          :unassigned-participants="activeOperation.unassignedParticipants"
          :current-participant="activeOperation.currentParticipant"
          :can-manage-operation="canManageOperation(activeOperation.operation)"
          :transition-processing="isTransitionProcessing(activeOperation.operation.id)"
          @edit-operation="openEditDrawer"
          @start-operation="askStartOperation"
          @complete-operation="({ operation, outcome }) => askCompleteOperation(operation, outcome)"
          @cancel-operation="askCancelOperation"
        />
      </OperationModal>
    </div>
  </HorizonContainer>

  <HorizonConfirmDialog
    ref="startConfirmDialog"
    title="Start Operation"
    confirm-label="Start Operation"
    cancel-label="Back"
    variant="success"
    :message="startConfirmMessage"
    :close-on-confirm="false"
    @confirm="confirmStartOperation"
  />

  <HorizonConfirmDialog
    ref="completeConfirmDialog"
    title="Complete Operation"
    confirm-label="Complete"
    cancel-label="Back"
    variant="success"
    :message="completeConfirmMessage"
    :close-on-confirm="false"
    @confirm="confirmCompleteOperation"
  />

  <HorizonConfirmDialog
    ref="cancelConfirmDialog"
    title="Cancel Operation"
    confirm-label="Cancel Operation"
    cancel-label="Back"
    variant="danger"
    message="This action cannot be undone."
    :close-on-confirm="false"
    :requires-text-input="true"
    text-input-label="Cancellation reason:"
    text-input-placeholder="Enter reason..."
    @confirm="confirmCancelOperation"
  />
</template>
