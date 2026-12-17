<script setup>
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonDisclosure from '@/Components/HorizonDisclosure.vue'
import OperationFundsPrepSection from '@/Components/OperationFundsPrepSection.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import ProgressPill from '@/Components/ProgressPill.vue'
import { Head, router } from '@inertiajs/vue3'
import { computed, reactive, ref, watch } from 'vue'
import { route } from 'ziggy-js'

const props = defineProps({
  operation: Object,
  participants: Array,
  runtime: Object,
  fundsPrep: Object,
  verifiedMembers: Array,
})

const operation = computed(() => props.operation ?? {})
const runtime = computed(() => props.runtime ?? {})
const runtimeParticipants = computed(() => Array.isArray(runtime.value?.participants) ? runtime.value.participants : [])
const rosterParticipants = computed(() => Array.isArray(props.participants) ? props.participants : runtimeParticipants.value)
const syncRuns = computed(() => Array.isArray(runtime.value?.sync_runs) ? runtime.value.sync_runs : [])
const lastSyncRun = computed(() => runtime.value?.last_sync_run ?? null)
const lobbyChannelIds = computed(() => Array.isArray(runtime.value?.lobby_channel_ids) ? runtime.value.lobby_channel_ids : [])

const syncProcessing = ref(false)
const transitionProcessing = ref(false)
const saveLayoutProcessing = ref(false)
const channelSyncProcessing = ref(false)
const walkInProcessing = ref(false)
const channelDrafts = ref([])
const participantAssignments = ref({})
const participantStatusDrafts = ref({})
const participantStatusProcessing = ref({})
const managedSlotAssignments = reactive({})
const rosterFilter = ref('all')
const rosterSearch = ref('')
const editingParticipantId = ref(null)
const slotUpdateParticipantId = ref(null)
const nextDraftKey = ref(1)
const startConfirmDialog = ref(null)
const cancelConfirmDialog = ref(null)
const removeConfirmDialog = ref(null)
const participantToRemove = ref(null)
const removingParticipant = ref(false)
const completeDialogOpen = ref(false)
const selectedWalkInUserId = ref(null)

const savedChannels = computed(() => Array.isArray(runtime.value?.discord_channels) ? runtime.value.discord_channels : [])
watch(() => JSON.stringify(savedChannels.value), () => {
  channelDrafts.value = savedChannels.value.map((channel) => ({
    id: channel.id ?? null,
    client_key: channel.client_key ?? `saved-${channel.id}`,
    name: channel.name ?? '',
    discord_channel_id: channel.discord_channel_id ?? null,
  }))

  nextDraftKey.value = channelDrafts.value.length + 1
}, { immediate: true })

watch(runtimeParticipants, (participants, previousParticipants = []) => {
  const previousChannelKeys = new Map(previousParticipants.map(participant => [
    participant.id,
    participant.operation_discord_channel_key ?? '',
  ]))
  const assignments = {}
  const statusDrafts = {}
  participants.forEach((participant) => {
    const savedKey = participant.operation_discord_channel_key ?? ''
    // Attendance and role saves can refresh the roster without saving channel drafts.
    assignments[participant.id] = previousChannelKeys.get(participant.id) === savedKey
      ? participantAssignments.value[participant.id] ?? savedKey
      : savedKey
    statusDrafts[participant.id] = editableRuntimeState(participant)
  })
  participantAssignments.value = assignments
  participantStatusDrafts.value = statusDrafts
}, { immediate: true })

const rosterGroups = [
  { key: 'all', label: 'All' },
  { key: 'present', label: 'Present' },
  { key: 'waiting', label: 'Waiting' },
  { key: 'no_show', label: 'Not here' },
  { key: 'excused', label: 'Excused' },
  { key: 'technical_issue', label: 'Tech issues' },
  { key: 'signed_off_before_start', label: 'Signed off' },
  { key: 'operation_finished', label: 'Finished' },
]
const rosterCounts = computed(() => {
  const counts = { all: runtimeParticipants.value.length }
  for (const participant of runtimeParticipants.value) {
    const key = editableRuntimeState(participant)
    counts[key] = (counts[key] ?? 0) + 1
  }
  return counts
})
const filteredRoster = computed(() => {
  const query = rosterSearch.value.trim().toLowerCase()
  return runtimeParticipants.value.filter(participant => {
    if (rosterFilter.value !== 'all' && editableRuntimeState(participant) !== rosterFilter.value) return false
    return !query || participantName(participant).toLowerCase().includes(query)
  })
})

