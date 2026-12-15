<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { router, usePage } from '@inertiajs/vue3'

import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonAlert from '@/Components/HorizonAlert.vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import { isAdmiralPlus } from '@/auth'
import { extractFirstErrorMessage as extractSharedErrorMessage } from '@/errors'

import { getHighestOrgRoleSlug, getOrgRoleColor } from '@/roleColors'

const page = usePage()

const inertiaUser = computed(() => page.props?.auth?.user ?? null)
const profileUser = computed(() => page.props?.profileUser ?? null)
const favoriteShipReferences = computed(() => Array.isArray(page.props?.favoriteShipOptions) ? page.props.favoriteShipOptions : [])
const favoriteItemReferences = computed(() => Array.isArray(page.props?.favoriteItemOptions) ? page.props.favoriteItemOptions : [])
const isViewingOwnProfile = computed(() => {
  const authedId = inertiaUser.value?.id
  const targetId = (profileUser.value ?? inertiaUser.value)?.id
  if (!authedId || !targetId) return true
  return Number(authedId) === Number(targetId)
})
const canEditProfile = computed(() => isViewingOwnProfile.value)

const me = ref(profileUser.value ?? inertiaUser.value)
const errorMessage = ref(null)
const promotionErrorMessage = ref(null)

const isEditing = ref(false)
const editorRoot = ref(null)
const isSaving = ref(false)
const isSubmittingPromotion = ref(false)
const isCancellingPromotion = ref(false)
const isDemotingMember = ref(false)
const cancelPromotionDialog = ref(null)
const demoteMemberDialog = ref(null)
const isPromotionWorkflowOpen = ref(false)
const isPromotionConfirmOpen = ref(false)
const selectedPromotionBranchRoleId = ref('')
const profileEditorSections = [
  { key: 'identity', label: 'Identity' },
  { key: 'roles', label: 'Roles & Experience' },
  { key: 'availability', label: 'Availability' },
  { key: 'ships', label: 'Ships' },
  { key: 'items', label: 'Items' },
]
const experienceAreas = [
  { key: 'space_combat', label: 'Space Combat' },
  { key: 'ground_combat', label: 'Ground Combat' },
  { key: 'logistics_support', label: 'Logistics / Support' },
  { key: 'medical', label: 'Medical' },
]

function jumpToProfileSection(key) {
  const section = editorRoot.value?.querySelector(`[data-profile-editor="${key}"]`)
  section?.focus({ preventScroll: true })
  section?.scrollIntoView({ block: 'start' })
}

const form = ref({
  bio: '',
  timezone: '',
  region: '',
  availability_status: '',
  loa_note: '',
  favorite_ships: [],
  favorite_guns: [],
  callsign: '',
  primary_role: '',
  secondary_role: '',
  preferred_gameplay_style: '',
  typical_op_commitment: '',
  experience_ratings: {
    space_combat: null,
    ground_combat: null,
    logistics_support: null,
    medical: null,
  },
})

const roleOptions = [
  { label: 'Not set', value: '' },
  { label: 'Space Combat', value: 'space_combat' },
  { label: 'Ground Combat', value: 'ground_combat' },
  { label: 'Logistics / Support', value: 'logistics_support' },
  { label: 'Medical', value: 'medical' },
]

const gameplayStyleOptions = [
  { label: 'Not set', value: '' },
  { label: 'Tactical / Milsim', value: 'tactical/milsim' },
  { label: 'Casual / Chill', value: 'casual/chill' },
  { label: 'RP / RP-leaning', value: 'rp/rp-leaning' },
  { label: 'Training / Mentor', value: 'training/mentor' },
  { label: "Point me at them and I'll fire", value: "point me at them and i'll fire" },
]

const opCommitmentOptions = [
  { label: 'Not set', value: '' },
  { label: 'Full', value: 'full' },
  { label: 'Partial', value: 'partial' },
  { label: 'Flexible', value: 'flexible' },
]

const regionOptions = [
  { label: 'EU', value: 'EU' },
  { label: 'US', value: 'US' },
  { label: 'APAC', value: 'APAC' },
]

const fallbackTimezoneValues = [
  'UTC',
  'America/Chicago',
  'America/Denver',
  'America/Los_Angeles',
  'America/New_York',
  'America/Phoenix',
  'America/Toronto',
  'Asia/Dubai',
  'Asia/Hong_Kong',
  'Asia/Kolkata',
  'Asia/Singapore',
  'Asia/Tokyo',
  'Australia/Adelaide',
  'Australia/Brisbane',
  'Australia/Melbourne',
  'Australia/Perth',
  'Australia/Sydney',
  'Europe/Amsterdam',
  'Europe/Berlin',
  'Europe/London',
  'Europe/Madrid',
  'Europe/Paris',
]

function timezoneOffsetLabel(value) {
  try {
    const formatter = new Intl.DateTimeFormat('en-US', {
      timeZone: value,
      timeZoneName: 'shortOffset',
    })

    const offsetPart = formatter.formatToParts(new Date()).find(part => part.type === 'timeZoneName')?.value

    if (!offsetPart) {
      return null
    }

    if (offsetPart === 'GMT' || offsetPart === 'UTC') {
      return 'UTC+0'
    }

    return offsetPart.replace(/^GMT/, 'UTC')
  } catch {
    return null
  }
}

function formatTimezoneOptionLabel(value) {
  const offset = timezoneOffsetLabel(value)

  return offset ? `${value} (${offset})` : value
}

const timezoneOptions = computed(() => {
  const values = typeof Intl !== 'undefined' && typeof Intl.supportedValuesOf === 'function'
    ? Intl.supportedValuesOf('timeZone')
    : fallbackTimezoneValues

  const uniqueValues = Array.from(new Set([
    ...values,
    form.value.timezone,
    me.value?.timezone,
  ].filter(Boolean)))

  return uniqueValues.map(value => ({
    label: formatTimezoneOptionLabel(value),
    value,
  }))
})

const favoriteShipSearch = ref('')
const favoriteItemSearch = ref('')

