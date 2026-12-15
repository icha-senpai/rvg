<script setup>
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonDisclosure from '@/Components/HorizonDisclosure.vue'
import ProgressPill from '@/Components/ProgressPill.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import { getHighestOrgRoleSlug, getOrgRoleColor } from '@/roleColors'

import { ref, reactive, computed, useId, watch } from 'vue'
import { router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import { Ziggy } from '../../../ziggy'

const emit = defineEmits([
  'edit-operation',
  'start-operation',
  'complete-operation',
  'cancel-operation',
])
const briefingHeadingId = useId()

const props = defineProps({
  operation: Object,
  participants: Array,
  participantsBySlot: Object,
  unassignedParticipants: Array,
  currentParticipant: Object,
  canManageOperation: {
    type: Boolean,
    default: false,
  },
  transitionProcessing: {
    type: Boolean,
    default: false,
  },
  standalone: Boolean,
})

const operation = computed(() => props.operation ?? {})

function hasAssignedSlot(slot) {
  return typeof slot === 'string' && slot.trim() !== ''
}

const participantsList = computed(() => Array.isArray(props.participants) ? props.participants : [])
// The roster can hide assignments, while this prop includes the viewer's own signup.
const currentParticipant = computed(() => props.currentParticipant ?? null)
const canViewSlots = computed(() => !!operation.value.permissions?.can_view_slots)
const canAssignSlots = computed(() => !!operation.value.permissions?.can_assign_slots)
const canManageOperation = computed(() => !!props.canManageOperation)
const transitionProcessing = computed(() => !!props.transitionProcessing)
const participantCount = computed(() => Number(props.operation?.participants_count ?? participantsList.value.length))
const hasSlotOptions = computed(() => Array.isArray(operation.value.slots) && operation.value.slots.length > 0)
const operationRoles = computed(() => {
  const { roles, slots } = props.operation ?? {}

  // Roster permissions can hide assignments, so use the server's role totals.
  if (Array.isArray(roles) && roles.length) {
    return roles
  }

  return Array.isArray(slots)
    ? slots.map((slot) => ({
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

const rosterColumns = computed(() => {
  const assigned = operationRoles.value.map(role => ({
    key: String(role.id),
    name: role.role_display_name,
    capacity: role.capacity,
    members: [],
  }))
  const unassigned = { key: 'unassigned', members: [] }
  const byId = new Map(assigned.map(group => [group.key, group]))
  const byName = new Map(assigned.map(group => [group.name, group]))

  for (const participant of participantsList.value) {
    const slot = participant.slot
    let group = byId.get(String(participant.role?.id ?? participant.operation_role_id)) ?? byName.get(slot)
    if (!group && hasAssignedSlot(slot)) {
      // Keep legacy assignments visible even if the slot no longer exists.
      group = { key: `legacy:${slot}`, name: slot, capacity: null, members: [] }
      byName.set(slot, group)
      assigned.push(group)
    }
    const target = group ?? unassigned
    target.members.push(participant)
  }

  return [
    { key: 'assigned', label: 'Assigned', groups: assigned },
    { key: 'unassigned', label: 'Unassigned', groups: [unassigned] },
  ]
})
const unassignedCount = computed(() => rosterColumns.value[1].groups[0].members.length)
const assignedCount = computed(() => participantsList.value.length - unassignedCount.value)
const rosterCapacity = computed(() => {
  const roles = operationRoles.value
  if (!roles.length || roles.some(role => role.capacity == null)) return null

  const total = roles.reduce((sum, role) => sum + role.capacity, 0)
  const filled = roles.reduce((sum, role) => sum + Math.min(role.filled_count ?? 0, role.capacity), 0)
  return { filled, total }
})
const openAssignmentOptions = computed(() => operationRoles.value
  .filter(role => !role.is_full && (role.remaining_spots ?? 1) > 0)
  .map(role => ({ label: roleCapacityLabel(role), value: String(role.id) })))
const unassignedAnchor = computed(() => `operation-${operation.value.id}-unassigned`)

function jumpToUnassigned() {
  const section = document.getElementById(unassignedAnchor.value)
  section?.focus({ preventScroll: true })
  section?.scrollIntoView({ block: 'start' })
}

const calendarChoice = ref('')
const calendarOptions = [
  { label: 'Add to Calendar', value: '' },
  { label: 'Apple / Outlook / Proton (.ics)', value: 'ics' },
  { label: 'Google Calendar', value: 'google' },
  { label: 'Outlook Web', value: 'outlook' },
]

const canAddToCalendar = computed(() => {
  if (!operation.value.starts_at) return false

  return !['completed', 'canceled', 'in_progress'].includes(operation.value.status ?? '')
})
const canOpenRunTool = computed(() => {
  return canManageOperation.value && ['published', 'in_progress'].includes(operation.value.status ?? '')
})
const canStartOperation = computed(() => canManageOperation.value && operation.value.status === 'published')
const canCompleteOperation = computed(() => canManageOperation.value && operation.value.status === 'in_progress')
const canCancelOperation = computed(() => {
  return canManageOperation.value && ['published', 'in_progress'].includes(operation.value.status ?? '')
})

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

function operationTitlePrefix(kind) {
  switch (kind) {
    case 'squadron_training': return 'Squadron Training'
    case 'wing_training': return 'Wing Training'
    default: return ''
  }
}

const displayTitle = computed(() => {
  const title = operation.value.title ?? ''
  const prefix = operationTitlePrefix(operation.value.operation_type ?? operation.value.operation_kind)

  return prefix ? `${prefix}: ${title}` : title
})

function toCalendarUtcStamp(d) {
  if (!d) return null
  return d.toISOString().replace(/[-:]/g, '').replace(/\.(\d{3})Z$/i, 'Z')
}

const calendarBody = computed(() => {
  const parts = [
    operation.value.description,
    operation.value.extended_description ?? operation.value.notes,
    operation.value.id ? route('operations.show', operation.value.id, Ziggy) : null,
  ].filter(Boolean)

  return parts.join('\n\n')
})

const startDate = computed(() => toDate(operation.value.starts_at))

const endDate = computed(() => {
  const end = toDate(operation.value.ends_at)
  if (end) return end
  if (startDate.value) return new Date(startDate.value.getTime() + 60 * 60 * 1000)

  return null
})

const icsUrl = computed(() => {
  const id = operation.value.id
  if (!id) return null

  try {
    return route('operations.calendar', id, Ziggy)
  } catch (e) {
    if (typeof window !== 'undefined' && window?.location?.origin) {
      return `${window.location.origin}/portal/operations/${id}/calendar`
    }

    return `/portal/operations/${id}/calendar`
  }
})

const googleCalendarUrl = computed(() => {
  if (!startDate.value || !endDate.value) return null

  const dates = `${toCalendarUtcStamp(startDate.value)}/${toCalendarUtcStamp(endDate.value)}`

  const params = new URLSearchParams({
    action: 'TEMPLATE',
    text: operation.value.title ?? `Operation #${operation.value.id ?? ''}`,
    details: calendarBody.value,
    dates,
  })

  return `https://calendar.google.com/calendar/render?${params.toString()}`
})

const outlookWebUrl = computed(() => {
  if (!startDate.value || !endDate.value) return null

  const params = new URLSearchParams({
    path: '/calendar/action/compose',
    rru: 'addevent',
    subject: operation.value.title ?? `Operation #${operation.value.id ?? ''}`,
    body: calendarBody.value,
    startdt: startDate.value.toISOString(),
    enddt: endDate.value.toISOString(),
  })

  return `https://outlook.office.com/calendar/0/deeplink/compose?${params.toString()}`
})

function openUrl(url) {
  if (!url) return

  const w = window.open(url, '_blank', 'noopener,noreferrer')
  if (w) w.focus()
}

function acquireExternalOpenLock(kind) {
  const id = operation.value.id
  if (!id) return true

  const now = Date.now()
  const key = `operation-${id}-${kind}`
  const locks = (window.__externalOpenLocks ||= {})

  if (locks[key] && now - locks[key] < 1500) {
    return false
  }

  locks[key] = now
  return true
}

function acquireIcsDownloadLock() {
  const id = operation.value.id
  if (!id) return true

  const now = Date.now()
  const key = `operation-${id}`
  const locks = (window.__icsDownloadLocks ||= {})

  if (locks[key] && now - locks[key] < 1500) {
    return false
  }

  locks[key] = now
  return true
}

let downloadingIcs = false

async function downloadIcs(url) {
  if (!url) return
  if (downloadingIcs) return
  if (!acquireIcsDownloadLock()) return

  downloadingIcs = true

  const a = document.createElement('a')
  a.href = url
  a.rel = 'noopener noreferrer'
  a.style.display = 'none'
  document.body.appendChild(a)
  a.click()
  a.remove()

  setTimeout(() => {
    downloadingIcs = false
  }, 1200)
}

watch(calendarChoice, (v) => {
  if (!v) return

  if (v === 'ics') downloadIcs(icsUrl.value)
  if (v === 'google' && acquireExternalOpenLock('google')) openUrl(googleCalendarUrl.value)
  if (v === 'outlook' && acquireExternalOpenLock('outlook')) openUrl(outlookWebUrl.value)

  calendarChoice.value = ''
})

function formatFirstLetter(value) {
  if (!value) return ''

  const text = String(value).trim()
  if (!text) return ''

  return text.charAt(0).toUpperCase() + text.slice(1)
}

function firstErrorMessage(errors, fallback) {
  const values = Object.values(errors ?? {})
  const first = values[0]

  if (Array.isArray(first)) {
    return first[0] ?? fallback
  }

  return first ?? fallback
}

function formatTitle(value) {
  const raw = String(value ?? '').trim()
  if (!raw) return 'Not set'

  return raw
    .replace(/[_-]+/g, ' ')
    .split(' ')
    .map(word => word ? word.charAt(0).toUpperCase() + word.slice(1) : '')
    .join(' ')
}

function creatorName() {
  return operation.value.creator?.rsi_handle
    ?? operation.value.creator?.display_name
    ?? operation.value.creator?.name
    ?? 'TBD'
}

function creatorAvatar() {
  return operation.value.creator?.discord_avatar
    ?? operation.value.creator?.avatar
    ?? null
}

function creatorInitial() {
  return String(creatorName() ?? 'C').slice(0, 1).toUpperCase()
}

const creatorRankLabel = computed(() => {
  return operation.value.creator?.rank_name
    ?? operation.value.creator?.rank
    ?? 'Operation Lead'
})

const creatorRankColor = computed(() => {
  const creator = operation.value.creator ?? null
  const roleCandidates = (creator?.roles ?? []).flatMap((role) => {
    if (typeof role === 'string') return [role]

    return [role?.slug, role?.name].filter(Boolean)
  })
  const fallbackRank = creator?.rank ?? creator?.rank_name
  const slug = getHighestOrgRoleSlug(roleCandidates, fallbackRank)

  return getOrgRoleColor(slug)
})

function formatUTC(dt) {
  if (!dt) return 'TBD'

  const d = toDate(dt)
  if (!d) return String(dt)

  const date = new Intl.DateTimeFormat('en-GB', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }).format(d)

  const time = new Intl.DateTimeFormat('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
    timeZone: 'UTC',
  }).format(d)

  return `${date} ${time} UTC`
}

function formatLocal(dt) {
  if (!dt) return 'TBD'

  const d = toDate(dt)
  if (!d) return String(dt)

  const date = new Intl.DateTimeFormat('en-GB', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  }).format(d)

  const timeParts = new Intl.DateTimeFormat('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).formatToParts(d)

  const hour = timeParts.find(p => p.type === 'hour')?.value
  const minute = timeParts.find(p => p.type === 'minute')?.value
  const dayPeriod = (timeParts.find(p => p.type === 'dayPeriod')?.value ?? '').toLowerCase()

  const time = hour && minute && dayPeriod
    ? `${hour}:${minute} ${dayPeriod}`
    : new Intl.DateTimeFormat('en-GB', {
        hour: '2-digit',
        minute: '2-digit',
        hour12: true,
      }).format(d)

  return `${date} ${time}`
}

function toDate(value) {
  if (!value) return null

  let v = String(value).trim()
  v = v.replace(' ', 'T')
  v = v.replace(/\.(\d{3})\d+Z$/i, '.$1Z')
  v = v.replace(/\.(\d{3})\d+$/i, '.$1')

  const hasTimezone = /([zZ]|[+-]\d{2}:\d{2})$/.test(v)
  if (!hasTimezone) v = `${v}Z`

  const d = new Date(v)
  return Number.isNaN(d.getTime()) ? null : d
}

const statusVariant = computed(() => {
  switch (operation.value.status) {
    case 'draft': return 'neutral'
    case 'published': return 'info'
    case 'in_progress': return 'primary'
    case 'completed': return 'success'
    case 'canceled': return 'danger'
    default: return 'neutral'
  }
})

const joinForm = reactive({
  roleId: '',
  slot: '',
  notes: '',
})
const editingRosterParticipantId = ref(null)
const rosterRoleId = ref('')
const slotUpdateParticipantId = ref(null)

const participationLockedByStatus = computed(() => {
  return ['completed', 'canceled'].includes(operation.value.status ?? '')
})

const rsvpDeadlineDate = computed(() => toDate(operation.value.rsvp_deadline))
const operationStartDate = computed(() => toDate(operation.value.starts_at))

const signUpCloseValue = computed(() => operation.value.rsvp_deadline ?? operation.value.starts_at ?? null)

const signUpCloseLeadMinutes = computed(() => {
  if (!operationStartDate.value || !signUpCloseValue.value) return null

  const closeDate = toDate(signUpCloseValue.value)
  if (!closeDate) return null

  const diffMs = operationStartDate.value.getTime() - closeDate.getTime()
  if (diffMs <= 0) return 0

  return Math.round(diffMs / 60000)
})

const signUpCloseSummary = computed(() => {
  if (!signUpCloseValue.value) return 'Not set'
  if (signUpCloseLeadMinutes.value === null) return formatLocal(signUpCloseValue.value)
  if (signUpCloseLeadMinutes.value === 0) return 'At operation start'

  const noun = signUpCloseLeadMinutes.value === 1 ? 'minute' : 'minutes'
  return `${signUpCloseLeadMinutes.value} ${noun} before start`
})

const signUpsClosedByDeadline = computed(() => {
  if (!rsvpDeadlineDate.value) return false

  return Date.now() >= rsvpDeadlineDate.value.getTime()
})

const signUpsClosedByStart = computed(() => {
  if (operation.value.status === 'in_progress') return true
  if (!operationStartDate.value) return false

  return Date.now() >= operationStartDate.value.getTime()
})

const canJoinOperation = computed(() => {
  return !currentParticipant.value
    && !participationLockedByStatus.value
    && !signUpsClosedByStart.value
    && !signUpsClosedByDeadline.value
})

const canUpdateParticipation = computed(() => {
  return !!currentParticipant.value && !participationLockedByStatus.value
})
const canLeaveOperation = computed(() => {
  return !!currentParticipant.value
    && !participationLockedByStatus.value
    && !signUpsClosedByStart.value
})

const currentParticipantSlotChanged = computed(() => {
  return String(joinForm.roleId ?? '') !== roleIdForParticipant(currentParticipant.value)
})

const participationStatusMessage = computed(() => {
  if (operation.value.status === 'completed') {
    return 'This operation is completed. Participation is locked.'
  }

  if (operation.value.status === 'canceled') {
    return 'This operation was canceled. Participation is locked.'
  }

  if (operation.value.status === 'in_progress') {
    return currentParticipant.value
      ? 'This operation is underway. New sign-ups are closed and leaving is locked.'
      : 'This operation is underway. Sign-ups are closed.'
  }

  if (signUpsClosedByStart.value) {
    return currentParticipant.value
      ? 'This operation has already started. New sign-ups are closed and leaving is locked.'
      : 'This operation has already started. Sign-ups are closed.'
  }

  if (signUpsClosedByDeadline.value) {
    return currentParticipant.value
      ? 'Sign-ups are closed. You are already on the roster.'
      : 'The sign-up deadline has passed.'
  }

  return null
})

function roleCapacityLabel(role, selectedRoleId = null) {
  if (!role) return ''

  const roleId = String(role.id ?? '')
  const isSelectedRole = String(selectedRoleId ?? '') === roleId

  if (role.is_full && !isSelectedRole) {
    return `${role.role_display_name} - FULL`
  }

  if (typeof role.remaining_spots === 'number') {
    const noun = role.remaining_spots === 1 ? 'spot' : 'spots'
    return `${role.role_display_name} - ${role.remaining_spots} ${noun} left`
  }

  return role.role_display_name
}

function roleOptionsFor(selectedRoleId = null) {
  return [
    { label: 'No Role', value: '' },
    ...operationRoles.value.map(role => ({
      label: roleCapacityLabel(role, selectedRoleId),
      value: String(role.id),
    })),
  ]
}

function findRoleById(roleId) {
  if (roleId === null || roleId === undefined || roleId === '') return null

  return operationRoles.value.find(role => String(role.id) === String(roleId)) ?? null
}

function roleIdForParticipant(participant) {
  if (participant?.role?.id) {
    return String(participant.role.id)
  }

  if (!hasAssignedSlot(participant?.slot)) {
    return ''
  }

  const role = operationRoles.value.find(role => role.role_display_name === participant.slot)
  return role ? String(role.id) : ''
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

watch(
  currentParticipant,
  (p) => {
    if (p) {
      joinForm.roleId = roleIdForParticipant(p)
      joinForm.slot = p.slot ?? ''
      joinForm.notes = p.notes ?? ''
    } else {
      joinForm.roleId = ''
      joinForm.slot = ''
      joinForm.notes = ''
    }
  },
  { immediate: true }
)

const joinProcessing = ref(false)

async function join() {
  if (joinProcessing.value) return
  if (!canJoinOperation.value) return

  joinProcessing.value = true

  router.post(
    route('operations.join', operation.value.id, Ziggy),
    {
      ...payloadForSelectedRole(joinForm.roleId),
      notes: joinForm.notes,
    },
    {
      preserveScroll: true,
      preserveState: true,
      onError: (errors) => {
        window.hzNotifyError({
          message: firstErrorMessage(errors, 'Failed to join operation.'),
        })
      },
      onFinish: () => {
        joinProcessing.value = false
      },
    }
  )
}

async function updateOwnSlot() {
  if (!currentParticipant.value?.id) return
  if (!canUpdateParticipation.value) return
  if (slotUpdateParticipantId.value) return
  if (!currentParticipantSlotChanged.value) return

  slotUpdateParticipantId.value = currentParticipant.value.id

  router.post(
    route('operations.participants.slot', {
      operation: operation.value.id,
      participant: currentParticipant.value.id,
    }, Ziggy),
    {
      ...payloadForSelectedRole(joinForm.roleId),
    },
    {
      preserveScroll: true,
      preserveState: true,
      onError: (errors) => {
        window.hzNotifyError({
          message: firstErrorMessage(errors, 'Failed to update role request.'),
        })
      },
      onFinish: () => {
        slotUpdateParticipantId.value = null
      },
    }
  )
}

const leaveConfirmDialog = ref(null)

function askLeave() {
  if (joinProcessing.value) return
  if (!canLeaveOperation.value) return
  leaveConfirmDialog.value?.show()
}

function confirmLeave({ close }) {
  if (!canLeaveOperation.value) return
  joinProcessing.value = true

  router.post(
    route('operations.leave', operation.value.id, Ziggy),
    {},
    {
      preserveScroll: true,
      preserveState: true,
      onSuccess: () => {
        close()
      },
      onError: (errors) => {
        window.hzNotifyError({
          message: firstErrorMessage(errors, 'Failed to leave operation.'),
        })
      },
      onFinish: () => {
        joinProcessing.value = false
      },
    }
  )
}

function canEditRosterRow(participant) {
  return canAssignSlots.value && !participationLockedByStatus.value
    && (Boolean(participantRoleLabel(participant)) || openAssignmentOptions.value.length > 0)
}

function toggleRosterEditor(participant) {
  if (slotUpdateParticipantId.value || !canEditRosterRow(participant)) return

  editingRosterParticipantId.value = editingRosterParticipantId.value === participant.id ? null : participant.id
  rosterRoleId.value = rosterSelectionFor(participant)
}

function rosterSelectionFor(participant) {
  return roleIdForParticipant(participant) || (hasAssignedSlot(participant.slot) ? `legacy:${participant.slot}` : '')
}

function rosterRoleOptions(participant) {
  const currentRoleId = rosterSelectionFor(participant)

  return [
    { label: 'Unassigned', value: '' },
    ...(currentRoleId ? [{ label: participantRoleLabel(participant), value: currentRoleId }] : []),
    ...openAssignmentOptions.value.filter(option => option.value !== currentRoleId),
  ]
}

function participantSlotChanged(participant) {
  return rosterRoleId.value !== rosterSelectionFor(participant)
}

async function updateParticipantSlot(participant) {
  if (editingRosterParticipantId.value !== participant.id || !canEditRosterRow(participant)) return
  if (slotUpdateParticipantId.value) return
  if (!participantSlotChanged(participant)) return
  if (!rosterRoleOptions(participant).some(option => option.value === rosterRoleId.value)) return

  slotUpdateParticipantId.value = participant.id

  router.post(
    route('operations.participants.slot', {
      operation: operation.value.id,
      participant: participant.id,
    }, Ziggy),
    {
      ...payloadForSelectedRole(rosterRoleId.value),
    },
    {
      preserveScroll: true,
      preserveState: true,
      onSuccess: () => {
        editingRosterParticipantId.value = null
      },
      onError: (errors) => {
        window.hzNotifyError({
          message: firstErrorMessage(errors, 'Failed to update role.'),
        })
      },
      onFinish: () => {
        slotUpdateParticipantId.value = null
      },
    }
  )
}

function userName(user) {
  return user?.rsi_handle ?? user?.display_name ?? user?.name ?? 'Unknown'
}

function participantName(participant) {
  return userName(participant?.user)
}

function participantAvatar(participant) {
  return participant?.user?.discord_avatar
    ?? participant?.user?.avatar
    ?? null
}

function participantInitial(participant) {
  return String(participantName(participant) ?? 'U').slice(0, 1).toUpperCase()
}

function participantRoleLabel(participant) {
  return participant?.role?.role_display_name ?? participant?.slot ?? null
}

function rosterStatus(participant) {
  const status = participant.attendance_status
  return status && status !== 'signed_up' ? formatTitle(status) : ''
}

function branchLogoSrc(branch) {
  switch (branch) {
    case 'defence': return '/images/Horizon_Defence_Logo.png'
    case 'frontiers': return '/images/Horizon_Frontiers_Logo.png'
    case 'industries': return '/images/Horizon_Industries_logo.png'
    case 'lifelines': return '/images/Horizon_Lifeline_logo.png'
    default: return null
  }
}

const selectedSquadrons = computed(() => {
  if (Array.isArray(operation.value.selected_squadrons) && operation.value.selected_squadrons.length) {
    return operation.value.selected_squadrons
  }

  return typeof operation.value.squadron_name === 'string' && operation.value.squadron_name.trim()
    ? operation.value.squadron_name.split(',').map((name) => ({ id: null, name: name.trim(), emblem_url: null, emblem: null })).filter((squadron) => squadron.name)
    : []
})

function squadronEmblemSrc(squadron) {
  return squadron?.emblem?.thumbnail_url
    ?? squadron?.emblem?.medium_url
    ?? squadron?.emblem?.url
    ?? squadron?.emblem_url
    ?? null
}

const operationImageSrc = computed(() => {
  return operation.value.media_image?.medium_url
    ?? operation.value.media_image?.url
    ?? null
})

function emitEditOperation() {
  if (!canManageOperation.value || transitionProcessing.value) return

  emit('edit-operation', operation.value)
}

function emitStartOperation() {
  if (!canStartOperation.value || transitionProcessing.value) return

  emit('start-operation', operation.value)
}

function emitCompleteOperation(outcome = 'success') {
  if (!canCompleteOperation.value || transitionProcessing.value) return

  emit('complete-operation', {
    operation: operation.value,
    outcome,
  })
}

function emitCancelOperation() {
  if (!canCancelOperation.value || transitionProcessing.value) return

  emit('cancel-operation', operation.value)
}
</script>

<template>
  <div :class="{ 'p-3 sm:p-5': !standalone }">
    <section class="hz-surface-welcome relative rounded-md border border-white/[0.055]">
      <div class="pointer-events-none absolute inset-0 opacity-20">
        <div class="absolute inset-x-8 top-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
        <div class="absolute inset-x-10 bottom-0 h-px bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
      </div>

      <div class="relative space-y-5 p-4 sm:p-6">
        <header class="space-y-3">
          <h1 :class="standalone ? 'break-words text-2xl font-black tracking-tight text-horizon-white md:text-3xl' : 'sr-only'">{{ displayTitle }}</h1>
          <div class="flex flex-wrap items-center gap-2">
            <span v-if="standalone" class="text-xs font-bold uppercase tracking-[0.18em] text-text-secondary">
              {{ operationKindLabel(operation.operation_type ?? operation.operation_kind) }}
            </span>
            <ProgressPill :variant="statusVariant" size="sm">{{ formatTitle(operation.status) }}</ProgressPill>
            <HorizonBadge variant="muted" size="xs" uppercase>{{ formatTitle(operation.visibility ?? 'open') }}</HorizonBadge>
            <HorizonBadge variant="muted" size="xs">{{ participantCount }} joined</HorizonBadge>
          </div>
        </header>

        <div class="@container">
          <div class="grid items-start gap-3 @min-[48rem]:grid-cols-[minmax(0,1fr)_minmax(16rem,22rem)]">
            <dl class="grid gap-x-4 gap-y-3 rounded-md border border-white/[0.08] bg-white/[0.022] p-4 @min-[20rem]:grid-cols-2">
              <div class="min-w-0">
                <dt class="text-xs font-bold uppercase tracking-wider text-text-muted">Starts</dt>
                <dd class="mt-1 text-sm font-bold text-horizon-white">{{ formatLocal(operation.starts_at) }}</dd>
                <dd class="mt-0.5 text-xs text-text-secondary">{{ formatUTC(operation.starts_at) }}</dd>
                <dd v-if="operation.ends_at" class="mt-1 text-xs text-text-secondary">Ends {{ formatLocal(operation.ends_at) }}</dd>
              </div>
              <div class="min-w-0">
                <dt class="text-xs font-bold uppercase tracking-wider text-text-muted">Rally Point</dt>
                <dd class="mt-1 break-words text-sm font-bold text-horizon-white">{{ operation.start_location || operation.operation_location || 'TBD' }}</dd>
                <dd v-if="operation.start_location && operation.operation_location && operation.start_location !== operation.operation_location" class="mt-1 break-words text-xs text-text-secondary">
                  Operation location: {{ operation.operation_location }}
                </dd>
              </div>
              <div class="min-w-0">
                <dt class="text-xs font-bold uppercase tracking-wider text-text-muted">Sign-ups Close</dt>
                <dd class="mt-1 text-sm font-bold text-horizon-white">{{ signUpCloseSummary }}</dd>
                <dd v-if="signUpCloseValue" class="mt-0.5 text-xs text-text-secondary">{{ formatLocal(signUpCloseValue) }}</dd>
                <dd v-if="signUpCloseValue" class="mt-0.5 text-xs text-text-secondary">{{ formatUTC(signUpCloseValue) }}</dd>
              </div>
              <div>
                <dt class="text-xs font-bold uppercase tracking-wider text-text-muted">Strictness</dt>
                <dd class="mt-1 text-sm font-bold text-horizon-white">{{ formatTitle(operation.operation_strictness ?? 'normal') }}</dd>
                <dd class="mt-0.5 text-xs text-text-secondary">Voice and deployment expectations</dd>
              </div>
            </dl>

            <section aria-label="Your participation" class="min-w-0 space-y-3 rounded-md border border-[color:var(--horizon-sunset-blue)]/35 bg-[color:var(--horizon-sunset-blue)]/8 p-4">
              <h2 class="text-xs font-bold uppercase tracking-[0.16em] text-text-secondary">
                Your Status
              </h2>

              <p v-if="operation.activity_token_reward && operation.status === 'published'" class="text-sm font-semibold text-horizon-white">
                {{ operation.activity_token_reward }} Activity Tokens for confirmed attendance
              </p>

              <p
                v-if="participationStatusMessage"
                class="rounded-[14px] border border-white/[0.055] bg-white/[0.03] px-3 py-2 text-xs text-text-secondary"
              >
                {{ participationStatusMessage }}
              </p>

              <template v-if="currentParticipant">
                <p class="text-sm text-text-secondary">
                  <strong class="text-base text-horizon-white">{{ formatTitle(currentParticipant.attendance_status || 'signed_up') }}</strong>
                  <template v-if="participantRoleLabel(currentParticipant)">
                    &middot; {{ participantRoleLabel(currentParticipant) }}
                  </template>
                </p>

                <div v-if="hasSlotOptions && canUpdateParticipation && !canAssignSlots" class="space-y-3">
                  <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Your Role Request</div>
                  <HorizonSelect v-model="joinForm.roleId" :options="roleOptionsFor(roleIdForParticipant(currentParticipant))" aria-label="Your role request" size="sm" />
                  <HorizonButton
                    variant="outline"
                    size="sm"
                    :disabled="slotUpdateParticipantId === currentParticipant.id || !currentParticipantSlotChanged"
                    @click="updateOwnSlot"
                  >
                    {{ slotUpdateParticipantId === currentParticipant.id ? 'Updating…' : 'Update Role Request' }}
                  </HorizonButton>
                </div>

                <div v-if="canLeaveOperation">
                  <HorizonButton variant="ghost" size="sm" :disabled="joinProcessing" @click="askLeave">
                    Leave Operation
                  </HorizonButton>
                </div>

                <p v-if="canAssignSlots" class="text-xs text-text-secondary">
                  Slot assignments can be changed in the roster section.
                </p>
              </template>

              <template v-else>
                <p class="text-base font-bold text-horizon-white">{{ canJoinOperation ? 'Not signed up' : 'Sign-ups closed' }}</p>

                <div v-if="canJoinOperation" class="space-y-3">
                  <div v-if="hasSlotOptions" class="space-y-2">
                    <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Requested Role</div>
                    <HorizonSelect v-model="joinForm.roleId" :options="roleOptionsFor()" aria-label="Requested role" size="sm" />
                  </div>

                  <HorizonButton variant="primary" size="sm" :disabled="joinProcessing" @click="join">
                    {{ joinProcessing ? 'Joining…' : 'Join Operation' }}
                  </HorizonButton>
                </div>
              </template>

            </section>
          </div>
        </div>

        <section aria-label="Operation leader and tools" class="flex flex-wrap items-center justify-between gap-3 border-y border-white/[0.08] py-3">
          <div class="flex min-w-0 items-center gap-3">
            <img v-if="creatorAvatar()" :src="creatorAvatar()" alt="" class="size-10 shrink-0 rounded-md border border-white/10 object-cover" loading="lazy" />
            <div v-else aria-hidden="true" class="grid size-10 shrink-0 place-items-center rounded-md border border-white/10 bg-white/[0.05] font-black text-horizon-white">
              {{ creatorInitial() }}
            </div>
            <div class="min-w-0">
              <p class="text-xs font-bold uppercase tracking-wider text-text-muted">Operation Leader</p>
              <p class="break-words text-sm font-bold text-horizon-white" :style="creatorRankColor ? { color: creatorRankColor } : undefined">{{ creatorName() }}</p>
              <p class="text-xs text-text-secondary">{{ creatorRankLabel }}</p>
            </div>
          </div>
          <div v-if="canManageOperation || canAddToCalendar" class="flex flex-wrap items-center gap-2">
            <HorizonSelect v-if="canAddToCalendar" v-model="calendarChoice" :options="calendarOptions" aria-label="Add operation to calendar" size="sm" class="min-w-36" />
            <HorizonButton v-if="canManageOperation" variant="ghost" size="sm" :disabled="transitionProcessing" @click="emitEditOperation">Edit Operation</HorizonButton>
            <a v-if="canManageOperation && canOpenRunTool" :href="route('operations.run', operation.id, Ziggy)" class="hz-btn hz-btn-sm hz-btn-ghost min-h-9 rounded-md">Open Run Tool</a>
          </div>
        </section>

        <section :aria-labelledby="briefingHeadingId" class="min-w-0 space-y-3">
          <h2 :id="briefingHeadingId" class="hz-title-lg">Briefing</h2>
          <div v-if="operation.branch || selectedSquadrons.length || operation.gameplay_type || operation.type" class="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-text-secondary">
            <span v-if="operation.branch" class="inline-flex items-center gap-2">
              <img v-if="branchLogoSrc(operation.branch)" :src="branchLogoSrc(operation.branch)" alt="" class="size-5 object-contain" loading="lazy" />
              {{ formatTitle(operation.branch) }}
            </span>
            <span v-for="squadron in selectedSquadrons" :key="squadron.id ?? squadron.name" class="inline-flex items-center gap-2">
              <img v-if="squadronEmblemSrc(squadron)" :src="squadronEmblemSrc(squadron)" alt="" class="size-5 rounded-md object-cover" loading="lazy" />
              {{ squadron.name }}
            </span>
            <span v-if="operation.gameplay_type || operation.type">{{ formatTitle(operation.gameplay_type ?? operation.type) }}</span>
          </div>
          <div class="max-w-[76ch] space-y-3 text-sm leading-7 text-text-secondary">
            <p v-if="operation.description" class="whitespace-pre-line wrap-anywhere">{{ operation.description }}</p>
            <p v-if="operation.extended_description || operation.notes" class="whitespace-pre-line wrap-anywhere">{{ operation.extended_description ?? operation.notes }}</p>
            <p v-if="!operation.description && !operation.extended_description && !operation.notes">No briefing has been posted yet.</p>
          </div>
          <HorizonDisclosure>
            <template #label>Deployment Reminders</template>
            <div class="space-y-2 px-3 pt-3 text-sm leading-6 text-text-secondary">
              <p>Use the sign-up button to join. Be at the designated location and in the voice channel at least 10 minutes before start.</p>
              <p>Add the operation leader to your contacts before deployment.</p>
            </div>
          </HorizonDisclosure>
          <img
            v-if="operationImageSrc"
            :src="operationImageSrc"
            :alt="operation.media_image?.alt_text || operation.title"
            class="mx-auto max-h-80 max-w-full rounded-md object-contain"
            loading="lazy"
          />
        </section>

        <section v-if="!canViewSlots && participantsList.length" aria-label="Signed-up players" class="space-y-3 border-t border-white/[0.055] pt-4">
                <div class="flex items-center justify-between gap-3">
                  <div class="text-xs font-bold uppercase tracking-[0.2em] text-text-muted">
                    Signed Up
                  </div>
                  <span class="text-[11px] font-semibold uppercase tracking-[0.18em] text-text-secondary">
                    {{ participantCount }}
                  </span>
                </div>

                <div class="space-y-2">
                  <div
                    v-for="participant in participantsList"
                    :key="`simple-roster-${participant.id}`"
                    class="flex items-center gap-3 rounded-[14px] border border-white/[0.055] bg-white/[0.03] px-3 py-2"
                  >
                    <img
                      v-if="participantAvatar(participant)"
                      :src="participantAvatar(participant)"
                      :alt="participantName(participant)"
                      class="h-9 w-9 rounded-md object-cover"
                      loading="lazy"
                    />
                    <div
                      v-else
                      class="flex h-9 w-9 items-center justify-center rounded-md border border-white/[0.08] bg-white/[0.03] text-xs font-black text-horizon-white"
                    >
                      {{ participantInitial(participant) }}
                    </div>

                    <div class="min-w-0">
                      <div class="truncate text-sm font-semibold text-horizon-white">
                        {{ participantName(participant) }}
                      </div>
                    </div>
                  </div>
                </div>
        </section>

          <section v-if="canViewSlots" aria-label="Roster assignments" class="@container space-y-4 border-t border-white/[0.055] pt-5">
            <h2 class="hz-title-lg">Roster Assignments</h2>
            <div class="flex flex-wrap items-center gap-2" aria-live="polite">
              <HorizonBadge variant="muted">{{ participantCount }} signed up</HorizonBadge>
              <HorizonBadge variant="muted">
                {{ rosterCapacity ? `${rosterCapacity.filled}/${rosterCapacity.total} role slots filled` : `${assignedCount} assigned` }}
              </HorizonBadge>
              <HorizonBadge v-if="unassignedCount" variant="warning">{{ unassignedCount }} unassigned</HorizonBadge>
              <HorizonButton
                v-if="unassignedCount"
                type="button"
                variant="ghost"
                size="xs"
                class="@min-[42rem]:hidden"
                :aria-controls="unassignedAnchor"
                @click="jumpToUnassigned"
              >
                Jump to unassigned
              </HorizonButton>
            </div>

            <div class="grid items-start gap-4 @min-[42rem]:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
              <section
                v-for="column in rosterColumns"
                :id="column.key === 'unassigned' ? unassignedAnchor : null"
                :key="column.key"
                :tabindex="column.key === 'unassigned' ? -1 : null"
                class="hz-surface-welcome min-w-0 scroll-mt-4 rounded-md border border-white/[0.055] p-4"
              >
                <h3 class="text-sm font-bold text-horizon-white">{{ column.label }}</h3>
                <p v-if="column.key === 'unassigned' && unassignedCount && rosterCapacity && !openAssignmentOptions.length" class="mt-2 text-xs text-text-secondary">
                  All role slots are full.
                </p>
                <p v-if="!column.groups.length" class="mt-3 text-sm text-text-secondary">No roles defined.</p>

                <div
                  v-for="group in column.groups"
                  :key="group.key"
                  class="mt-3 border-t border-white/[0.055] pt-3"
                >
                  <div v-if="group.name" class="flex items-baseline justify-between gap-2 text-sm">
                    <h4 class="min-w-0 break-words font-semibold text-horizon-white">{{ group.name }}</h4>
                    <span class="shrink-0 text-xs tabular-nums text-text-secondary">
                      {{ group.capacity == null ? `${group.members.length} assigned` : `${group.members.length}/${group.capacity}` }}
                    </span>
                  </div>

                  <ul v-if="group.members.length" class="mt-1 divide-y divide-white/[0.04]">
                    <li v-for="p in group.members" :key="p.id" class="py-1.5">
                      <div class="flex flex-wrap items-center justify-between gap-x-2 gap-y-1">
                        <div class="flex min-w-0 items-center gap-2">
                          <img v-if="participantAvatar(p)" :src="participantAvatar(p)" alt="" class="h-6 w-6 shrink-0 rounded-md object-cover" loading="lazy" />
                          <span v-else aria-hidden="true" class="flex h-6 w-6 shrink-0 items-center justify-center rounded-md bg-white/[0.05] text-[10px] font-bold text-horizon-white">{{ participantInitial(p) }}</span>
                          <span class="min-w-0 break-words text-sm text-horizon-white">{{ participantName(p) }}</span>
                        </div>
                        <div v-if="rosterStatus(p) || canEditRosterRow(p)" class="ml-auto flex flex-wrap items-center gap-1">
                          <HorizonBadge v-if="rosterStatus(p)" size="xs" variant="muted">{{ rosterStatus(p) }}</HorizonBadge>
                          <HorizonButton
                            v-if="canEditRosterRow(p)"
                            type="button"
                            variant="ghost"
                            size="xs"
                            :aria-label="`Change role for ${participantName(p)}`"
                            :aria-expanded="editingRosterParticipantId === p.id"
                            :disabled="slotUpdateParticipantId !== null"
                            @click="toggleRosterEditor(p)"
                          >
                            Change role
                          </HorizonButton>
                        </div>
                      </div>

                      <form
                        v-if="canEditRosterRow(p) && editingRosterParticipantId === p.id"
                        class="mt-2 flex flex-wrap items-center gap-2"
                        @submit.prevent="updateParticipantSlot(p)"
                      >
                        <HorizonSelect
                          v-model="rosterRoleId"
                          class="min-w-32 flex-1"
                          size="sm"
                          :options="rosterRoleOptions(p)"
                          :aria-label="`Role for ${participantName(p)}`"
                          :disabled="slotUpdateParticipantId !== null"
                        />
                        <HorizonButton type="submit" variant="outline" size="xs" :disabled="slotUpdateParticipantId !== null || !participantSlotChanged(p)">
                          {{ slotUpdateParticipantId === p.id ? 'Saving...' : 'Save' }}
                        </HorizonButton>
                        <HorizonButton type="button" variant="ghost" size="xs" :disabled="slotUpdateParticipantId !== null" @click="toggleRosterEditor(p)">
                          Cancel
                        </HorizonButton>
                      </form>
                    </li>
                  </ul>
                  <p v-else class="mt-1 text-xs text-text-secondary">
                    {{ group.name ? 'No one assigned yet.' : 'No unassigned players.' }}
                  </p>
                </div>
              </section>
            </div>
          </section>
      </div>
    </section>

    <HorizonConfirmDialog
      ref="leaveConfirmDialog"
      title="Leave Operation"
      confirm-label="Leave"
      cancel-label="Cancel"
      variant="warning"
      message="Leave this operation?"
      @confirm="confirmLeave"
    />
  </div>
</template>