const canStartOperation = computed(() => operation.value?.status === 'published')
const canCompleteOperation = computed(() => operation.value?.status === 'in_progress')
const canCancelOperation = computed(() => ['published', 'in_progress'].includes(operation.value?.status ?? ''))
const runtimeButtonsHidden = computed(() => ['completed', 'canceled'].includes(operation.value?.status ?? ''))
const verifiedMembers = computed(() => Array.isArray(props.verifiedMembers) ? props.verifiedMembers : [])
const canViewSlots = computed(() => Boolean(operation.value?.permissions?.can_view_slots))
const canAssignSlots = computed(() => Boolean(operation.value?.permissions?.can_assign_slots))
const operationRoles = computed(() => {
  if (Array.isArray(operation.value?.roles) && operation.value.roles.length) {
    return operation.value.roles
  }

  return Array.isArray(operation.value?.slots)
    ? operation.value.slots.map((slot) => ({
        id: `slot:${slot}`,
        role_name: slot,
        role_display_name: slot,
        capacity: null,
        filled_count: null,
        remaining_spots: null,
        is_full: false,
      }))
    : []
})
const assignableParticipantIds = computed(() => new Set(rosterParticipants.value.map(participant => participant.id)))
const channelSyncLabel = computed(() => {
  if (operation.value?.status === 'in_progress') return 'Move All Members'
  if (channelDrafts.value.some((channel) => channel.discord_channel_id)) return 'Move All Members'
  return 'Create Discord Channels'
})
const startConfirmMessage = computed(() => {
  return operation.value?.title
    ? `You are about to mark "${operation.value.title}" as In Progress.`
    : 'You are about to start this operation.'
})

const channelOptions = computed(() => {
  return [
    { label: 'Unassigned', value: '' },
    ...channelDrafts.value.map((channel) => ({
      label: channel.name?.trim() || 'Untitled Channel',
      value: channel.client_key,
    })),
  ]
})
const runtimeStatusOptions = [
  { label: 'Waiting / Unsynced', value: 'waiting' },
  { label: 'Present', value: 'present' },
  { label: 'Not Here', value: 'no_show' },
  { label: 'Excused', value: 'excused' },
  { label: 'Signed Off Before Start', value: 'signed_off_before_start' },
  { label: 'Tech Issues', value: 'technical_issue' },
]
const walkInMemberOptions = computed(() => {
  const activeRosterUserIds = new Set(
    runtimeParticipants.value
      .filter((participant) => participant?.runtime_status !== 'signed_off_before_start')
      .map((participant) => Number(participant?.user?.id))
      .filter(Number.isFinite),
  )

  return verifiedMembers.value
    .filter((member) => !activeRosterUserIds.has(Number(member?.id)))
    .map((member) => ({
      label: member?.rsi_handle
        ?? member?.discord_name
        ?? member?.name
        ?? `Member #${member?.id}`,
      value: member?.id,
    }))
})

function statusVariant(value) {
  switch (value) {
    case 'published': return 'blue'
    case 'in_progress': return 'green'
    case 'completed': return 'green'
    case 'canceled': return 'red'
    default: return 'blue'
  }
}

function runtimeStatusVariant(value, syncedInAt) {
  if (value === 'signed_off_before_start') return 'red'
  if (value === 'no_show') return 'red'
  if (value === 'excused') return 'yellow'
  if (value === 'technical_issue') return 'yellow'
  if (value === 'operation_finished') return 'green'
  if (syncedInAt) return 'green'
  return 'blue'
}

function runtimeStatusLabel(participant) {
  if (participant?.runtime_status === 'signed_off_before_start') return 'Signed Off'
  if (participant?.runtime_status === 'no_show') return 'Not Here'
  if (participant?.runtime_status === 'excused') return 'Excused'
  if (participant?.runtime_status === 'technical_issue') return 'Tech Issues'
  if (participant?.runtime_status === 'operation_finished') return 'Finished'
  if (participant?.synced_in_at) return 'Present'
  return 'Waiting'
}

function editableRuntimeState(participant) {
  if (participant?.runtime_status === 'signed_off_before_start') return 'signed_off_before_start'
  if (participant?.runtime_status === 'no_show') return 'no_show'
  if (participant?.runtime_status === 'excused') return 'excused'
  if (participant?.runtime_status === 'technical_issue') return 'technical_issue'
  if (participant?.runtime_status === 'operation_finished') return 'operation_finished'
  if (participant?.synced_in_at) return 'present'
  return 'waiting'
}

