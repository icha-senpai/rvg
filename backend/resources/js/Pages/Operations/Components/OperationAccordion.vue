<script setup>
import { computed } from 'vue'

import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import { getHighestOrgRoleSlug, getOrgRoleColor } from '@/roleColors'

const emit = defineEmits(['view'])

const props = defineProps({
  operation: {
    type: Object,
    required: true,
  },
})

const operationKind = computed(() => {
  return props.operation?.operation_type ?? props.operation?.operation_kind ?? 'operation'
})

const displayTitle = computed(() => {
  const title = props.operation?.title ?? 'Untitled Operation'
  const prefix = operationTitlePrefix(operationKind.value)

  return prefix ? `${prefix}: ${title}` : title
})

const isJoinedByMe = computed(() => {
  const op = props.operation
  if (!op) return false

  if (typeof op.joined_by_me === 'boolean') return op.joined_by_me
  return Number(op.joined_by_me ?? 0) > 0
})

const joinedCount = computed(() => {
  const op = props.operation
  if (!op) return 0

  if (typeof op.participants_count === 'number') return op.participants_count
  if (Array.isArray(op.participants)) return op.participants.length

  return 0
})

const creatorName = computed(() => {
  return props.operation?.creator?.rsi_handle
    ?? props.operation?.creator?.display_name
    ?? props.operation?.creator?.name
    ?? 'TBD'
})

const creatorAvatar = computed(() => {
  return props.operation?.creator?.discord_avatar
    ?? props.operation?.creator?.avatar
    ?? null
})

const creatorInitial = computed(() => {
  return String(creatorName.value ?? 'M').slice(0, 1).toUpperCase()
})

const creatorColor = computed(() => {
  const creator = props.operation?.creator ?? null
  const slug = getHighestOrgRoleSlug(creator?.roles, creator?.rank)

  return getOrgRoleColor(slug)
})

const branchLogoSrc = computed(() => {
  const branch = props.operation?.branch ?? ''

  switch (branch) {
    case 'defence': return '/images/Horizon_Defence_Logo.png'
    case 'frontiers': return '/images/Horizon_Frontiers_Logo.png'
    case 'industries': return '/images/Horizon_Industries_logo.png'
    case 'lifelines': return '/images/Horizon_Lifeline_logo.png'
    default: return null
  }
})

const startsAt = computed(() => toDate(props.operation?.starts_at))

const deadline = computed(() => toDate(props.operation.rsvp_deadline))
const signupsClosed = computed(() => {
  const now = Date.now()
  return props.operation.status !== 'published'
    || (startsAt.value && startsAt.value.getTime() <= now)
    || (deadline.value && deadline.value.getTime() <= now)
})

function viewOperation() {
  emit('view', props.operation)
}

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

function branchLabel(branch) {
  switch (branch) {
    case 'industries': return 'Industries'
    case 'defence': return 'Defence'
    case 'frontiers': return 'Frontiers'
    case 'lifelines': return 'Lifelines'
    default: return formatTitle(branch)
  }
}

function formatTitle(value) {
  const raw = String(value ?? '').trim()
  if (!raw) return ''

  return raw
    .replace(/[_-]+/g, ' ')
    .split(' ')
    .map((word) => word ? word.charAt(0).toUpperCase() + word.slice(1) : '')
    .join(' ')
}

function formatLocal(dt) {
  if (!dt) return 'TBD'

  const d = toDate(dt)
  if (!d) return 'TBD'

  const date = new Intl.DateTimeFormat('en-GB', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }).format(d)

  const timeParts = new Intl.DateTimeFormat('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).formatToParts(d)

  const hour = timeParts.find((p) => p.type === 'hour')?.value
  const minute = timeParts.find((p) => p.type === 'minute')?.value
  const dayPeriod = (timeParts.find((p) => p.type === 'dayPeriod')?.value ?? '').toLowerCase()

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
</script>

<template>
  <article class="grid gap-3 px-4 py-3.5 md:px-5 lg:grid-cols-[minmax(0,1fr)_minmax(11rem,0.55fr)_auto] lg:items-center">
    <div class="min-w-0">
      <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-text-muted">
        <span>{{ operationKindLabel(operationKind) }}</span>
        <span v-if="operation.branch" class="inline-flex items-center gap-1">
          <img v-if="branchLogoSrc" :src="branchLogoSrc" alt="" class="size-4 object-contain" loading="lazy" />
          {{ branchLabel(operation.branch) }}
        </span>
        <HorizonBadge v-if="operation.visibility && operation.visibility !== 'open'" size="xs" variant="muted">
          {{ formatTitle(operation.visibility) }}
        </HorizonBadge>
      </div>
      <h3 class="mt-1 break-words text-base font-bold text-horizon-white">{{ displayTitle }}</h3>
      <p v-if="operation.description" class="mt-1 line-clamp-2 break-words text-xs leading-relaxed text-text-secondary">{{ operation.description }}</p>
    </div>

    <div class="min-w-0 space-y-1 text-xs text-text-secondary">
      <p v-if="startsAt" class="font-semibold text-horizon-white">
        <template v-if="operation.status === 'in_progress'">Scheduled: </template><time :datetime="startsAt.toISOString()">{{ formatLocal(operation.starts_at) }}</time>
      </p>
      <p v-else>Start time not set</p>
      <p v-if="deadline && !signupsClosed">
        Sign-ups close <time :datetime="deadline.toISOString()">{{ formatLocal(operation.rsvp_deadline) }}</time>
      </p>
      <p class="flex flex-wrap items-center gap-1.5">
        <img v-if="creatorAvatar" :src="creatorAvatar" alt="" class="size-5 shrink-0 rounded-md object-cover" loading="lazy" />
        <span v-else aria-hidden="true" class="grid size-5 shrink-0 place-items-center rounded-md bg-white/[0.06] text-[10px] font-bold">{{ creatorInitial }}</span>
        <span class="break-words" :style="{ color: creatorColor }">{{ creatorName }}</span>
        <span>&middot; {{ joinedCount }} joined</span>
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2 lg:justify-end">
      <HorizonBadge v-if="isJoinedByMe" variant="success" size="xs">You're Signed Up</HorizonBadge>
      <HorizonBadge v-else :variant="signupsClosed ? 'muted' : 'info'" size="xs">
        {{ signupsClosed ? 'Sign-ups Closed' : 'Sign-ups Open' }}
      </HorizonBadge>
      <HorizonButton size="sm" :variant="signupsClosed && !isJoinedByMe ? 'ghost' : 'primary'" @click="viewOperation">
        {{ isJoinedByMe && !signupsClosed ? 'View Sign-up' : 'View Operation' }}
      </HorizonButton>
    </div>
  </article>
</template>
