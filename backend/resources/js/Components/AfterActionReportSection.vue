<script setup>
import { computed, ref, watch } from 'vue'
import { router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import { Ziggy } from '../ziggy'

import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

const aarDraftStore = new Map()

const emit = defineEmits(['attendance-draft-change'])

const props = defineProps({
  operation: {
    type: Object,
    required: true,
  },
  verifiedMembers: {
    type: Array,
    default: () => [],
  },
  canManage: {
    type: Boolean,
    default: false,
  },
  reloadOnly: {
    type: Array,
    default: () => [],
  },
  compact: {
    type: Boolean,
    default: false,
  },
})

const reportDraft = ref('')
const attendanceDraft = ref([])
const noShowDraft = ref([])
const signedOffEarlyDraft = ref([])
const excusedDraft = ref([])
const rosterSearch = ref('')
const rosterFilter = ref('all')
const addingMember = ref(false)
const memberSearch = ref('')
const saving = ref(false)
const saveError = ref('')
const attendanceLocked = computed(() => !!props.operation?.operation_settlement?.locked_attendance)
const canEditAttendance = computed(() => props.canManage && !attendanceLocked.value)

function aarDraftKey() {
  return `aar:${props.operation?.id ?? 'unknown'}`
}

function currentAarSignature() {
  return JSON.stringify([
    props.operation?.id ?? null,
    props.operation?.after_action_report ?? '',
    props.operation?.completion_outcome ?? null,
    props.operation?.after_action_report_updated_at ?? null,
    props.operation?.after_action_attendance ?? [],
    props.operation?.after_action_no_show ?? [],
    props.operation?.after_action_signed_off_early ?? [],
    props.operation?.after_action_excused ?? [],
  ])
}

const signedUpUsers = computed(() => {
  const seen = new Set()

  return (props.operation?.participants ?? [])
    .map(participant => participant?.user ?? null)
    .filter(user => user?.id != null)
    .filter((user) => {
      const id = Number(user.id)

      if (!Number.isFinite(id) || seen.has(id)) {
        return false
      }

      seen.add(id)

      return true
    })
})

const signedUpUserLookup = computed(() => {
  return new Map(signedUpUsers.value.map(user => [Number(user.id), user]))
})

const attendanceUsers = computed(() => {
  const lookup = new Map((props.verifiedMembers ?? []).map(user => [Number(user.id), user]))
  const roster = props.operation?.after_action_attendance ?? []

  return roster.map(user => lookup.get(Number(user.id)) ?? user)
})

const attendanceUserIds = computed(() => {
  return attendanceUsers.value.map(user => Number(user.id))
})

const attendanceLookup = computed(() => {
  return new Map(attendanceUsers.value.map(user => [Number(user.id), user]))
})

const noShowUsers = computed(() => {
  const lookup = new Map((props.verifiedMembers ?? []).map(user => [Number(user.id), user]))
  const roster = props.operation?.after_action_no_show ?? []

  return roster.map(user => lookup.get(Number(user.id)) ?? user)
})

const noShowUserIds = computed(() => {
  return noShowUsers.value.map(user => Number(user.id))
})

const signedOffEarlyUsers = computed(() => {
  const lookup = new Map((props.verifiedMembers ?? []).map(user => [Number(user.id), user]))
  const roster = props.operation?.after_action_signed_off_early ?? []

  return roster.map(user => lookup.get(Number(user.id)) ?? user)
})

const signedOffEarlyUserIds = computed(() => {
  return signedOffEarlyUsers.value.map(user => Number(user.id))
})

const excusedUsers = computed(() => {
  const lookup = new Map((props.verifiedMembers ?? []).map(user => [Number(user.id), user]))
  const roster = props.operation?.after_action_excused ?? []

  return roster.map(user => lookup.get(Number(user.id)) ?? user)
})

const excusedUserIds = computed(() => {
  return excusedUsers.value.map(user => Number(user.id))
})

const attendanceGroups = [
  { key: 'attended', label: 'Attended', variant: 'success', draft: attendanceDraft, saved: attendanceUserIds },
  { key: 'no-show', label: 'No-show', variant: 'danger', draft: noShowDraft, saved: noShowUserIds },
  { key: 'excused', label: 'Excused', variant: 'warning', draft: excusedDraft, saved: excusedUserIds },
  { key: 'signed-off', label: 'Signed off early', variant: 'muted', draft: signedOffEarlyDraft, saved: signedOffEarlyUserIds },
]
const unrecorded = { key: 'unrecorded', label: 'Not recorded', variant: 'muted' }
const attendanceGroupByKey = new Map(attendanceGroups.map(group => [group.key, group]))
const verifiedMemberIds = computed(() => new Set(props.verifiedMembers.map(user => Number(user.id))))
const recordedStatuses = computed(() => {
  const statuses = new Map()
  for (const group of attendanceGroups) {
    for (const userId of group.draft.value) statuses.set(Number(userId), group)
  }
  return statuses
})
const rosterRows = computed(() => {
  const members = new Map(signedUpUserLookup.value)
  for (const user of [...attendanceUsers.value, ...noShowUsers.value, ...excusedUsers.value, ...signedOffEarlyUsers.value]) {
    if (!members.has(Number(user.id))) members.set(Number(user.id), user)
  }
  for (const user of props.verifiedMembers) {
    const id = Number(user.id)
    if (recordedStatuses.value.has(id) && !members.has(id)) members.set(id, user)
  }

  return [...members].map(([id, user]) => ({
    id,
    user,
    signedUp: signedUpUserLookup.value.has(id),
    status: recordedStatuses.value.get(id) ?? unrecorded,
  }))
})
const rosterCounts = computed(() => {
  const counts = { all: rosterRows.value.length }
  for (const row of rosterRows.value) counts[row.status.key] = (counts[row.status.key] ?? 0) + 1
  return counts
})
const rosterFilters = [{ key: 'all', label: 'All' }, ...attendanceGroups, unrecorded]
const filteredRoster = computed(() => {
  const search = rosterSearch.value.trim().toLowerCase()
  return rosterRows.value.filter(row =>
    (rosterFilter.value === 'all' || row.status.key === rosterFilter.value) && matchesMember(row.user, search))
})
const additionalMembers = computed(() => {
  const search = memberSearch.value.trim().toLowerCase()
  if (!search) return []

  return props.verifiedMembers
    .filter(user => !signedUpUserLookup.value.has(Number(user.id)) && !recordedStatuses.value.has(Number(user.id)))
    .filter(user => matchesMember(user, search))
    .slice(0, 8)
})

const hasChanges = computed(() => {
  if ((reportDraft.value ?? '') !== (props.operation?.after_action_report ?? '')) {
    return true
  }

  return canEditAttendance.value && attendanceGroups.some(({ draft, saved }) =>
    draft.value.length !== saved.value.length || draft.value.some(id => !saved.value.includes(Number(id))))
})

const updatedAtLabel = computed(() => {
  const value = props.operation?.after_action_report_updated_at
  if (!value) return null

  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return null

  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).format(date)
})