function participantName(participant) {
  return participant?.user?.rsi_handle
    ?? participant?.user?.display_name
    ?? participant?.user?.name
    ?? 'Unknown member'
}

function participantAvatar(participant) {
  return participant?.user?.discord_avatar ?? participant?.user?.avatar ?? null
}

function participantInitial(participant) {
  return String(participantName(participant)).slice(0, 1).toUpperCase()
}

function participantRole(participant) {
  return participant?.role?.role_display_name ?? participant?.slot ?? null
}

function participantChannel(participant) {
  const key = participantAssignments.value[participant.id]
  return channelOptions.value.find(option => option.value === key)?.label ?? 'Unassigned'
}

function filledSlot(value) {
  return typeof value === 'string' && value.trim().length > 0
}

function normalizeSlotName(value) {
  return filledSlot(value) ? value.trim() : ''
}

function participantsForChannel(channelKey) {
  return runtimeParticipants.value.filter((participant) => participantAssignments.value[participant.id] === channelKey)
}

function formatDateTime(value) {
  if (!value) return 'Not yet'

  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return String(value)

  return new Intl.DateTimeFormat('en-US', {
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
  }).format(date)
}

function participantStatusChanged(participant) {
  return participantStatusDrafts.value[participant.id] !== editableRuntimeState(participant)
}

function firstErrorMessage(errors, fallback) {
  const values = Object.values(errors ?? {})
  const first = values[0]

  if (Array.isArray(first)) {
    return first[0] ?? fallback
  }

  return first ?? fallback
}

function roleCapacityLabel(role, selectedRoleId = null) {
  if (!role) return ''

  const roleId = String(role.id ?? '')
  if (selectedRoleId === roleId) return role.role_display_name

  if (typeof role.remaining_spots === 'number') {
    const noun = role.remaining_spots === 1 ? 'spot' : 'spots'
    return `${role.role_display_name} - ${role.remaining_spots} ${noun} left`
  }

  return role.role_display_name
}

function roleOptionsFor(selectedRoleId = null) {
  return [
    { label: 'Unassigned', value: '' },
    ...operationRoles.value
      .filter(role => !role.is_full || String(role.id) === selectedRoleId)
      .map(role => ({
        label: roleCapacityLabel(role, selectedRoleId),
        value: String(role.id),
      })),
  ]
}

function roleIdForParticipant(participant) {
  if (participant?.role?.id) {
    return String(participant.role.id)
  }

  const slotName = normalizeSlotName(participant?.slot)
  if (!slotName) return ''

  const matchingRole = operationRoles.value.find((role) => normalizeSlotName(role?.role_display_name) === slotName)
  return matchingRole ? String(matchingRole.id) : ''
}

function selectedSlotForParticipant(participant) {
  return managedSlotAssignments[participant.id] ?? roleIdForParticipant(participant)
}

function participantSlotChanged(participant) {
  return String(selectedSlotForParticipant(participant) ?? '') !== String(roleIdForParticipant(participant) ?? '')
}

function findRoleById(roleId) {
  if (roleId === null || roleId === undefined || roleId === '') return null

  return operationRoles.value.find((role) => String(role.id) === String(roleId)) ?? null
}

function payloadForSelectedRole(roleId) {
  const role = findRoleById(roleId)

  if (!role) {
    return {
      slot: null,
      operation_role_id: null,
    }
  }

  return {
    slot: role.role_display_name,
    operation_role_id: String(role.id).startsWith('slot:') ? null : role.id,
  }
}

function addChannel() {
  const clientKey = `draft-${nextDraftKey.value++}`

  channelDrafts.value.push({
    id: null,
    client_key: clientKey,
    name: `Channel ${channelDrafts.value.length + 1}`,
    discord_channel_id: null,
  })
}

function removeChannel(channelKey) {
  channelDrafts.value = channelDrafts.value.filter((channel) => channel.client_key !== channelKey)

  Object.keys(participantAssignments.value).forEach((participantId) => {
    if (participantAssignments.value[participantId] === channelKey) {
      participantAssignments.value[participantId] = ''
    }
  })
}

function layoutPayload() {
  return {
    channels: channelDrafts.value.map((channel) => ({
      id: channel.id,
      client_key: channel.client_key,
      name: channel.name,
    })),
    participant_assignments: runtimeParticipants.value.map((participant) => ({
      participant_id: participant.id,
      channel_key: participantAssignments.value[participant.id] || null,
    })),
  }
}