const favoriteShipOptions = computed(() => {
  const groupedOptions = new Map()

  favoriteShipReferences.value.forEach(ship => {
    const name = String(ship?.name ?? '').trim()
    if (!name) return

    const label = String(ship?.type ?? '').trim() || 'Other'
    const current = groupedOptions.get(label) ?? []

    if (!current.includes(name)) {
      current.push(name)
    }

    groupedOptions.set(label, current)
  })

  return Array.from(groupedOptions.entries())
    .map(([label, options]) => ({
      label,
      options: options.sort((left, right) => left.localeCompare(right)),
    }))
    .sort((left, right) => left.label.localeCompare(right.label))
})

const favoriteItemOptions = computed(() => {
  const groupedOptions = new Map()

  favoriteItemReferences.value.forEach(item => {
    const name = String(item?.name ?? '').trim()
    if (!name) return

    const label = String(item?.type ?? '').trim() || 'Other'
    const current = groupedOptions.get(label) ?? []

    if (!current.includes(name)) {
      current.push(name)
    }

    groupedOptions.set(label, current)
  })

  return Array.from(groupedOptions.entries())
    .map(([label, options]) => ({
      label,
      options: options.sort((left, right) => left.localeCompare(right)),
    }))
    .sort((left, right) => left.label.localeCompare(right.label))
})

const displayName = computed(() => {
  const u = me.value
  return u?.rsi_handle ?? u?.discord_name ?? u?.name ?? 'Member'
})

const displayedSquadrons = computed(() => {
  return Array.isArray(me.value?.squadrons) ? me.value.squadrons : []
})

const rankName = computed(() => {
  const u = me.value
  return u?.rank_name ?? u?.rank ?? 'Unknown'
})

const rolesLabel = computed(() => {
  const roles = me.value?.roles ?? []
  if (!roles.length) return 'None'
  return roles.map(r => r?.name ?? r?.slug).filter(Boolean).join(', ')
})

const displayNameColor = computed(() => {
  const u = me.value ?? {}
  const slug = getHighestOrgRoleSlug(u?.roles, u?.rank)
  return getOrgRoleColor(slug)
})