function defaultReportTemplate(outcome) {
  const outcomeLabel = outcome === 'failed' ? 'Failure' : outcome === 'success' ? 'Success' : 'Completed'

  return `Outcome: ${outcomeLabel}

Summary:

Objectives completed:

Attendance notes:

Lessons learned:

Follow-up actions:`
}

function persistAarDraft(signature = currentAarSignature()) {
  aarDraftStore.set(aarDraftKey(), {
    signature,
    reportDraft: reportDraft.value,
    attendanceDraft: [...attendanceDraft.value],
    noShowDraft: [...noShowDraft.value],
    signedOffEarlyDraft: [...signedOffEarlyDraft.value],
    excusedDraft: [...excusedDraft.value],
  })
}

watch(
  () => [
    props.operation?.id,
    props.operation?.after_action_report,
    props.operation?.completion_outcome,
    props.operation?.after_action_report_updated_at,
    JSON.stringify(props.operation?.after_action_attendance ?? []),
    JSON.stringify(props.operation?.after_action_no_show ?? []),
    JSON.stringify(props.operation?.after_action_signed_off_early ?? []),
    JSON.stringify(props.operation?.after_action_excused ?? []),
  ],
  () => {
    const nextSignature = currentAarSignature()
    const storedDraft = aarDraftStore.get(aarDraftKey())

    if (storedDraft?.signature === nextSignature) {
      reportDraft.value = storedDraft.reportDraft ?? reportDraft.value
      attendanceDraft.value = canEditAttendance.value ? [...storedDraft.attendanceDraft] : attendanceUserIds.value
      noShowDraft.value = canEditAttendance.value ? [...storedDraft.noShowDraft] : noShowUserIds.value
      signedOffEarlyDraft.value = canEditAttendance.value ? [...storedDraft.signedOffEarlyDraft] : signedOffEarlyUserIds.value
      excusedDraft.value = canEditAttendance.value ? [...storedDraft.excusedDraft] : excusedUserIds.value
      return
    }

    const existingReport = String(props.operation?.after_action_report ?? '')

    reportDraft.value = existingReport.trim() || props.operation?.after_action_report_updated_at || !props.canManage
      ? existingReport
      : defaultReportTemplate(props.operation?.completion_outcome)

    attendanceDraft.value = attendanceUserIds.value
    noShowDraft.value = noShowUserIds.value
    signedOffEarlyDraft.value = signedOffEarlyUserIds.value
    excusedDraft.value = excusedUserIds.value
    persistAarDraft(nextSignature)
  },
  { immediate: true }
)