function saveLayout() {
  if (saveLayoutProcessing.value) return

  saveLayoutProcessing.value = true

  router.post(route('operations.run.layout', operation.value.id), layoutPayload(), {
    preserveScroll: true,
    onFinish: () => {
      saveLayoutProcessing.value = false
    },
  })
}

function syncLobby() {
  if (syncProcessing.value) return

  syncProcessing.value = true

  router.post(route('operations.run.sync', operation.value.id), {}, {
    preserveScroll: true,
    onFinish: () => {
      syncProcessing.value = false
    },
  })
}

function syncChannels() {
  if (channelSyncProcessing.value) return

  channelSyncProcessing.value = true

  router.post(route('operations.run.channels.sync', operation.value.id), layoutPayload(), {
    preserveScroll: true,
    onFinish: () => {
      channelSyncProcessing.value = false
    },
  })
}

function saveParticipantStatus(participant) {
  if (participantStatusProcessing.value[participant.id]) return

  participantStatusProcessing.value = {
    ...participantStatusProcessing.value,
    [participant.id]: true,
  }

  router.post(route('operations.run.participants.update', {
    operation: operation.value.id,
    participant: participant.id,
  }), {
    status: participantStatusDrafts.value[participant.id] ?? editableRuntimeState(participant),
  }, {
    preserveScroll: true,
    onFinish: () => {
      participantStatusProcessing.value = {
        ...participantStatusProcessing.value,
        [participant.id]: false,
      }
    },
  })
}

function updateParticipantSlot(participant) {
  if (!participant?.id) return
  if (runtimeButtonsHidden.value || !canAssignSlots.value || !assignableParticipantIds.value.has(participant.id)) return
  if (slotUpdateParticipantId.value) return
  if (!participantSlotChanged(participant)) return

  slotUpdateParticipantId.value = participant.id

  router.post(route('operations.participants.slot', {
    operation: operation.value.id,
    participant: participant.id,
  }), {
    ...payloadForSelectedRole(selectedSlotForParticipant(participant)),
  }, {
    preserveScroll: true,
    preserveState: true,
    onError: (errors) => {
      window.hzNotifyError?.({
        message: firstErrorMessage(errors, 'Failed to update role.'),
      })
    },
    onFinish: () => {
      slotUpdateParticipantId.value = null
    },
  })
}

function askRemoveParticipant(participant) {
  if (removingParticipant.value) return

  participantToRemove.value = participant
  removeConfirmDialog.value?.show()
}

function confirmRemoveParticipant() {
  const participant = participantToRemove.value
  if (!participant || removingParticipant.value) return

  removingParticipant.value = true
  router.delete(route('operations.run.participants.destroy', {
    operation: operation.value.id,
    participant: participant.id,
  }), {
    preserveScroll: true,
    onSuccess: () => {
      if (editingParticipantId.value === participant.id) editingParticipantId.value = null
    },
    onError: (errors) => {
      window.hzNotifyError?.({ message: firstErrorMessage(errors, 'Failed to remove participant.') })
    },
    onFinish: () => {
      removingParticipant.value = false
    },
  })
}

function addWalkIn() {
  if (walkInProcessing.value || !selectedWalkInUserId.value) return

  walkInProcessing.value = true

  router.post(route('operations.run.walk-ins.store', operation.value.id), {
    user_id: selectedWalkInUserId.value,
  }, {
    preserveScroll: true,
    onSuccess: () => {
      selectedWalkInUserId.value = null
    },
    onFinish: () => {
      walkInProcessing.value = false
    },
  })
}

function askStartOperation() {
  if (!canStartOperation.value || transitionProcessing.value) return

  startConfirmDialog.value?.show()
}