function parseHexColor(hex) {
  const normalized = String(hex ?? '').trim()
  if (!/^#?[0-9a-f]{6}$/i.test(normalized)) return null

  const value = normalized.startsWith('#') ? normalized.slice(1) : normalized

  return {
    r: Number.parseInt(value.slice(0, 2), 16),
    g: Number.parseInt(value.slice(2, 4), 16),
    b: Number.parseInt(value.slice(4, 6), 16),
  }
}

function getReadableButtonTextColor(hex) {
  const rgb = parseHexColor(hex)
  if (!rgb) return '#f8fafc'

  const brightness = ((rgb.r * 299) + (rgb.g * 587) + (rgb.b * 114)) / 1000

  return brightness >= 170 ? '#08111f' : '#f8fafc'
}

const canViewRestrictedOperationStats = computed(() => {
  return isAdmiralPlus(inertiaUser.value)
})

function normalizeProfileArray(value) {
  if (!Array.isArray(value)) return []

  return value
    .map(item => String(item ?? '').trim())
    .filter(Boolean)
}

const loadoutGroups = computed(() => [
  { key: 'ships', label: 'Favorite Ships', items: normalizeProfileArray(me.value?.favorite_ships) },
  { key: 'items', label: 'Favorite Items', items: normalizeProfileArray(me.value?.favorite_guns) },
])

const primaryRoleLabel = computed(() => {
  const value = me.value?.primary_role
  const found = roleOptions.find(o => o.value === value)
  return found?.label ?? (value || 'Not set')
})

const secondaryRoleLabel = computed(() => {
  const value = me.value?.secondary_role
  const found = roleOptions.find(o => o.value === value)
  return found?.label ?? (value || 'Not set')
})

const gameplayStyleLabel = computed(() => {
  const value = me.value?.preferred_gameplay_style
  const found = gameplayStyleOptions.find(o => o.value === value)
  return found?.label ?? (value || 'Not set')
})

const opCommitmentLabel = computed(() => {
  const value = me.value?.typical_op_commitment
  const found = opCommitmentOptions.find(o => o.value === value)
  return found?.label ?? (value || 'Not set')
})

const experienceRatings = computed(() => {
  const incoming = me.value?.experience_ratings
  return normalizeExperienceRatings(incoming)
})
const readinessFacts = computed(() => [
  { label: 'Primary Role', value: primaryRoleLabel.value },
  { label: 'Secondary Role', value: secondaryRoleLabel.value },
  { label: 'Gameplay Style', value: gameplayStyleLabel.value },
  { label: 'Operation Commitment', value: opCommitmentLabel.value },
])
const availabilityFacts = computed(() => [
  { label: 'Availability', value: me.value?.availability_status },
  { label: 'Region', value: me.value?.region },
  { label: 'Timezone', value: me.value?.timezone ? formatTimezoneOptionLabel(me.value.timezone) : '' },
])
const operationRecordGroups = [
  { label: 'Command', stats: { created: 'Created', success: 'Succeeded', failed: 'Failed', canceled: 'Canceled' } },
  { label: 'Attendance', stats: { joined: 'Joined', completed: 'Completed', noShow: 'No-show', excused: 'Excused', leftEarly: 'Left Early' } },
]

function toggleFavoriteShip(ship) {
  const current = Array.isArray(form.value.favorite_ships) ? form.value.favorite_ships : []
  if (current.includes(ship)) {
    form.value.favorite_ships = current.filter(s => s !== ship)
    return
  }

  form.value.favorite_ships = [...current, ship]
}

function removeFavoriteShip(ship) {
  const current = Array.isArray(form.value.favorite_ships) ? form.value.favorite_ships : []
  form.value.favorite_ships = current.filter(s => s !== ship)
}

function toggleFavoriteItem(item) {
  const current = Array.isArray(form.value.favorite_guns) ? form.value.favorite_guns : []
  if (current.includes(item)) {
    form.value.favorite_guns = current.filter(entry => entry !== item)
    return
  }

  form.value.favorite_guns = [...current, item]
}

function removeFavoriteItem(item) {
  const current = Array.isArray(form.value.favorite_guns) ? form.value.favorite_guns : []
  form.value.favorite_guns = current.filter(entry => entry !== item)
}

const filteredFavoriteShipOptions = computed(() => {
  const query = String(favoriteShipSearch.value ?? '').trim().toLowerCase()
  if (!query) return favoriteShipOptions.value

  return favoriteShipOptions.value
    .map(group => {
      const options = (group.options ?? []).filter(ship => String(ship).toLowerCase().includes(query))
      return { ...group, options }
    })
    .filter(group => group.options.length)
})

const filteredFavoriteItemOptions = computed(() => {
  const query = String(favoriteItemSearch.value ?? '').trim().toLowerCase()
  if (!query) return favoriteItemOptions.value

  return favoriteItemOptions.value
    .map(group => {
      const options = (group.options ?? []).filter(item => String(item).toLowerCase().includes(query))
      return { ...group, options }
    })
    .filter(group => group.options.length)
})

function setExperienceRating(key, value) {
  form.value.experience_ratings = {
    ...(form.value.experience_ratings ?? {}),
    [key]: value,
  }
}

function normalizeExperienceRatings(source) {
  const incoming = source && typeof source === 'object' ? source : {}

  return {
    space_combat: incoming.space_combat ?? null,
    ground_combat: incoming.ground_combat ?? null,
    logistics_support: incoming.logistics_support ?? null,
    medical: incoming.medical ?? null,
  }
}

const operationsStats = computed(() => {
  const u = me.value ?? {}
  return {
    created: u?.operations_created_count ?? 0,
    canceled: u?.operations_canceled_count ?? 0,
    success: u?.operations_success_count ?? 0,
    failed: u?.operations_failed_count ?? 0,
    joined: u?.operations_joined_count ?? 0,
    completed: u?.operations_completed_count ?? 0,
    noShow: u?.operations_no_show_count ?? 0,
    excused: u?.operations_excused_count ?? 0,
    leftEarly: u?.operations_left_early_count ?? 0,
  }
})

const promotionPanel = computed(() => me.value?.promotion ?? null)
const activePromotionOffer = computed(() => promotionPanel.value?.active_offer ?? null)
const nextPromotionRankSlug = computed(() => promotionPanel.value?.next_rank?.slug ?? null)
const nextPromotionRankColor = computed(() => getOrgRoleColor(nextPromotionRankSlug.value))
const promotionActionButtonStyle = computed(() => {
  const color = nextPromotionRankColor.value
  const rgb = parseHexColor(color)

  if (!color || !rgb) {
    return null
  }

  return {
    backgroundColor: color,
    borderColor: color,
    color: getReadableButtonTextColor(color),
    boxShadow: `0 10px 24px rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.28)`,
  }
})

const selectedPromotionBranch = computed(() => {
  const options = promotionPanel.value?.allowed_branch_roles ?? []
  return options.find(option => option.id === selectedPromotionBranchRoleId.value) ?? null
})
const canOpenPromotionConfirm = computed(() => {
  return Boolean(
    promotionPanel.value?.can_create
    && selectedPromotionBranch.value
    && promotionBasePath.value
  )
})
const promotionBasePath = computed(() => {
  const handle = me.value?.rsi_handle
  if (!handle) return null
  return `/portal/user/${encodeURIComponent(handle)}`
})

function extractFirstErrorMessage(errors, fallback) {
  return extractSharedErrorMessage(errors, fallback)
}

function seedFormFromUser(user) {
  form.value = {
    bio: user?.bio ?? '',
    timezone: user?.timezone ?? '',
    region: user?.region ?? '',
    availability_status: user?.availability_status ?? '',
    loa_note: user?.loa_note ?? '',
    favorite_ships: Array.isArray(user?.favorite_ships) ? user.favorite_ships : [],
    favorite_guns: Array.isArray(user?.favorite_guns) ? user.favorite_guns : [],
    callsign: user?.callsign ?? '',
    primary_role: user?.primary_role ?? '',
    secondary_role: user?.secondary_role ?? '',
    preferred_gameplay_style: user?.preferred_gameplay_style ?? '',
    typical_op_commitment: user?.typical_op_commitment ?? '',
    experience_ratings: normalizeExperienceRatings(user?.experience_ratings),
  }
}

async function saveProfile() {
  if (!canEditProfile.value || isSaving.value) return
  isSaving.value = true
  errorMessage.value = null

  router.put(route('me.update'), {
      bio: form.value.bio,
      timezone: form.value.timezone,
      region: form.value.region,
      availability_status: form.value.availability_status,
      loa_note: form.value.loa_note,
      favorite_ships: form.value.favorite_ships,
      favorite_guns: form.value.favorite_guns,
      callsign: form.value.callsign,
      primary_role: form.value.primary_role,
      secondary_role: form.value.secondary_role,
      preferred_gameplay_style: form.value.preferred_gameplay_style,
      typical_op_commitment: form.value.typical_op_commitment,
      experience_ratings: form.value.experience_ratings,
    }, {
      preserveScroll: true,
      onSuccess: (page) => {
        me.value = page?.props?.profileUser ?? page?.props?.auth?.user ?? me.value
        seedFormFromUser(me.value)
        isEditing.value = false
      },
      onError: async (errors) => {
        errorMessage.value = extractFirstErrorMessage(errors, 'Failed to save profile.')
        await nextTick()
        const alert = editorRoot.value?.querySelector('[role="alert"]')
        alert?.focus({ preventScroll: true })
        alert?.scrollIntoView({ block: 'nearest' })
      },
      onFinish: () => {
        isSaving.value = false
      },
    })
}

function startEdit() {
  if (!canEditProfile.value) return
  errorMessage.value = null
  seedFormFromUser(me.value ?? inertiaUser.value)
  favoriteShipSearch.value = ''
  favoriteItemSearch.value = ''
  isEditing.value = true
}

function cancelEdit() {
  if (isSaving.value) return
  errorMessage.value = null
  seedFormFromUser(me.value ?? inertiaUser.value)
  favoriteShipSearch.value = ''
  favoriteItemSearch.value = ''
  isEditing.value = false
}

function pageHasEditQuery() {
  const rawUrl = String(page.url ?? '')

  try {
    const resolved = new URL(rawUrl, window.location.origin)
    return resolved.searchParams.get('edit') === '1'
  } catch {
    return false
  }
}

function consumeEditQuery() {
  try {
    const resolved = new URL(window.location.href)

    if (!resolved.searchParams.has('edit')) {
      return
    }

    resolved.searchParams.delete('edit')
    const nextUrl = `${resolved.pathname}${resolved.search}${resolved.hash}`
    window.history.replaceState(window.history.state, '', nextUrl)
  } catch {
    // Best effort only.
  }
}

function maybeOpenEditorFromQuery() {
  if (!canEditProfile.value || isEditing.value || !pageHasEditQuery()) {
    return
  }

  startEdit()
  consumeEditQuery()
}

function applyUpdatedProfile(pagePayload) {
  me.value = pagePayload?.props?.profileUser ?? pagePayload?.props?.auth?.user ?? me.value
  selectedPromotionBranchRoleId.value = ''
}

function togglePromotionWorkflow() {
  isPromotionWorkflowOpen.value = !isPromotionWorkflowOpen.value

  if (!isPromotionWorkflowOpen.value) {
    isPromotionConfirmOpen.value = false
  }
}

function openPromotionConfirm() {
  if (!canOpenPromotionConfirm.value) return
  promotionErrorMessage.value = null
  isPromotionWorkflowOpen.value = true
  isPromotionConfirmOpen.value = true
}

function closePromotionConfirm() {
  if (isSubmittingPromotion.value) return
  isPromotionConfirmOpen.value = false
}

function submitPromotionOffer() {
  if (!canOpenPromotionConfirm.value || !promotionBasePath.value) return

  isSubmittingPromotion.value = true
  promotionErrorMessage.value = null

  router.post(`${promotionBasePath.value}/promotion-offers`, {
    branch_role_id: selectedPromotionBranchRoleId.value,
  }, {
    preserveScroll: true,
    onSuccess: (pagePayload) => {
      applyUpdatedProfile(pagePayload)
      isPromotionConfirmOpen.value = false
    },
    onError: (errors) => {
      promotionErrorMessage.value = extractFirstErrorMessage(errors, 'Failed to send promotion offer.')
    },
    onFinish: () => {
      isSubmittingPromotion.value = false
    },
  })
}

function cancelPromotionOffer() {
  if (!activePromotionOffer.value?.id || !promotionBasePath.value || isCancellingPromotion.value) return

  isCancellingPromotion.value = true
  promotionErrorMessage.value = null

  router.post(`${promotionBasePath.value}/promotion-offers/${activePromotionOffer.value.id}/cancel`, {}, {
    preserveScroll: true,
    onSuccess: (pagePayload) => {
      applyUpdatedProfile(pagePayload)
    },
    onError: (errors) => {
      promotionErrorMessage.value = extractFirstErrorMessage(errors, 'Failed to cancel promotion offer.')
    },
    onFinish: () => {
      isCancellingPromotion.value = false
    },
  })
}

function demoteProfileMember() {
  if (!promotionPanel.value?.can_demote || !promotionBasePath.value || isDemotingMember.value) return

  isDemotingMember.value = true
  promotionErrorMessage.value = null

  router.post(`${promotionBasePath.value}/demote`, {}, {
    preserveScroll: true,
    onSuccess: (pagePayload) => {
      applyUpdatedProfile(pagePayload)
    },
    onError: (errors) => {
      promotionErrorMessage.value = extractFirstErrorMessage(errors, 'Failed to demote this member.')
    },
    onFinish: () => {
      isDemotingMember.value = false
    },
  })
}

onMounted(() => {
  seedFormFromUser(me.value)
  maybeOpenEditorFromQuery()
})

watch(
  () => profileUser.value,
  (next) => {
    me.value = next ?? inertiaUser.value
    isEditing.value = false
    errorMessage.value = null
    promotionErrorMessage.value = null
    isPromotionWorkflowOpen.value = false
    isPromotionConfirmOpen.value = false
    selectedPromotionBranchRoleId.value = ''
    seedFormFromUser(me.value)
  }
)

watch(selectedPromotionBranchRoleId, () => {
  if (!isPromotionConfirmOpen.value) return
  promotionErrorMessage.value = null
})

watch(
  () => page.url,
  () => {
    maybeOpenEditorFromQuery()
  }
)
</script>

<template>
  <HorizonContainer class="py-6 md:py-8">
    <div class="mx-auto max-w-7xl space-y-4">
      <header class="hz-surface-welcome relative rounded-md border border-white/[0.08] p-4 sm:p-6">
        <div aria-hidden="true" class="pointer-events-none absolute inset-x-6 top-0 h-px bg-gradient-to-r from-[color:var(--horizon-sunset-blue)]/55 via-[color:var(--horizon-sunset-magenta)]/25 to-transparent"></div>
        <div class="flex flex-wrap items-start justify-between gap-4">
          <div class="flex min-w-0 flex-1 items-center gap-3 sm:gap-5">
            <img v-if="me?.discord_avatar" :src="me.discord_avatar" alt="" class="size-16 shrink-0 rounded-md border border-white/10 object-cover sm:size-24" />
            <div v-else aria-hidden="true" :style="{ color: displayNameColor }" class="hz-shell-avatar grid size-16 shrink-0 place-items-center rounded-md text-2xl font-black sm:size-24 sm:text-4xl">
              {{ String(displayName).slice(0, 1).toUpperCase() }}
            </div>
            <div class="min-w-0">
              <p class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">{{ canEditProfile ? 'My Profile' : 'Member Profile' }}</p>
              <h1 class="mt-1 break-words text-2xl font-black leading-tight text-horizon-white sm:text-4xl">{{ displayName }}</h1>
              <div class="mt-2 flex flex-wrap gap-1.5">
                <HorizonBadge variant="info">{{ rankName }}</HorizonBadge>
                <HorizonBadge v-if="me?.callsign" variant="muted" class="max-w-full break-all">Callsign: {{ me.callsign }}</HorizonBadge>
              </div>
            </div>
          </div>
          <HorizonButton v-if="canEditProfile" type="button" size="sm" @click="startEdit">Edit Profile</HorizonButton>
        </div>
        <p v-if="rolesLabel !== 'None'" class="mt-4 break-words border-t border-white/[0.08] pt-3 text-xs text-text-secondary">
          <span class="mr-2 font-semibold text-horizon-white">Organization Roles</span>{{ rolesLabel }}
        </p>
      </header>
      <HorizonAlert v-if="promotionErrorMessage" role="alert" variant="warning" title="Promotion" :message="promotionErrorMessage" />
      <section v-if="promotionPanel?.show_panel" aria-label="Promotion management" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:px-5">
          <h2 class="mb-3 text-sm font-bold text-horizon-white">Promotion Management</h2>
          <div class="flex flex-wrap items-center gap-3">
            <HorizonButton
              variant="primary"
              size="sm"
              :style="promotionActionButtonStyle"
              @click="togglePromotionWorkflow"
            >
              {{ promotionPanel?.next_rank?.label ? `Promote to ${promotionPanel.next_rank.label}` : 'Promote' }}
            </HorizonButton>

            <span
              v-if="activePromotionOffer"
              class="rounded-md border border-[color:var(--horizon-sunset-blue)]/20 bg-[color:var(--horizon-sunset-blue)]/10 px-3 py-1 text-xs font-semibold text-horizon-white"
            >
              Offer Active
            </span>
          </div>

          <div
            v-if="isPromotionWorkflowOpen"
            class="mt-4"
          >
            <div
              v-if="activePromotionOffer"
              class="rounded-md border border-[color:var(--horizon-sunset-blue)]/20 bg-white/[0.03] p-4"
            >
              <div class="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                    Pending Offer
                  </div>

                  <div class="mt-1 text-sm font-semibold text-horizon-white">
                    {{ activePromotionOffer.to_rank.label }} · {{ activePromotionOffer.branch_role_label || 'Branch pending' }}
                  </div>
                </div>

                <span class="rounded-md border border-white/[0.055] bg-white/[0.042] px-3 py-1 text-xs font-semibold text-[color:var(--horizon-text-primary)]">
                  {{ activePromotionOffer.state }}
                </span>
              </div>

              <div class="mt-4 space-y-2 text-sm text-text-secondary">
                <div>
                  Promoter:
                  <span class="text-horizon-white">{{ activePromotionOffer.promoter.name }}</span>
                </div>

                <div>
                  Expires:
                  <span class="text-horizon-white">{{ activePromotionOffer.expires_at_label }}</span>
                </div>
              </div>

              <div
                v-if="promotionPanel?.can_cancel"
                class="mt-4"
              >
                <HorizonButton
                  variant="ghost"
                  size="sm"
                  :disabled="isCancellingPromotion"
                  @click="cancelPromotionDialog?.show()"
                >
                  {{ isCancellingPromotion ? 'Cancelling…' : 'Cancel Offer' }}
                </HorizonButton>
              </div>
            </div>

            <div
              v-else
              class="flex flex-col gap-4 xl:flex-row xl:items-start"
            >
              <div class="rounded-md border border-white/[0.055] bg-white/[0.03] p-4">
                <div class="flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                      Promotion Step 1
                    </div>

                    <div class="mt-1 text-sm font-semibold text-horizon-white">
                      Choose branch or demote
                    </div>
                  </div>

                  <HorizonButton
                    variant="ghost"
                    size="sm"
                    @click="togglePromotionWorkflow"
                  >
                    Close
                  </HorizonButton>
                </div>

                <div
                  v-if="promotionPanel?.gating_reason"
                  class="mt-4 rounded-2xl border border-amber-300/20 bg-amber-300/5 p-3 text-sm text-amber-100"
                >
                  {{ promotionPanel.gating_reason }}
                </div>

                <div
                  v-if="promotionPanel?.can_create"
                  class="mt-4 space-y-3 rounded-md border border-[color:var(--horizon-sunset-blue)]/20 bg-white/[0.03] p-4"
                >
                  <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                    Select Branch
                  </div>

                  <HorizonInput
                    v-model="selectedPromotionBranchRoleId"
                    type="select"
                    label=""
                    :options="[
                      { label: 'Select branch role', value: '' },
                      ...(promotionPanel?.allowed_branch_roles ?? []).map(option => ({
                        label: option.label,
                        value: option.id,
                      })),
                    ]"
                  />

                  <HorizonButton
                    variant="primary"
                    size="sm"
                    :style="promotionActionButtonStyle"
                    :disabled="!canOpenPromotionConfirm || isSubmittingPromotion"
                    @click="openPromotionConfirm"
                  >
                    Review Offer
                  </HorizonButton>
                </div>

                <div
                  v-if="promotionPanel?.can_demote"
                  class="mt-4 rounded-md border border-red-300/20 bg-red-300/5 p-4"
                >
                  <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                    Demotion
                  </div>

                  <p class="mt-2 text-sm text-text-secondary">
                    Demotion is a direct action and always returns the member to Member.
                  </p>

                  <div class="mt-4">
                    <HorizonButton
                      variant="ghost"
                      size="sm"
                      :disabled="isDemotingMember"
                  @click="demoteMemberDialog?.show()"
                    >
                      {{ isDemotingMember ? 'Demoting…' : 'Demote to Member' }}
                    </HorizonButton>
                  </div>
                </div>
              </div>

              <div class="hidden items-center justify-center self-stretch px-1 text-[color:var(--horizon-text-secondary)] xl:flex">
                <span class="rounded-md border border-white/[0.055] bg-white/[0.03] px-3 py-2 text-lg font-black">›</span>
              </div>

              <div
                v-if="isPromotionConfirmOpen && promotionPanel?.next_rank"
                class="rounded-md border border-white/[0.055] bg-white/[0.03] p-4 xl:min-w-[22rem] xl:max-w-md"
              >
                <div class="flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                      Promotion Step 2
                    </div>

                    <div class="mt-1 text-sm font-semibold text-horizon-white">
                      Review and send
                    </div>
                  </div>

                  <HorizonButton
                    variant="ghost"
                    size="sm"
                    :disabled="isSubmittingPromotion"
                    @click="closePromotionConfirm"
                  >
                    Back
                  </HorizonButton>
                </div>

                <div class="mt-4 grid gap-3 sm:grid-cols-2 xl:grid-cols-1">
                  <div class="rounded-2xl border border-white/[0.055] bg-white/[0.03] p-4">
                    <div class="text-[11px] font-bold uppercase tracking-[0.16em] text-text-muted">
                      Current Rank
                    </div>
                    <div class="mt-2 text-sm font-semibold text-horizon-white">
                      {{ promotionPanel?.current_rank?.label || rankName }}
                    </div>
                  </div>

                  <div class="rounded-2xl border border-white/[0.055] bg-white/[0.03] p-4">
                    <div class="text-[11px] font-bold uppercase tracking-[0.16em] text-text-muted">
                      New Rank
                    </div>
                    <div class="mt-2 text-sm font-semibold text-horizon-white">
                      {{ promotionPanel.next_rank.label }}
                    </div>
                  </div>

                  <div class="rounded-2xl border border-white/[0.055] bg-white/[0.03] p-4">
                    <div class="text-[11px] font-bold uppercase tracking-[0.16em] text-text-muted">
                      Branch
                    </div>
                    <div class="mt-2 text-sm font-semibold text-horizon-white">
                      {{ selectedPromotionBranch?.label || 'Not selected' }}
                    </div>
                  </div>

                  <div class="rounded-2xl border border-white/[0.055] bg-white/[0.03] p-4">
                    <div class="text-[11px] font-bold uppercase tracking-[0.16em] text-text-muted">
                      Promoter
                    </div>
                    <div class="mt-2 text-sm font-semibold text-horizon-white">
                      {{ inertiaUser?.rsi_handle ?? inertiaUser?.discord_name ?? inertiaUser?.name ?? 'Unknown' }}
                    </div>
                  </div>
                </div>

                <div class="mt-4 rounded-2xl border border-[color:var(--horizon-sunset-blue)]/20 bg-white/[0.03] p-4 text-sm text-text-secondary">
                  This offer will remain active for {{ promotionPanel?.expiry_minutes || 240 }} minutes once sent.
                </div>

                <div class="mt-4 flex flex-wrap justify-end gap-2">
                  <HorizonButton
                    variant="primary"
                    size="sm"
                    :style="promotionActionButtonStyle"
                    :disabled="!canOpenPromotionConfirm || isSubmittingPromotion"
                    @click="submitPromotionOffer"
                  >
                    {{ isSubmittingPromotion ? 'Sending…' : 'Send Offer' }}
                  </HorizonButton>
                </div>
              </div>
            </div>
          </div>
      </section>
      <div class="grid items-start gap-4 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
        <div class="min-w-0 space-y-4">
          <section aria-label="About" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
            <h2 class="hz-title-lg">About</h2>
            <p class="mt-2 whitespace-pre-wrap break-words text-sm leading-6 text-text-secondary">{{ me?.bio || 'No bio added yet.' }}</p>
          </section>

          <section aria-label="Roles and experience" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
            <h2 class="hz-title-lg">Roles &amp; Experience</h2>
            <dl class="mt-3 grid grid-cols-2 gap-x-3 gap-y-4 border-y border-white/[0.08] py-4">
              <div v-for="fact in readinessFacts" :key="fact.label" class="min-w-0">
                <dt class="text-xs text-text-muted">{{ fact.label }}</dt>
                <dd class="mt-1 break-words text-sm font-semibold text-horizon-white">{{ fact.value }}</dd>
              </div>
            </dl>
            <dl class="mt-4 grid grid-cols-2 gap-3">
              <div v-for="area in experienceAreas" :key="area.key" class="min-w-0 rounded-md bg-white/[0.035] p-3">
                <dt class="text-xs text-text-muted">{{ area.label }}</dt>
                <dd class="mt-1 flex flex-wrap items-center gap-2 text-sm font-bold text-horizon-white">
                  <span>{{ experienceRatings[area.key] ? experienceRatings[area.key] + '/5' : 'Not rated' }}</span>
                  <span v-if="experienceRatings[area.key]" aria-hidden="true" class="flex gap-1">
                    <span v-for="n in 5" :key="n" class="h-1 w-2 rounded-md" :class="n <= experienceRatings[area.key] ? 'bg-[var(--horizon-sunset-blue)]' : 'bg-white/15'"></span>
                  </span>
                </dd>
              </div>
            </dl>
          </section>
        </div>

        <div class="min-w-0 space-y-4">
          <section aria-label="Availability" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
            <h2 class="hz-title-lg">Availability</h2>
            <dl class="mt-2 divide-y divide-white/[0.08]">
              <div v-for="fact in availabilityFacts" :key="fact.label" class="flex flex-wrap justify-between gap-x-3 gap-y-1 py-2">
                <dt class="text-xs text-text-muted">{{ fact.label }}</dt>
                <dd class="min-w-0 break-words text-sm font-semibold text-horizon-white">{{ fact.value || 'Not set' }}</dd>
              </div>
            </dl>
            <div v-if="me?.loa_note" class="mt-2 rounded-md border border-white/[0.08] bg-white/[0.025] p-3">
              <h3 class="text-xs font-semibold text-horizon-white">Leave Note</h3>
              <p class="mt-1 whitespace-pre-wrap break-words text-sm text-text-secondary">{{ me.loa_note }}</p>
            </div>
          </section>

          <section aria-label="Squadron assignments" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
            <h2 class="hz-title-lg">Squadron Assignments</h2>
            <ul v-if="displayedSquadrons.length" class="mt-2 divide-y divide-white/[0.08]">
              <li v-for="squadron in displayedSquadrons" :key="squadron.id" class="flex flex-wrap items-center justify-between gap-2 py-2">
                <span class="min-w-0 break-words text-sm font-semibold text-horizon-white">{{ squadron.name }}</span>
                <HorizonBadge size="xs" variant="muted" class="capitalize">
                  {{ squadron.pivot?.role ?? 'member' }}<template v-if="squadron.pivot?.membership_status"> &middot; {{ squadron.pivot.membership_status }}</template>
                </HorizonBadge>
              </li>
            </ul>
            <p v-else class="mt-2 text-sm text-text-secondary">No squadron assignments.</p>
          </section>
        </div>
      </div>

      <section aria-label="Loadout" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <h2 class="hz-title-lg">Loadout</h2>
        <div class="mt-3 grid gap-3 md:grid-cols-2">
          <div v-for="group in loadoutGroups" :key="group.key" class="min-w-0 rounded-md border border-white/[0.08] bg-white/[0.025] p-3">
            <h3 class="flex flex-wrap items-center gap-2 text-sm font-bold text-horizon-white">
              {{ group.label }} <HorizonBadge variant="muted" size="xs">{{ group.items.length }}</HorizonBadge>
            </h3>
            <ul v-if="group.items.length" class="mt-2 flex flex-wrap gap-2">
              <li v-for="(item, index) in group.items" :key="index" class="min-w-0 max-w-full">
                <HorizonBadge variant="muted" class="max-w-full break-words">{{ item }}</HorizonBadge>
              </li>
            </ul>
            <p v-else class="mt-2 text-xs text-text-secondary">None listed.</p>
          </div>
        </div>
      </section>

      <section v-if="canViewRestrictedOperationStats" aria-label="Operation record" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 class="hz-title-lg">Operation Record</h2>
          <HorizonBadge variant="muted" size="xs">Restricted View</HorizonBadge>
        </div>
        <div class="mt-3 grid gap-3 md:grid-cols-2">
          <div v-for="group in operationRecordGroups" :key="group.label" class="rounded-md border border-white/[0.08] bg-white/[0.025] p-3">
            <h3 class="text-sm font-bold text-horizon-white">{{ group.label }}</h3>
            <dl class="mt-1 divide-y divide-white/[0.08]">
              <div v-for="(label, key) in group.stats" :key="key" class="flex justify-between gap-2 py-1.5 text-sm">
                <dt class="text-text-secondary">{{ label }}</dt>
                <dd class="font-bold tabular-nums text-horizon-white">{{ operationsStats[key] }}</dd>
              </div>
            </dl>
          </div>
        </div>
      </section>
    </div>
  </HorizonContainer>

  <HorizonDrawer v-if="isEditing && canEditProfile" close-label="Close profile editor drawer" @close="cancelEdit">
    <template #header>
      <h2 class="hz-title-lg">Edit Profile</h2>
      <nav aria-label="Profile editor sections" class="mt-2 flex max-w-full gap-1 overflow-x-auto pb-1">
        <HorizonButton v-for="section in profileEditorSections" :key="section.key" type="button" variant="ghost" size="xs" class="shrink-0" @click="jumpToProfileSection(section.key)">
          {{ section.label }}
        </HorizonButton>
      </nav>
    </template>

    <div ref="editorRoot" class="space-y-4">
      <HorizonAlert v-if="errorMessage" role="alert" tabindex="-1" variant="danger" title="Couldn't Save Profile" :message="errorMessage" />

      <section data-profile-editor="identity" tabindex="-1" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <h3 class="hz-title-md mb-3">Identity</h3>
        <div class="space-y-4">
          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Callsign
            </label>
            <HorizonInput
              v-model="form.callsign"
              aria-label="Callsign"
              placeholder="Your callsign"
            />
          </div>

          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Member Bio
            </label>
            <HorizonInput
              v-model="form.bio"
              type="textarea"
              aria-label="Member Bio"
              placeholder="Tell the org a little about you…"
            />
          </div>
        </div>
      </section>

      <section data-profile-editor="roles" tabindex="-1" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <h3 class="hz-title-md mb-3">Roles &amp; Experience</h3>

        <div class="grid gap-4 md:grid-cols-2">
          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Primary Role
            </label>
            <HorizonInput
              v-model="form.primary_role"
              type="select"
              aria-label="Primary Role"
              :options="roleOptions"
            />
          </div>

          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Secondary Role
            </label>
            <HorizonInput
              v-model="form.secondary_role"
              type="select"
              aria-label="Secondary Role"
              :options="roleOptions"
            />
          </div>

          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Gameplay Style
            </label>
            <HorizonInput
              v-model="form.preferred_gameplay_style"
              type="select"
              aria-label="Gameplay Style"
              :options="gameplayStyleOptions"
            />
          </div>

          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Operation Commitment
            </label>
            <HorizonInput
              v-model="form.typical_op_commitment"
              type="select"
              aria-label="Operation Commitment"
              :options="opCommitmentOptions"
            />
          </div>
        </div>

        <div class="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          <div
            v-for="item in experienceAreas"
            :key="`profile-drawer-rating-${item.key}`"
            class="min-w-0 rounded-md border border-white/10 bg-black/10 p-3"
          >
            <div class="text-[11px] font-bold uppercase tracking-[0.16em] text-text-muted">
              {{ item.label }}
            </div>

            <HorizonSelect
              class="mt-2"
              size="sm"
              :aria-label="`${item.label} rating`"
              :model-value="form.experience_ratings[item.key] ?? ''"
              :options="[{ value: '', label: 'Not rated' }, ...[1, 2, 3, 4, 5].map(n => ({ value: n, label: `${n}/5` }))]"
              @update:model-value="setExperienceRating(item.key, $event || null)"
            />
          </div>
        </div>

      </section>

      <section data-profile-editor="availability" tabindex="-1" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <h3 class="hz-title-md mb-3">Availability</h3>
        <div class="mb-4 grid gap-4 sm:grid-cols-2">
          <HorizonSelect v-model="form.region" label="Region" :options="[{ value: '', label: 'Not set' }, ...regionOptions]" />
          <HorizonSelect v-model="form.timezone" label="Timezone" searchable :options="[{ value: '', label: 'Not set' }, ...timezoneOptions]" />
        </div>

        <div class="grid gap-4">
          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Availability
            </label>
            <HorizonInput
              v-model="form.availability_status"
              aria-label="Availability"
              placeholder="e.g. Evenings, Weekends, On-call"
            />
          </div>

          <div>
            <label class="mb-2 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              LOA Note
            </label>
            <HorizonInput
              v-model="form.loa_note"
              type="textarea"
              aria-label="Leave Note"
              placeholder="Optional: leave of absence notes…"
            />
          </div>
        </div>
      </section>

      <section data-profile-editor="ships" tabindex="-1" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <div class="mb-5 flex items-center justify-between gap-3">
          <div>
            <h3 class="hz-title-md">Favorite Ships</h3>

            <p class="mt-1 text-sm text-text-secondary">
              Pick the hulls you want leaders to know you prefer flying.
            </p>
          </div>

          <div class="hz-surface-welcome rounded-md border border-white/[0.055] px-3 py-1 text-xs font-bold text-horizon-white">
            {{ normalizeProfileArray(form.favorite_ships).length }}
          </div>
        </div>

        <div class="space-y-4">
          <HorizonInput
            v-model="favoriteShipSearch"
            type="text"
            class="hz-input"
            placeholder="Search ships…"
          />

          <div v-if="form.favorite_ships?.length" class="flex flex-wrap gap-2">
            <HorizonButton
              v-for="ship in form.favorite_ships"
              :key="`profile-drawer-ship-${ship}`"
              type="button"
              class="rounded-md border border-white/[0.055] bg-white/[0.042] px-3 py-1 text-xs font-semibold text-cyan-100 transition hover:bg-[color:var(--horizon-sunset-blue)]/20"
              variant="ghost"
              size="xs"
              :aria-label="'Remove ' + ship"
              @click="removeFavoriteShip(ship)"
            >
              {{ ship }} ✕
            </HorizonButton>
          </div>

          <div class="max-h-64 overflow-auto rounded-md border border-white/10 bg-black/20 p-3">
            <div
              v-for="group in filteredFavoriteShipOptions"
              :key="`profile-drawer-group-${group.label}`"
              class="mb-4 last:mb-0"
            >
              <div class="mb-2 text-xs font-bold uppercase tracking-wide text-text-muted">
                {{ group.label }}
              </div>

              <div class="grid grid-cols-1 gap-2">
                <HorizonButton
                  v-for="ship in group.options"
                  :key="`${group.label}::${ship}`"
                  type="button"
                  variant="ghost"
                  size="sm"
                  class="flex min-w-0 items-center justify-between gap-3 border text-left"
                  :aria-pressed="form.favorite_ships?.includes(ship)"
                  :class="
                    form.favorite_ships?.includes(ship)
                      ? 'border-[color:var(--horizon-sunset-blue)]/35 bg-white/[0.042] text-horizon-white'
                      : 'border-white/[0.055] bg-white/[0.024] text-text-secondary hover:border-white/[0.055] hover:bg-white/[0.05] hover:text-horizon-white'
                  "
                  @click="toggleFavoriteShip(ship)"
                >
                  <span class="truncate">{{ ship }}</span>
                  <span v-if="form.favorite_ships?.includes(ship)" class="shrink-0 text-xs text-cyan-200">Selected</span>
                </HorizonButton>
              </div>
            </div>

            <div v-if="!filteredFavoriteShipOptions.length" class="text-sm text-text-muted">
              {{ favoriteShipOptions.length ? 'No ships match your search.' : 'No synced UEX ships are available yet.' }}
            </div>
          </div>
        </div>
      </section>

      <section data-profile-editor="items" tabindex="-1" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <div class="mb-5 flex items-center justify-between gap-3">
          <div>
            <h3 class="hz-title-md">Favorite Items</h3>

            <p class="mt-1 text-sm text-text-secondary">
              Preferred armors, weapons, tools, and items.
            </p>
          </div>

          <div class="hz-surface-welcome rounded-md border border-white/[0.055] px-3 py-1 text-xs font-bold text-horizon-white">
            {{ normalizeProfileArray(form.favorite_guns).length }}
          </div>
        </div>

        <div class="space-y-4">
          <HorizonInput
            v-model="favoriteItemSearch"
            type="text"
            class="hz-input"
            placeholder="Search items…"
          />

          <div v-if="form.favorite_guns?.length" class="flex flex-wrap gap-2">
            <HorizonButton
              v-for="item in form.favorite_guns"
              :key="`profile-drawer-item-${item}`"
              type="button"
              class="rounded-md border border-white/[0.055] bg-white/[0.042] px-3 py-1 text-xs font-semibold text-fuchsia-100 transition hover:bg-[color:var(--horizon-sunset-magenta)]/20"
              variant="ghost"
              size="xs"
              :aria-label="'Remove ' + item"
              @click="removeFavoriteItem(item)"
            >
              {{ item }} ✕
            </HorizonButton>
          </div>

          <div class="max-h-64 overflow-auto rounded-md border border-white/10 bg-black/20 p-3">
            <div
              v-for="group in filteredFavoriteItemOptions"
              :key="`profile-drawer-item-group-${group.label}`"
              class="mb-4 last:mb-0"
            >
              <div class="mb-2 text-xs font-bold uppercase tracking-wide text-text-muted">
                {{ group.label }}
              </div>

              <div class="grid grid-cols-1 gap-2">
                <HorizonButton
                  v-for="item in group.options"
                  :key="`${group.label}::${item}`"
                  type="button"
                  variant="ghost"
                  size="sm"
                  class="flex min-w-0 items-center justify-between gap-3 border text-left"
                  :aria-pressed="form.favorite_guns?.includes(item)"
                  :class="
                    form.favorite_guns?.includes(item)
                      ? 'border-[color:var(--horizon-sunset-magenta)]/35 bg-white/[0.042] text-horizon-white'
                      : 'border-white/[0.055] bg-white/[0.024] text-text-secondary hover:border-white/[0.055] hover:bg-white/[0.05] hover:text-horizon-white'
                  "
                  @click="toggleFavoriteItem(item)"
                >
                  <span class="truncate">{{ item }}</span>
                  <span v-if="form.favorite_guns?.includes(item)" class="shrink-0 text-xs text-fuchsia-200">Selected</span>
                </HorizonButton>
              </div>
            </div>

            <div v-if="!filteredFavoriteItemOptions.length" class="text-sm text-text-muted">
              {{ favoriteItemOptions.length ? 'No items match your search.' : 'No synced UEX items are available yet.' }}
            </div>
          </div>

        </div>
      </section>
    </div>

    <template #footer>
      <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div class="flex flex-wrap gap-2 sm:justify-end">
          <HorizonButton
            variant="ghost"
            size="sm"
            :disabled="isSaving"
            @click="cancelEdit"
          >
            Cancel
          </HorizonButton>

          <HorizonButton
            variant="primary"
            size="sm"
            :disabled="isSaving"
            @click="saveProfile"
          >
            {{ isSaving ? 'Saving…' : 'Save Changes' }}
          </HorizonButton>
        </div>
      </div>
    </template>
  </HorizonDrawer>

  <Teleport to="body">
    <HorizonConfirmDialog
      ref="cancelPromotionDialog"
      title="Cancel Promotion Offer"
      message="Cancel this pending promotion offer?"
      confirm-label="Cancel Offer"
      cancel-label="Keep Offer"
      variant="danger"
      @confirm="cancelPromotionOffer"
    />
    <HorizonConfirmDialog
      ref="demoteMemberDialog"
      title="Demote Member"
      message="Demote this member back to Member?"
      confirm-label="Demote Member"
      variant="danger"
      @confirm="demoteProfileMember"
    />
  </Teleport>
</template>