watch(
  () => [
    reportDraft.value,
    JSON.stringify(attendanceDraft.value),
    JSON.stringify(noShowDraft.value),
    JSON.stringify(signedOffEarlyDraft.value),
    JSON.stringify(excusedDraft.value),
  ],
  () => {
    persistAarDraft()
  }
)

watch(
  () => [
    props.operation?.id,
    JSON.stringify(attendanceDraft.value),
    JSON.stringify(props.verifiedMembers ?? []),
    JSON.stringify(props.operation?.after_action_attendance ?? []),
    canEditAttendance.value,
  ],
  () => {
    emit('attendance-draft-change', (canEditAttendance.value ? attendanceDraft.value : attendanceUserIds.value)
      .map((userId) => attendanceUser(userId))
      .filter(Boolean))
  },
  { immediate: true }
)

watch(attendanceLocked, (locked) => {
  if (!locked) return
  // A finalized settlement must not keep using attendance edits that were never saved.
  for (const { draft, saved } of attendanceGroups) draft.value = [...saved.value]
  addingMember.value = false
}, { immediate: true })

function memberName(user) {
  return user?.rsi_handle ?? user?.discord_name ?? user?.name ?? `User #${user?.id ?? 'Unknown'}`
}

function memberAvatar(user) {
  return user?.discord_avatar ?? null
}

function memberInitial(user) {
  return String(memberName(user)).slice(0, 1).toUpperCase()
}

function attendanceUser(userId) {
  return signedUpUserLookup.value.get(Number(userId))
    ?? attendanceLookup.value.get(Number(userId))
    ?? (props.verifiedMembers ?? []).find(user => Number(user.id) === Number(userId))
    ?? null
}

function matchesMember(user, search) {
  return !search || [user?.rsi_handle, user?.discord_name, user?.name, user?.id]
    .filter(Boolean).join(' ').toLowerCase().includes(search)
}

function setAttendanceStatus(userId, key) {
  if (!canEditAttendance.value || saving.value) return

  const id = Number(userId)
  const target = attendanceGroupByKey.get(key)
  if (!target && key !== unrecorded.key) return
  if (!verifiedMemberIds.value.has(id) && key !== unrecorded.key) return
  if (target && key !== 'attended' && !signedUpUserLookup.value.has(id)) return
  if ((recordedStatuses.value.get(id)?.key ?? unrecorded.key) === key) return

  for (const { draft } of attendanceGroups) draft.value = draft.value.filter(existingId => Number(existingId) !== id)
  if (target) target.draft.value = [...target.draft.value, id]
  saveError.value = ''
}

function statusOptions(row) {
  return [unrecorded, ...attendanceGroups].map(({ key, label }) => ({
    value: key,
    label,
    disabled: key !== unrecorded.key && (!verifiedMemberIds.value.has(row.id) || (key !== 'attended' && !row.signedUp)),
  }))
}

function addMember(userId) {
  setAttendanceStatus(userId, 'attended')
  rosterFilter.value = 'all'
  rosterSearch.value = ''
  memberSearch.value = ''
  addingMember.value = false
}