function confirmStartOperation({ close, finish }) {
  if (!canStartOperation.value) {
    finish()
    return
  }

  transitionProcessing.value = true

  router.post(route('operations.start', operation.value.id), {}, {
    preserveScroll: true,
    onSuccess: () => {
      close()
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to start operation.' })
      finish()
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

function askCancelOperation() {
  if (!canCancelOperation.value || transitionProcessing.value) return

  cancelConfirmDialog.value?.show()
}

function confirmCancelOperation({ close, finish, text }) {
  if (!canCancelOperation.value) {
    finish()
    return
  }

  transitionProcessing.value = true

  router.post(route('operations.cancel', operation.value.id), {
    reason: text,
  }, {
    preserveScroll: true,
    onSuccess: () => {
      close()
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to cancel operation.' })
      finish()
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

function openCompleteDialog() {
  if (!canCompleteOperation.value || transitionProcessing.value) return

  completeDialogOpen.value = true
}

function closeCompleteDialog() {
  if (transitionProcessing.value) return

  completeDialogOpen.value = false
}

function submitCompleteOperation(outcome) {
  if (!canCompleteOperation.value || !outcome || transitionProcessing.value) return

  transitionProcessing.value = true
  const afterActionUrl = `${route('operations.show', operation.value.id)}#after-action-report`

  router.post(route('operations.complete', operation.value.id), {
    outcome,
  }, {
    preserveScroll: true,
    onSuccess: () => {
      completeDialogOpen.value = false
      router.visit(afterActionUrl)
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to complete operation.' })
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

watch(
  rosterParticipants,
  (participants) => {
    const activeParticipantIds = new Set()

    participants.forEach((participant) => {
      activeParticipantIds.add(String(participant.id))
      managedSlotAssignments[participant.id] = roleIdForParticipant(participant)
    })

    Object.keys(managedSlotAssignments).forEach((participantId) => {
      if (!activeParticipantIds.has(String(participantId))) {
        delete managedSlotAssignments[participantId]
      }
    })
  },
  { immediate: true }
)
</script>

<template>
  <Head :title="`Run Tool - ${operation.title ?? 'Operation'}`" />

  <HorizonContainer class="px-4 pb-8 pt-16 md:px-8 md:py-10">
    <div class="mx-auto flex w-full max-w-7xl flex-col gap-6">
      <section class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055]">
        <div class="pointer-events-none absolute inset-0 opacity-20">
          <div class="absolute inset-x-8 top-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute inset-x-10 bottom-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div class="relative flex flex-wrap items-start justify-between gap-4 p-5 md:p-6">
          <div class="space-y-3">
            <div class="flex flex-wrap items-center gap-3">
              <span class="text-xs font-bold uppercase tracking-[0.2em] text-text-muted">Operation Run Tool</span>
              <ProgressPill :variant="statusVariant(operation.status)" size="sm">
                {{ String(operation.status ?? 'draft').replaceAll('_', ' ') }}
              </ProgressPill>
            </div>

            <h1 class="hz-page-title">
              {{ operation.title || `Operation #${operation.id}` }}
            </h1>

            <p class="text-sm text-text-secondary">
              {{ lobbyChannelIds.filter(Boolean).length }} lobbies configured
              <span aria-hidden="true">&middot;</span>
              Last sync: {{ formatDateTime(lastSyncRun?.synced_at) }}
            </p>
          </div>

          <div class="flex flex-wrap items-center gap-2">
            <a :href="route('operations.show', operation.id)" class="rounded-md px-2 py-1 text-sm font-semibold text-text-secondary hover:text-horizon-white">
              Back to Operation
            </a>

            <HorizonButton v-if="!runtimeButtonsHidden" variant="outline" :disabled="syncProcessing" @click="syncLobby">
              {{ syncProcessing ? 'Syncing…' : 'Sync Lobbies' }}
            </HorizonButton>

            <HorizonButton v-if="!runtimeButtonsHidden && canStartOperation" variant="primary" :disabled="transitionProcessing" @click="askStartOperation">
              {{ transitionProcessing ? 'Starting…' : 'Start Operation' }}
            </HorizonButton>

            <HorizonButton v-if="!runtimeButtonsHidden && canCompleteOperation" variant="primary" :disabled="transitionProcessing" @click="openCompleteDialog">
              {{ transitionProcessing ? 'Finishing…' : 'Finish Operation' }}
            </HorizonButton>

            <HorizonButton v-if="!runtimeButtonsHidden && canCancelOperation" variant="ghost" :disabled="transitionProcessing" @click="askCancelOperation">
              {{ transitionProcessing ? 'Canceling…' : 'Cancel Operation' }}
            </HorizonButton>
          </div>
        </div>
      </section>

      <div class="space-y-6">
        <section class="@container hz-surface-welcome rounded-md border border-white/[0.055] p-4 md:p-6">
          <div class="flex flex-wrap items-end justify-between gap-3">
            <div>
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Roster Snapshot</div>
              <h2 class="hz-title-lg mt-1">Live Roster</h2>
            </div>
            <label class="w-full sm:w-60">
              <span class="sr-only">Search roster</span>
              <HorizonInput v-model="rosterSearch" type="search" aria-label="Search roster" placeholder="Search roster..." />
            </label>
          </div>

          <div class="mt-4 flex flex-wrap gap-2" role="group" aria-label="Filter by attendance">
            <HorizonButton
              v-for="group in rosterGroups"
              v-show="['all', 'present', 'waiting', 'no_show'].includes(group.key) || rosterCounts[group.key] || rosterFilter === group.key"
              :key="group.key"
              type="button"
              size="xs"
              :variant="rosterFilter === group.key ? 'primary' : 'outline'"
              :aria-pressed="rosterFilter === group.key"
              @click="rosterFilter = group.key"
            >
              {{ group.label }} <span class="ml-1 tabular-nums">{{ rosterCounts[group.key] ?? 0 }}</span>
            </HorizonButton>
          </div>

          <div v-if="canViewSlots && operationRoles.length" class="mt-3 flex flex-wrap gap-1.5" aria-label="Role capacity">
            <HorizonBadge v-for="role in operationRoles" :key="role.id" size="xs" variant="muted">
              {{ role.capacity == null ? role.role_display_name : `${role.role_display_name} ${role.filled_count}/${role.capacity}` }}
            </HorizonBadge>
          </div>

          <div class="mt-4 rounded-md border border-white/[0.055]">
            <div v-if="filteredRoster.length" aria-hidden="true" class="hidden grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_7rem_5rem] gap-3 rounded-t-md bg-white/[0.04] px-3 py-2 text-xs font-bold text-text-secondary @min-[40rem]:grid">
              <span>Member</span><span>Role</span><span>Voice channel</span><span>Attendance</span><span></span>
            </div>
            <ul v-if="filteredRoster.length" class="divide-y divide-white/[0.055]">
              <li v-for="participant in filteredRoster" :key="participant.id" class="px-3 py-2">
                <div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 @min-[40rem]:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_7rem_5rem]">
                  <div class="flex min-w-0 items-center gap-2">
                    <img v-if="participantAvatar(participant)" :src="participantAvatar(participant)" alt="" class="h-8 w-8 shrink-0 rounded-md object-cover" loading="lazy">
                    <span v-else aria-hidden="true" class="hz-shell-avatar flex h-8 w-8 shrink-0 items-center justify-center rounded-md text-xs font-bold">{{ participantInitial(participant) }}</span>
                    <div class="min-w-0">
                      <div class="break-words text-sm font-semibold text-horizon-white">{{ participantName(participant) }}</div>
                      <div v-if="!participant.user?.discord_id" class="text-xs text-text-muted">No Discord link</div>
                    </div>
                  </div>
                  <div class="col-start-1 row-start-2 break-words text-xs text-text-secondary @min-[40rem]:col-start-auto @min-[40rem]:row-start-auto @min-[40rem]:text-sm">
                    <span class="@min-[40rem]:sr-only">Role: </span>{{ canViewSlots ? participantRole(participant) || 'Unassigned' : 'Hidden' }}
                  </div>
                  <div class="col-start-1 row-start-3 break-words text-xs text-text-secondary @min-[40rem]:col-start-auto @min-[40rem]:row-start-auto @min-[40rem]:text-sm">
                    <span class="@min-[40rem]:sr-only">Voice: </span>{{ participantChannel(participant) }}
                  </div>
                  <div class="col-start-2 row-start-1 justify-self-end @min-[40rem]:col-start-auto @min-[40rem]:row-start-auto @min-[40rem]:justify-self-start">
                    <ProgressPill :title="participant.synced_in_at ? `Synced ${formatDateTime(participant.synced_in_at)}` : null" :variant="runtimeStatusVariant(participant.runtime_status, participant.synced_in_at)" size="sm">
                      {{ runtimeStatusLabel(participant) }}
                    </ProgressPill>
                  </div>
                  <HorizonButton
                    v-if="!runtimeButtonsHidden"
                    type="button"
                    variant="ghost"
                    size="xs"
                    class="col-start-2 row-start-2 row-span-2 justify-self-end @min-[40rem]:col-start-auto @min-[40rem]:row-start-auto @min-[40rem]:row-span-1"
                    :aria-label="`Manage ${participantName(participant)}`"
                    :aria-expanded="editingParticipantId === participant.id"
                    @click="editingParticipantId = editingParticipantId === participant.id ? null : participant.id"
                  >
                    {{ editingParticipantId === participant.id ? 'Close' : 'Manage' }}
                  </HorizonButton>
                </div>

                <div v-if="!runtimeButtonsHidden && editingParticipantId === participant.id" class="mt-3 grid gap-3 rounded-md bg-white/[0.035] p-3 @min-[48rem]:grid-cols-3">
                  <div class="min-w-0 space-y-2">
                    <HorizonSelect v-model="participantStatusDrafts[participant.id]" :options="runtimeStatusOptions" label="Attendance" size="sm" />
                    <HorizonButton variant="outline" size="xs" :disabled="participantStatusProcessing[participant.id] || !participantStatusChanged(participant)" @click="saveParticipantStatus(participant)">
                      {{ participantStatusProcessing[participant.id] ? 'Saving…' : 'Save Status' }}
                    </HorizonButton>
                  </div>
                  <div v-if="canViewSlots && canAssignSlots && assignableParticipantIds.has(participant.id)" class="min-w-0 space-y-2">
                    <HorizonSelect v-model="managedSlotAssignments[participant.id]" :options="roleOptionsFor(roleIdForParticipant(participant))" label="Role" size="sm" />
                    <HorizonButton variant="outline" size="xs" :disabled="slotUpdateParticipantId !== null || !participantSlotChanged(participant)" @click="updateParticipantSlot(participant)">
                      {{ slotUpdateParticipantId === participant.id ? 'Moving…' : 'Save Role' }}
                    </HorizonButton>
                  </div>
                  <div class="min-w-0 space-y-2">
                    <HorizonSelect v-model="participantAssignments[participant.id]" :options="channelOptions" label="Voice channel" size="sm" />
                    <HorizonButton variant="outline" size="xs" :disabled="saveLayoutProcessing" @click="saveLayout">Save Channel Layout</HorizonButton>
                  </div>
                  <div v-if="canCancelOperation" class="@min-[48rem]:col-span-3">
                    <HorizonButton variant="danger" size="xs" :disabled="removingParticipant" @click="askRemoveParticipant(participant)">
                      Remove from Operation
                    </HorizonButton>
                  </div>
                </div>
              </li>
            </ul>
            <p v-else class="p-4 text-sm text-text-secondary">
              {{ runtimeParticipants.length ? 'No members match this view.' : 'No participants on the roster yet.' }}
            </p>
          </div>

          <div v-if="!runtimeButtonsHidden" class="mt-4 border-t border-white/[0.055] pt-4">
            <h3 class="text-sm font-semibold text-horizon-white">Walk-ins</h3>
            <div class="mt-2 grid max-w-lg gap-2 sm:grid-cols-[minmax(0,1fr)_auto]">
              <HorizonSelect
                v-model="selectedWalkInUserId"
                :options="walkInMemberOptions"
                placeholder="Select a verified member"
                searchable
                search-placeholder="Search verified members..."
                empty-label="No extra verified members are available."
              />
              <HorizonButton variant="primary" :disabled="walkInProcessing || !selectedWalkInUserId" @click="addWalkIn">
                {{ walkInProcessing ? 'Adding…' : 'Add Walk-In' }}
              </HorizonButton>
            </div>
          </div>
        </section>

        <section class="hz-surface-welcome rounded-md border border-white/[0.055] p-5 md:p-6">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 class="hz-title-lg">Discord Channel Layout</h2>
              <p class="mt-1 text-sm text-text-secondary">Assign channels from the live roster.</p>
            </div>

            <div v-if="!runtimeButtonsHidden" class="flex flex-wrap justify-end gap-2">
              <HorizonButton variant="outline" @click="addChannel">
                Add Channel
              </HorizonButton>

              <HorizonButton variant="outline" :disabled="saveLayoutProcessing" @click="saveLayout">
                {{ saveLayoutProcessing ? 'Saving…' : 'Save Channel Layout' }}
              </HorizonButton>
              <HorizonButton variant="primary" :disabled="channelSyncProcessing" @click="syncChannels">
                {{ channelSyncProcessing ? 'Syncing…' : channelSyncLabel }}
              </HorizonButton>
            </div>
          </div>

          <p class="mt-4 max-w-3xl text-sm text-text-secondary">
            Only members who were actually synced in and have a linked Discord account will get join permission and be moved when you run the Discord channel sync.
          </p>

          <div class="mt-4 grid gap-3 lg:grid-cols-2">
            <div
              v-for="channel in channelDrafts"
              :key="channel.client_key"
              class="hz-surface-welcome rounded-md border border-white/[0.055] p-4"
            >
              <div class="flex flex-wrap items-start justify-between gap-3">
                <div class="min-w-0 flex-1">
                  <HorizonInput v-model="channel.name" placeholder="Voice channel name" :disabled="runtimeButtonsHidden" />
                  <div class="mt-2 text-xs text-text-secondary">
                    Discord channel id: {{ channel.discord_channel_id || 'Not created yet' }}
                  </div>
                </div>

                <HorizonButton v-if="!runtimeButtonsHidden" variant="ghost" @click="removeChannel(channel.client_key)">
                  Remove
                </HorizonButton>
              </div>

              <HorizonDisclosure class="mt-3 border-t border-white/[0.055] pt-3">
                <template #label>
                  {{ participantsForChannel(channel.client_key).length }} assigned
                </template>
                <ul class="mt-2 space-y-1 text-sm text-horizon-white">
                  <li v-for="participant in participantsForChannel(channel.client_key)" :key="participant.id">{{ participantName(participant) }}</li>
                </ul>
                <p v-if="!participantsForChannel(channel.client_key).length" class="text-xs text-text-secondary">Nobody assigned yet.</p>
              </HorizonDisclosure>
            </div>

            <div v-if="!channelDrafts.length" class="col-span-full rounded-md border border-dashed border-white/15 bg-white/[0.025] px-4 py-5 text-sm text-text-secondary">
              No operation Discord channels configured yet.
            </div>
          </div>
        </section>

        <OperationFundsPrepSection
          :operation="operation"
          :funds-prep="props.fundsPrep"
          :runtime-participants="runtimeParticipants"
        />

        <HorizonDisclosure class="hz-surface-welcome rounded-md border border-white/[0.055] p-4 md:p-5">
          <template #label>
            Sync History <span class="ml-2 font-normal text-text-secondary">({{ syncRuns.length }})</span>
          </template>
          <div class="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-xs text-text-secondary">
            <span>Lobby 1: {{ lobbyChannelIds[0] || 'Not set' }}</span>
            <span>Lobby 2: {{ lobbyChannelIds[1] || 'Not set' }}</span>
          </div>
          <ul v-if="syncRuns.length" class="mt-3 divide-y divide-white/[0.055]">
            <li v-for="syncRun in syncRuns" :key="syncRun.id" class="flex flex-wrap items-center justify-between gap-2 py-2">
              <div class="text-sm font-semibold text-horizon-white">
                {{ formatDateTime(syncRun.synced_at) }} <span class="ml-2 text-xs font-normal text-text-secondary">{{ syncRun.synced_by?.name ?? 'Unknown' }}</span>
              </div>
              <div class="flex flex-wrap gap-2 text-xs text-text-secondary">
                <span>{{ syncRun.present_user_ids?.length ?? 0 }} present</span>
                <span>{{ syncRun.no_show_user_ids?.length ?? 0 }} not here</span>
                <span>{{ syncRun.walk_in_user_ids?.length ?? 0 }} walk-in</span>
              </div>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-text-secondary">No sync history yet.</p>
        </HorizonDisclosure>
      </div>
    </div>
  </HorizonContainer>

  <HorizonConfirmDialog
    ref="removeConfirmDialog"
    title="Remove participant?"
    :message="participantToRemove ? `Remove ${participantName(participantToRemove)} from the operation roster?` : ''"
    confirm-label="Remove from Operation"
    variant="danger"
    @confirm="confirmRemoveParticipant"
  />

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

  <div
    v-if="completeDialogOpen"
    class="hz-overlay flex items-center justify-center p-4"
    @click.self="closeCompleteDialog"
  >
    <div class="w-full max-w-xl rounded-md border border-white/[0.08] bg-[color:var(--horizon-void-900)] p-6 shadow-[0_24px_90px_rgb(0_0_0/0.45)]">
      <div class="text-xs font-bold uppercase tracking-[0.22em] text-text-muted">
        Complete Operation
      </div>

      <div class="mt-3 text-2xl font-black text-horizon-white">
        How should "{{ operation.title }}" be closed?
      </div>

      <p class="mt-3 text-sm text-text-secondary">
        Pick the outcome for this operation. The after action report tools will become available once it is completed.
      </p>

      <div class="mt-6 flex flex-col gap-3 sm:flex-row sm:justify-end">
        <HorizonButton
          variant="ghost"
          :disabled="transitionProcessing"
          @click="closeCompleteDialog"
        >
          Back
        </HorizonButton>

        <HorizonButton
          variant="danger"
          :disabled="transitionProcessing"
          @click="submitCompleteOperation('failed')"
        >
          {{ transitionProcessing ? 'Saving…' : 'Finish as Failed' }}
        </HorizonButton>

        <HorizonButton
          variant="primary"
          :disabled="transitionProcessing"
          @click="submitCompleteOperation('success')"
        >
          {{ transitionProcessing ? 'Saving…' : 'Finish as Success' }}
        </HorizonButton>
      </div>
    </div>
  </div>
</template>