function saveAfterActionReport() {
  if (!props.operation?.id || saving.value || !props.canManage || !hasChanges.value) return

  saving.value = true
  saveError.value = ''

  router.put(route('operations.aar.update', props.operation.id, Ziggy), {
    after_action_report: reportDraft.value,
    attendance_user_ids: canEditAttendance.value ? attendanceDraft.value : attendanceUserIds.value,
    no_show_user_ids: canEditAttendance.value ? noShowDraft.value : noShowUserIds.value,
    signed_off_early_user_ids: canEditAttendance.value ? signedOffEarlyDraft.value : signedOffEarlyUserIds.value,
    excused_user_ids: canEditAttendance.value ? excusedDraft.value : excusedUserIds.value,
  }, {
    preserveScroll: true,
    preserveState: true,
    only: props.reloadOnly,
    onError: (errors) => {
      const firstError = Object.values(errors ?? {})[0]
      const message = Array.isArray(firstError) ? firstError[0] : firstError

      saveError.value = message ?? 'Failed to update the After Action Report.'
    },
    onFinish: () => {
      saving.value = false
    },
  })
}
</script>

<template>
  <section
    v-if="operation.status === 'completed'"
    class="@container rounded-md border border-white/[0.08] hz-surface-welcome"
    aria-label="After Action Report"
  >
    <header class="flex flex-wrap items-start justify-between gap-3 border-b border-white/[0.08] px-4 py-4 md:px-5">
      <div class="min-w-0">
        <h3 :class="compact ? 'text-base font-bold text-horizon-white' : 'hz-title-lg'">After Action Report</h3>
        <p v-if="updatedAtLabel" class="mt-1 text-xs text-text-secondary">Updated {{ updatedAtLabel }}</p>
      </div>
      <HorizonBadge :variant="operation.completion_outcome === 'success' ? 'success' : operation.completion_outcome === 'failed' ? 'danger' : 'muted'">
        {{ operation.completion_outcome === 'success' ? 'Success' : operation.completion_outcome === 'failed' ? 'Failed' : 'Completed' }}
      </HorizonBadge>
    </header>

    <div class="grid items-start gap-5 p-4 md:p-5 @min-[64rem]:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]">
      <section aria-label="Written report" class="min-w-0">
        <h4 class="text-sm font-bold text-horizon-white">Written Report</h4>
        <HorizonInput
          v-if="canManage"
          v-model="reportDraft"
          type="textarea"
          rows="12"
          aria-label="Written report"
          class="mt-3 min-h-64 resize-y"
          placeholder="Write the outcome, lessons learned, and follow-up actions..."
          :disabled="saving"
        />
        <p v-else-if="operation.after_action_report" class="mt-3 whitespace-pre-wrap break-words text-sm leading-relaxed text-text-secondary">
          {{ operation.after_action_report }}
        </p>
        <p v-else class="mt-3 rounded-md border border-dashed border-white/15 p-3 text-sm text-text-secondary">
          No report has been written yet.
        </p>
      </section>

      <section aria-label="Attendance" class="min-w-0 border-t border-white/[0.08] pt-4 @min-[64rem]:border-t-0 @min-[64rem]:border-l @min-[64rem]:pt-0 @min-[64rem]:pl-5">
        <div class="flex flex-wrap items-start justify-between gap-2">
          <div>
            <h4 class="text-sm font-bold text-horizon-white">Attendance</h4>
            <p class="mt-1 text-xs text-text-secondary">{{ signedUpUsers.length }} signed up</p>
          </div>
          <HorizonButton
            v-if="canEditAttendance"
            type="button"
            variant="outline"
            size="xs"
            :aria-expanded="addingMember"
            :disabled="saving"
            @click="addingMember = !addingMember"
          >
            {{ addingMember ? 'Close member search' : 'Add verified member' }}
          </HorizonButton>
        </div>
        <p v-if="attendanceLocked" class="mt-3 rounded-md border border-emerald-300/20 bg-emerald-300/8 px-3 py-2 text-xs text-text-secondary">
          Attendance is locked because the settlement has been finalized. The written report can still be updated by an authorized editor.
        </p>

        <div v-if="canEditAttendance && addingMember" class="mt-3 rounded-md border border-white/[0.08] bg-white/[0.025] p-3">
          <HorizonInput v-model="memberSearch" type="search" aria-label="Find a verified member" placeholder="Search verified members..." :disabled="saving" />
          <p v-if="!memberSearch.trim()" class="mt-2 text-xs text-text-secondary">Use this to record someone who attended without signing up.</p>
          <ul v-else-if="additionalMembers.length" class="mt-2 divide-y divide-white/[0.06]">
            <li v-for="member in additionalMembers" :key="member.id" class="flex items-center justify-between gap-2 py-1">
              <span class="min-w-0 break-words text-sm text-horizon-white">{{ memberName(member) }}</span>
              <HorizonButton type="button" variant="ghost" size="xs" :aria-label="`Add ${memberName(member)} as attended`" :disabled="saving" @click="addMember(member.id)">
                Add
              </HorizonButton>
            </li>
          </ul>
          <p v-else class="mt-2 text-xs text-text-secondary">No additional verified members match.</p>
        </div>

        <div class="mt-3 flex flex-wrap gap-1.5" role="group" aria-label="Filter attendance">
          <HorizonButton
            v-for="filter in rosterFilters"
            :key="filter.key"
            type="button"
            size="xs"
            :variant="filter.key === rosterFilter ? 'primary' : 'ghost'"
            :aria-pressed="filter.key === rosterFilter"
            @click="rosterFilter = filter.key"
          >
            {{ filter.label }} <span class="ml-1 tabular-nums">{{ rosterCounts[filter.key] ?? 0 }}</span>
          </HorizonButton>
        </div>
        <HorizonInput v-model="rosterSearch" type="search" aria-label="Search attendance roster" placeholder="Search roster..." class="mt-3" />

        <ul v-if="filteredRoster.length" class="mt-3 divide-y divide-white/[0.06] rounded-md border border-white/[0.08]">
          <li v-for="row in filteredRoster" :key="row.id" class="flex flex-wrap items-center justify-between gap-x-2 gap-y-1 px-3 py-2">
            <div class="flex min-w-0 flex-1 items-center gap-2">
              <img v-if="memberAvatar(row.user)" :src="memberAvatar(row.user)" alt="" class="h-7 w-7 shrink-0 rounded-md object-cover" loading="lazy" />
              <span v-else aria-hidden="true" class="hz-shell-avatar flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-xs font-bold">{{ memberInitial(row.user) }}</span>
              <div class="min-w-0">
                <div class="break-words text-sm font-semibold text-horizon-white">{{ memberName(row.user) }}</div>
                <div v-if="!row.signedUp" class="text-xs text-text-muted">Added later</div>
              </div>
            </div>

            <HorizonSelect
              v-if="canEditAttendance && (verifiedMemberIds.has(row.id) || row.status.key !== unrecorded.key)"
              :model-value="row.status.key"
              :options="statusOptions(row)"
              :aria-label="`Attendance for ${memberName(row.user)}`"
              :disabled="saving"
              size="sm"
              class="w-40 max-w-full"
              @update:model-value="setAttendanceStatus(row.id, $event)"
            />
            <HorizonBadge v-else :variant="row.status.variant" size="xs">{{ row.status.label }}</HorizonBadge>
          </li>
        </ul>
        <p v-else class="mt-3 rounded-md border border-dashed border-white/15 p-3 text-sm text-text-secondary">
          {{ rosterRows.length ? 'No members match this view.' : 'No participants have been recorded yet.' }}
        </p>
      </section>
    </div>

    <footer v-if="canManage" class="flex flex-wrap items-center justify-between gap-3 rounded-b-md border-t border-white/[0.08] bg-white/[0.025] px-4 py-3 md:px-5">
      <p class="text-xs text-text-secondary" role="status">{{ hasChanges ? 'Unsaved changes' : 'All changes saved' }}</p>
      <HorizonButton type="button" size="sm" :disabled="saving || !hasChanges" @click="saveAfterActionReport">
        {{ saving ? 'Saving...' : 'Save AAR' }}
      </HorizonButton>
      <p v-if="saveError" class="w-full text-sm text-red-300" role="alert">{{ saveError }}</p>
    </footer>
  </section>
</template>
