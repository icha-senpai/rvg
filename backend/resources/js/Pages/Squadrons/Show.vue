<script setup>
import { computed, ref, watch } from 'vue'
import { Link, router, usePage } from '@inertiajs/vue3'

import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonRichTextEditor from '@/Components/HorizonRichTextEditor.vue'
import MediaPickerModal from '@/Components/MediaPickerModal.vue'
import { getHighestOrgRoleSlug, getOrgRoleColor } from '@/roleColors'
import { normalizeRichTextHtml } from '@/richText'

/* -------------------------------------------------
   Props from Inertia
------------------------------------------------- */
const props = defineProps({
  squadronId: {
    type: Number,
    required: true,
  },
})

const page = usePage()

/* -------------------------------------------------
   Page state
------------------------------------------------- */
const activeAction = ref(null)
const errorMessage = ref(null)
const activeView = ref('overview')
const rosterSearch = ref('')

const isEditModalOpen = ref(false)
const isEmblemPickerOpen = ref(false)
const isSavingSettings = ref(false)
const isSavingEmblem = ref(false)

// Confirm dialog refs
const leaveConfirmDialog = ref(null)
const clearEmblemConfirmDialog = ref(null)
const acceptConfirmDialog = ref(null)
const rejectConfirmDialog = ref(null)
const removeConfirmDialog = ref(null)
const promoteConfirmDialog = ref(null)
const demoteConfirmDialog = ref(null)

// Pending member targets for dialogs
const pendingAcceptMember = ref(null)
const pendingRejectMember = ref(null)
const pendingRemoveMember = ref(null)
const pendingPromoteMember = ref(null)
const pendingDemoteMember = ref(null)

const editForm = ref({
  motto: '',
  description: '',
  recruitment_propaganda: '',
})

/* -------------------------------------------------
   Payload
------------------------------------------------- */
const payload = computed(() => page.props?.activeSquadron ?? null)
const squadron = computed(() => payload.value?.squadron ?? null)
const members = computed(() => Array.isArray(payload.value?.members) ? payload.value.members : [])
const viewerMembership = computed(() => payload.value?.viewer_membership ?? null)
const permissions = computed(() => payload.value?.permissions ?? {})
const squadronDescriptionHtml = computed(() => normalizeRichTextHtml(squadron.value?.description))
const squadronRecruitmentHtml = computed(() => normalizeRichTextHtml(squadron.value?.recruitment_propaganda))

const canEditSquadron = computed(() => permissions.value?.can_update_squadron === true)
const canManageMembers = computed(() => permissions.value?.can_manage_members === true)
const canPromoteMembers = computed(() => permissions.value?.can_promote_lieutenant === true)
const canDemoteMembers = computed(() => permissions.value?.can_demote_lieutenant === true)
const views = computed(() => [
  { key: 'overview', label: 'Overview' },
  { key: 'roster', label: 'Roster', count: activeMemberCount.value },
  ...(canManageMembers.value ? [{ key: 'applications', label: 'Applications', count: pendingMembers.value.length }] : []),
])
/* -------------------------------------------------
   Squadron palette extraction
------------------------------------------------- */
const squadronAccentA = ref('#1E40AF')
const squadronAccentB = ref('#C026D3')

const squadronAccentStyle = computed(() => ({
  '--squadron-accent-a': squadronAccentA.value,
  '--squadron-accent-b': squadronAccentB.value,
  '--squadron-glow-a': hexToRgba(squadronAccentA.value, 0.28),
  '--squadron-glow-b': hexToRgba(squadronAccentB.value, 0.28),
}))

const squadronImageForPalette = computed(() => {
  return squadron.value?.emblem?.medium_url
    ?? squadron.value?.emblem?.url
    ?? squadron.value?.emblem_url
    ?? null
})

watch(
  () => squadronImageForPalette.value,
  async (url) => {
    if (!url) {
      squadronAccentA.value = '#1E40AF'
      squadronAccentB.value = '#C026D3'
      return
    }

    try {
      const colors = await extractTwoImageColors(url)
      squadronAccentA.value = colors[0] ?? '#1E40AF'
      squadronAccentB.value = colors[1] ?? '#C026D3'
    } catch {
      squadronAccentA.value = '#1E40AF'
      squadronAccentB.value = '#C026D3'
    }
  },
  { immediate: true }
)

function hexToRgba(hex, alpha = 1) {
  if (!hex || !String(hex).startsWith('#')) {
    return `rgba(30,64,175,${alpha})`
  }

  const clean = String(hex).replace('#', '')
  const value = clean.length === 3
    ? clean.split('').map(char => char + char).join('')
    : clean

  const number = Number.parseInt(value, 16)
  const r = (number >> 16) & 255
  const g = (number >> 8) & 255
  const b = number & 255

  return `rgba(${r},${g},${b},${alpha})`
}

function rgbToHex(r, g, b) {
  return `#${[r, g, b]
    .map(value => Math.max(0, Math.min(255, value)).toString(16).padStart(2, '0'))
    .join('')}`
}

function colorDistance(a, b) {
  return Math.sqrt(
    Math.pow(a.r - b.r, 2)
    + Math.pow(a.g - b.g, 2)
    + Math.pow(a.b - b.b, 2)
  )
}

function isUsefulColor(r, g, b, a) {
  if (a < 180) return false

  const brightness = (r + g + b) / 3
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const saturation = max - min

  if (brightness < 35) return false
  if (brightness > 235) return false
  if (saturation < 24) return false

  return true
}

function quantize(value, step = 24) {
  return Math.round(value / step) * step
}

function extractTwoImageColors(url) {
  return new Promise((resolve, reject) => {
    const image = new Image()
    image.crossOrigin = 'anonymous'

    image.onload = () => {
      try {
        const canvas = document.createElement('canvas')
        const size = 80

        canvas.width = size
        canvas.height = size

        const context = canvas.getContext('2d', { willReadFrequently: true })
        if (!context) {
          reject(new Error('Could not create canvas context.'))
          return
        }

        context.drawImage(image, 0, 0, size, size)

        const data = context.getImageData(0, 0, size, size).data
        const buckets = new Map()

        for (let i = 0; i < data.length; i += 4) {
          const r = data[i]
          const g = data[i + 1]
          const b = data[i + 2]
          const a = data[i + 3]

          if (!isUsefulColor(r, g, b, a)) continue

          const qr = quantize(r)
          const qg = quantize(g)
          const qb = quantize(b)
          const key = `${qr},${qg},${qb}`

          const existing = buckets.get(key) ?? {
            r: qr,
            g: qg,
            b: qb,
            count: 0,
          }

          existing.count += 1
          buckets.set(key, existing)
        }

        const ranked = [...buckets.values()]
          .sort((a, b) => b.count - a.count)

        if (!ranked.length) {
          resolve(['#1E40AF', '#C026D3'])
          return
        }

        const first = ranked[0]

        const second = ranked.find(color => colorDistance(first, color) > 80)
          ?? ranked[1]
          ?? { r: 192, g: 38, b: 211 }

        resolve([
          rgbToHex(first.r, first.g, first.b),
          rgbToHex(second.r, second.g, second.b),
        ])
      } catch (error) {
        reject(error)
      }
    }

    image.onerror = () => reject(new Error('Could not load squadron image.'))
    image.src = url
  })
}

/* -------------------------------------------------
   Roster shaping
------------------------------------------------- */
const activeMembers = computed(() =>
  members.value.filter(member => member?.membership_status === 'active')
)

const pendingMembers = computed(() =>
  members.value.filter(member => member?.membership_status === 'pending')
)

const leaderMember = computed(() =>
  members.value.find(member => member?.is_leader || String(member?.role ?? '').toLowerCase() === 'leader') ?? null
)

const lieutenantMembers = computed(() =>
  activeMembers.value.filter(member => member?.is_lieutenant && !member?.is_leader)
)

const regularMembers = computed(() =>
  activeMembers.value.filter(member => !member?.is_leader && !member?.is_lieutenant)
)

const sortedRegularMembers = computed(() => {
  return [...regularMembers.value].sort((a, b) => {
    const aName = memberName(a).toLowerCase()
    const bName = memberName(b).toLowerCase()

    if (aName < bName) return -1
    if (aName > bName) return 1

    return 0
  })
})

const visibleRegularMembers = computed(() => sortedRegularMembers.value.filter(matchesRosterSearch))
const visibleLieutenantMembers = computed(() => lieutenantMembers.value.filter(matchesRosterSearch))
const leaderMatchesSearch = computed(() => matchesRosterSearch(leaderMember.value ?? { user: leader.value, role: 'leader' }))
const hasRosterMatches = computed(() => (leaderMatchesSearch.value && (leaderMember.value || leader.value))
  || visibleLieutenantMembers.value.length || visibleRegularMembers.value.length)

const activeMemberCount = computed(() => activeMembers.value.length)
const maxRosterSize = 21

const rosterPercent = computed(() => {
  if (!maxRosterSize) return 0
  return Math.min(100, Math.round((activeMemberCount.value / maxRosterSize) * 100))
})

const canPromoteLieutenant = computed(() => lieutenantMembers.value.length < 2)

const recruitmentStateLabel = computed(() => {
  if (!squadron.value) return 'Unknown'
  return squadron.value?.recruiting ? 'Recruiting Open' : 'Recruiting Closed'
})

const viewerStatusLabel = computed(() => {
  const status = viewerMembership.value?.membership_status
  if (!status) return 'Not a member'
  if (status === 'active') return memberRoleLabel(viewerMembership.value)
  if (status === 'pending') return 'Application pending'
  return formatTitle(status)
})

const leader = computed(() => squadron.value?.leader ?? leaderMember.value?.user ?? null)

const leaderColor = computed(() => {
  const u = leader.value
  const slug = getHighestOrgRoleSlug(u?.roles, u?.rank)
  return getOrgRoleColor(slug)
})

/* -------------------------------------------------
   Display helpers
------------------------------------------------- */
function formatTitle(value) {
  const raw = String(value ?? '').trim()
  if (!raw) return 'Not set'

  return raw
    .replace(/[_-]+/g, ' ')
    .split(' ')
    .map(word => word ? word.charAt(0).toUpperCase() + word.slice(1) : '')
    .join(' ')
}

function branchLogoSrc(branch) {
  const key = String(branch ?? '').trim().toLowerCase()
  const map = {
    defence: '/images/Horizon_Defence_Logo.png',
    frontiers: '/images/Horizon_Frontiers_Logo.png',
    industries: '/images/Horizon_Industries_logo.png',
    lifelines: '/images/Horizon_Lifeline_logo.png',
  }

  return map[key] ?? null
}

function memberName(member) {
  return member?.user?.rsi_handle ?? member?.user?.display_name ?? member?.user?.name ?? 'Unknown Member'
}

function memberRank(member) {
  return member?.user?.rank ?? 'Rank unknown'
}

function memberRoleLabel(member) {
  if (member?.is_leader || String(member?.role ?? '').toLowerCase() === 'leader') return 'Leader'
  if (member?.is_lieutenant || String(member?.role ?? '').toLowerCase() === 'lieutenant') return 'Lieutenant'
  return formatTitle(member?.role ?? 'member')
}

function matchesRosterSearch(member) {
  const query = rosterSearch.value.trim().toLowerCase()
  return !query || [memberName(member), memberRoleLabel(member), formatTitle(memberRank(member))]
    .some(value => value.toLowerCase().includes(query))
}

function memberInitial(member) {
  return String(memberName(member) ?? 'M').slice(0, 1).toUpperCase()
}

function memberAvatar(member) {
  return member?.user?.avatar ?? null
}

function memberNameColor(member) {
  const u = member?.user ?? null
  const slug = getHighestOrgRoleSlug(u?.roles, u?.rank)
  return getOrgRoleColor(slug)
}

function memberProfileHref(member) {
  const user = member?.user
  if (!user?.id) return null
  return user?.rsi_handle ? route('member.profile', user.rsi_handle) : `/portal/user/${user.id}`
}

function memberUserId(member) {
  return member?.user_id ?? member?.user?.id ?? member?.id ?? null
}

function isMemberBusy(member, action) {
  return activeAction.value === `${action}:${member?.id}`
}

/* -------------------------------------------------
   Squadron edit
------------------------------------------------- */
function seedEditForm() {
  editForm.value = {
    motto: squadron.value?.motto ?? '',
    description: squadron.value?.description ?? '',
    recruitment_propaganda: squadron.value?.recruitment_propaganda ?? '',
  }
}

function openEditModal() {
  if (!canEditSquadron.value) return
  seedEditForm()
  errorMessage.value = null
  isEditModalOpen.value = true
}

function closeEditModal() {
  if (isSavingSettings.value || isSavingEmblem.value) return
  isEditModalOpen.value = false
  isEmblemPickerOpen.value = false
  seedEditForm()
}

function saveSquadronSettings() {
  if (!squadron.value?.id || !canEditSquadron.value) return

  isSavingSettings.value = true
  errorMessage.value = null

  router.post(
    route('squadrons.settings.update', { squadron: squadron.value.id }),
    {
      motto: editForm.value.motto,
      description: editForm.value.description,
      recruitment_propaganda: editForm.value.recruitment_propaganda,
    },
    {
      preserveScroll: true,
      onSuccess: () => {
        isEditModalOpen.value = false
      },
      onError: () => {
        errorMessage.value = 'Failed to save squadron settings.'
      },
      onFinish: () => {
        isSavingSettings.value = false
      },
    }
  )
}

function openEmblemPicker() {
  if (!squadron.value?.id || !canEditSquadron.value) return
  isEmblemPickerOpen.value = true
}

function closeEmblemPicker() {
  isEmblemPickerOpen.value = false
}

function setEmblem(media) {
  if (!squadron.value?.id || !canEditSquadron.value) return

  isSavingEmblem.value = true
  errorMessage.value = null

  router.put(
    route('squadrons.emblem.select', { squadron: squadron.value.id }),
    {
      emblem_media_id: media?.id ?? null,
    },
    {
      preserveScroll: true,
      onSuccess: () => {
        isEmblemPickerOpen.value = false
      },
      onError: () => {
        errorMessage.value = 'Failed to update squadron emblem.'
      },
      onFinish: () => {
        isSavingEmblem.value = false
      },
    }
  )
}

function clearEmblem() {
  clearEmblemConfirmDialog.value?.show()
}

/* -------------------------------------------------
   Member actions
------------------------------------------------- */
function applyToSquadron() {
  if (!squadron.value?.id) return

  activeAction.value = 'apply'
  errorMessage.value = null

  router.post(route('squadrons.join', { squadron: squadron.value.id }), {}, {
    preserveScroll: true,
    onError: () => {
      errorMessage.value = 'Failed to apply to squadron.'
    },
    onFinish: () => {
      activeAction.value = null
    },
  })
}

function askLeaveSquadron() {
  leaveConfirmDialog.value?.show()
}

function leaveSquadron() {
  if (!squadron.value?.id) return

  activeAction.value = 'leave'
  errorMessage.value = null

  router.post(route('squadrons.leave', { squadron: squadron.value.id }), {}, {
    preserveScroll: true,
    onError: () => {
      errorMessage.value = 'Failed to leave squadron.'
    },
    onFinish: () => {
      activeAction.value = null
    },
  })
}

function askAcceptMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return
  pendingAcceptMember.value = member
  acceptConfirmDialog.value?.show()
}

function acceptMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return

  activeAction.value = `accept:${member.id}`
  errorMessage.value = null

  router.post(
    route('squadrons.members.update', { squadron: squadron.value.id }),
    {
      id: member.id,
      membership_status: 'active',
      role: 'member',
    },
    {
      preserveScroll: true,
      onError: () => {
        errorMessage.value = 'Failed to accept applicant.'
      },
      onFinish: () => {
        activeAction.value = null
      },
    }
  )
}

function askRejectMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return
  pendingRejectMember.value = member
  rejectConfirmDialog.value?.show()
}

function rejectMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return

  activeAction.value = `reject:${member.id}`
  errorMessage.value = null

  router.post(
    route('squadrons.members.remove', { squadron: squadron.value.id }),
    {
      id: member.id,
    },
    {
      preserveScroll: true,
      onError: () => {
        errorMessage.value = 'Failed to reject applicant.'
      },
      onFinish: () => {
        activeAction.value = null
      },
    }
  )
}

function askRemoveMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return
  if (member?.is_leader) return
  pendingRemoveMember.value = member
  removeConfirmDialog.value?.show()
}

function removeMember(member) {
  if (!squadron.value?.id || !member?.id || !canManageMembers.value) return
  if (member?.is_leader) return

  activeAction.value = `remove:${member.id}`
  errorMessage.value = null

  router.post(
    route('squadrons.members.remove', { squadron: squadron.value.id }),
    {
      id: member.id,
    },
    {
      preserveScroll: true,
      onError: () => {
        errorMessage.value = 'Failed to remove member.'
      },
      onFinish: () => {
        activeAction.value = null
      },
    }
  )
}

function askPromoteLieutenant(member) {
  if (!squadron.value?.id || !canPromoteMembers.value || !canPromoteLieutenant.value) return
  if (!memberUserId(member)) return
  pendingPromoteMember.value = member
  promoteConfirmDialog.value?.show()
}

function promoteLieutenant(member) {
  if (!squadron.value?.id || !canPromoteMembers.value || !canPromoteLieutenant.value) return

  const userId = memberUserId(member)
  if (!userId) return

  activeAction.value = `promote:${member.id}`
  errorMessage.value = null

  router.post(
    route('squadrons.promoteLieutenant', { squadron: squadron.value.id }),
    {
      user_id: userId,
    },
    {
      preserveScroll: true,
      onError: () => {
        errorMessage.value = 'Failed to promote member.'
      },
      onFinish: () => {
        activeAction.value = null
      },
    }
  )
}

function askDemoteLieutenant(member) {
  if (!squadron.value?.id || !canDemoteMembers.value || !member?.is_lieutenant) return
  if (!memberUserId(member)) return
  pendingDemoteMember.value = member
  demoteConfirmDialog.value?.show()
}

function demoteLieutenant(member) {
  if (!squadron.value?.id || !canDemoteMembers.value || !member?.is_lieutenant) return

  const userId = memberUserId(member)
  if (!userId) return

  activeAction.value = `demote:${member.id}`
  errorMessage.value = null

  router.post(
    route('squadrons.demoteLieutenant', { squadron: squadron.value.id }),
    {
      user_id: userId,
    },
    {
      preserveScroll: true,
      onError: () => {
        errorMessage.value = 'Failed to demote member.'
      },
      onFinish: () => {
        activeAction.value = null
      },
    }
  )
}

watch(
  () => squadron.value?.id,
  () => {
    seedEditForm()
    activeView.value = 'overview'
    rosterSearch.value = ''
  },
  { immediate: true }
)
watch(canManageMembers, allowed => {
  if (!allowed && activeView.value === 'applications') activeView.value = 'overview'
})
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <div class="mx-auto max-w-7xl space-y-4" :style="squadronAccentStyle">
      <div
        v-if="!squadron"
        class="hz-surface-welcome rounded-md border border-white/[0.055] p-6 text-text-secondary"
      >
        Squadron data could not be loaded.
      </div>

      <template v-else>
        <header class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055] p-4 md:p-6">
          <div aria-hidden="true" class="pointer-events-none absolute inset-x-4 top-0 h-px bg-linear-to-r from-[color:var(--squadron-accent-a)] via-white/20 to-[color:var(--squadron-accent-b)]"></div>
          <div class="relative">
            <div class="flex flex-col gap-5 lg:flex-row lg:items-start lg:justify-between">
              <div class="flex min-w-0 items-center gap-3 sm:gap-4">
                <img
                  v-if="squadron.emblem_url"
                  :src="squadron.emblem?.medium_url || squadron.emblem?.url || squadron.emblem_url"
                  :alt="squadron.emblem?.alt_text || `${squadron.name} emblem`"
                  class="size-16 shrink-0 rounded-md bg-[color:var(--horizon-void-800)] object-cover sm:size-20"
                  loading="lazy"
                />
                <div v-else aria-hidden="true" class="flex size-16 shrink-0 items-center justify-center rounded-md bg-white/[0.05] text-2xl font-bold text-white sm:size-20">
                  {{ squadron.name?.[0] || '?' }}
                </div>
                <div class="min-w-0">
                  <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs font-bold uppercase tracking-[0.14em] text-text-secondary">
                    <img v-if="branchLogoSrc(squadron.branch)" :src="branchLogoSrc(squadron.branch)" alt="" class="size-4 object-contain" />
                    {{ formatTitle(squadron.branch) }}<span v-if="squadron.division"> &middot; {{ formatTitle(squadron.division) }}</span>
                  </div>
                  <h1 class="hz-page-title break-words">
                    {{ squadron.name }}
                  </h1>
                  <p v-if="squadron.motto" class="mt-1 break-words text-sm text-text-secondary">{{ squadron.motto }}</p>
                </div>
              </div>

              <div v-if="permissions?.can_apply || permissions?.can_leave || canEditSquadron" class="flex flex-wrap gap-2 lg:justify-end">
                <HorizonButton
                  v-if="permissions?.can_apply"
                  variant="primary"
                  size="sm"
                  :disabled="!!activeAction"
                  @click="applyToSquadron"
                >
                  {{ activeAction === 'apply' ? 'Applying…' : 'Apply' }}
                </HorizonButton>

                <HorizonButton
                  v-if="canEditSquadron"
                  variant="primary"
                  size="sm"
                  @click="openEditModal"
                >
                  Edit Squadron
                </HorizonButton>
              </div>
            </div>

            <div class="mt-4 flex flex-wrap items-center gap-2 border-t border-white/[0.08] pt-3 text-xs">
              <HorizonBadge :variant="squadron.recruiting ? 'success' : 'muted'">{{ recruitmentStateLabel }}</HorizonBadge>
              <HorizonBadge :variant="viewerMembership?.membership_status === 'pending' ? 'warning' : 'info'">{{ viewerStatusLabel }}</HorizonBadge>
              <span class="font-semibold tabular-nums text-text-secondary">{{ activeMemberCount }} / {{ maxRosterSize }} roster slots filled</span>
            </div>
          </div>
        </header>

        <div v-if="errorMessage" class="hz-alert hz-alert-danger" role="alert">
          {{ errorMessage }}
        </div>

        <nav aria-label="Squadron views" class="hz-surface-welcome flex flex-wrap gap-2 rounded-md border border-white/[0.055] p-2">
          <HorizonButton
            v-for="view in views"
            :key="view.key"
            type="button"
            size="sm"
            :variant="activeView === view.key ? 'primary' : 'ghost'"
            :aria-pressed="activeView === view.key"
            class="inline-flex items-center gap-2"
            @click="activeView = view.key"
          >
            {{ view.label }}
            <span v-if="view.count !== undefined" class="rounded-md bg-white/10 px-2 py-0.5 tabular-nums">{{ view.count }}</span>
          </HorizonButton>
        </nav>

        <div v-if="activeView === 'overview'" class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_18rem]">
          <div class="flex min-w-0 flex-col gap-4">
            <!-- Recruitment -->
            <section v-if="squadron.recruitment_propaganda" :class="viewerMembership?.membership_status === 'active' ? 'order-2' : ''" class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.055] p-4">
              <h2 class="hz-title-lg">Recruitment</h2>
              <div
                class="hz-soft hz-rte-content max-w-none space-y-2 [&_ul]:list-disc [&_ul]:pl-5 [&_ol]:list-decimal [&_ol]:pl-5 [&_a]:underline [&_h1]:text-xl [&_h1]:font-semibold [&_h2]:text-lg [&_h2]:font-semibold [&_h3]:text-base [&_h3]:font-semibold [&_h4]:text-sm [&_h4]:font-semibold [&_h5]:text-sm [&_h5]:font-medium [&_h6]:text-xs [&_h6]:font-medium [&_blockquote]:border-l-2 [&_blockquote]:border-(--color-bg-hover) [&_blockquote]:pl-3 [&_blockquote]:opacity-90 [&_hr]:my-3 [&_hr]:border-(--color-bg-hover) [&_code]:rounded-md [&_code]:px-1 [&_code]:py-0.5 [&_code]:bg-bg-elevated [&_pre]:rounded-md [&_pre]:p-3 [&_pre]:bg-bg-elevated [&_table]:w-full [&_table]:border-collapse [&_th]:border [&_th]:border-(--color-bg-hover) [&_th]:bg-bg-hover [&_th]:p-2 [&_td]:border [&_td]:border-(--color-bg-hover) [&_td]:bg-bg-elevated [&_td]:p-2 [&_mark]:rounded-md [&_mark]:px-1 [&_img]:max-w-full [&_img]:h-auto [&_img]:rounded-lg [&_.hz-rte-callout]:rounded-2xl [&_.hz-rte-callout]:border [&_.hz-rte-callout]:border-(--color-bg-hover) [&_.hz-rte-callout]:bg-bg-elevated"
                v-html="squadronRecruitmentHtml"
              />
            </section>

            <!-- Overview -->
            <section class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.055] p-4">
              <h2 class="hz-title-lg">About the Squadron</h2>
              <div
                v-if="squadron.description"
                class="hz-soft hz-rte-content max-w-none space-y-2 [&_ul]:list-disc [&_ul]:pl-5 [&_ol]:list-decimal [&_ol]:pl-5 [&_a]:underline [&_h1]:text-xl [&_h1]:font-semibold [&_h2]:text-lg [&_h2]:font-semibold [&_h3]:text-base [&_h3]:font-semibold [&_h4]:text-sm [&_h4]:font-semibold [&_h5]:text-sm [&_h5]:font-medium [&_h6]:text-xs [&_h6]:font-medium [&_blockquote]:border-l-2 [&_blockquote]:border-(--color-bg-hover) [&_blockquote]:pl-3 [&_blockquote]:opacity-90 [&_hr]:my-3 [&_hr]:border-(--color-bg-hover) [&_code]:rounded-md [&_code]:px-1 [&_code]:py-0.5 [&_code]:bg-bg-elevated [&_pre]:rounded-md [&_pre]:p-3 [&_pre]:bg-bg-elevated [&_table]:w-full [&_table]:border-collapse [&_th]:border [&_th]:border-(--color-bg-hover) [&_th]:bg-bg-hover [&_th]:p-2 [&_td]:border [&_td]:border-(--color-bg-hover) [&_td]:bg-bg-elevated [&_td]:p-2 [&_mark]:rounded-md [&_mark]:px-1 [&_img]:max-w-full [&_img]:h-auto [&_img]:rounded-lg [&_.hz-rte-callout]:rounded-2xl [&_.hz-rte-callout]:border [&_.hz-rte-callout]:border-(--color-bg-hover) [&_.hz-rte-callout]:bg-bg-elevated"
                v-html="squadronDescriptionHtml"
              />
              <p v-else class="text-sm text-text-secondary">No description provided.</p>
            </section>
          </div>

          <aside class="hz-surface-welcome self-start space-y-4 rounded-md border border-white/[0.055] p-4">
            <h2 class="hz-title-lg">Squadron Status</h2>
            <dl class="space-y-3 text-sm">
              <div class="flex flex-wrap justify-between gap-x-2">
                <dt class="text-text-muted">Unit status</dt>
                <dd class="font-semibold text-horizon-white">{{ formatTitle(squadron.status) }}</dd>
              </div>
              <div class="flex flex-wrap justify-between gap-x-2">
                <dt class="text-text-muted">Your status</dt>
                <dd class="font-semibold text-horizon-white">{{ viewerStatusLabel }}</dd>
              </div>
              <div class="space-y-2">
                <div class="flex flex-wrap justify-between gap-x-2">
                  <dt class="text-text-muted">Roster capacity</dt>
                  <dd class="font-semibold tabular-nums text-horizon-white">{{ activeMemberCount }} / {{ maxRosterSize }}</dd>
                </div>
                <div aria-hidden="true" class="h-1.5 overflow-hidden rounded-md bg-white/[0.06]">
                <div
                  class="h-full rounded-md bg-[color:var(--horizon-sunset-blue)]"
                  :style="{ width: `${rosterPercent}%` }"
                ></div>
                </div>
              </div>
            </dl>
            <div class="flex flex-wrap gap-2 border-t border-white/[0.08] pt-3">
              <HorizonButton type="button" variant="ghost" size="sm" @click="activeView = 'roster'">View Roster</HorizonButton>
              <HorizonButton v-if="canManageMembers && pendingMembers.length" type="button" size="sm" @click="activeView = 'applications'">
                Review Applications ({{ pendingMembers.length }})
              </HorizonButton>
              <HorizonButton v-if="permissions?.can_leave" type="button" variant="ghostDanger" size="sm" :disabled="!!activeAction" @click="askLeaveSquadron">
                {{ activeAction === 'leave' ? 'Leaving...' : 'Leave Squadron' }}
              </HorizonButton>
            </div>
          </aside>
        </div>

        <section v-else-if="activeView === 'applications' && canManageMembers" class="hz-surface-welcome space-y-4 rounded-md border border-white/[0.055] p-4 md:p-5">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 class="hz-title-lg">Pending Applications</h2>
            <HorizonBadge :variant="pendingMembers.length ? 'warning' : 'muted'">{{ pendingMembers.length }} awaiting review</HorizonBadge>
          </div>

                  <div v-if="pendingMembers.length" class="grid gap-3 lg:grid-cols-2">
                    <article
                      v-for="member in pendingMembers"
                      :key="member.id"
                      class="flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-300/20 bg-black/10 p-3"
                    >
                      <div class="flex items-start gap-3">
                        <div class="relative size-10 shrink-0 overflow-hidden rounded-md border border-amber-300/20 bg-amber-300/10">
                          <img
                            v-if="memberAvatar(member)"
                            :src="memberAvatar(member)"
                            :alt="`${memberName(member)} Discord avatar`"
                            class="h-full w-full object-cover"
                            loading="lazy"
                          />

                          <div
                            v-else
                            class="flex h-full w-full items-center justify-center text-sm font-black text-amber-100"
                          >
                            {{ memberInitial(member) }}
                          </div>
                        </div>

                        <div class="min-w-0 flex-1">
                          <div class="truncate font-semibold text-horizon-white">
                            {{ memberName(member) }}
                          </div>
                          <div class="text-xs uppercase tracking-wide text-amber-100/70">
                            Pending Review
                          </div>
                        </div>
                      </div>

                      <div class="flex flex-wrap gap-2">
                        <HorizonButton
                          variant="primary"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askAcceptMember(member)"
                        >
                          {{ isMemberBusy(member, 'accept') ? 'Accepting…' : 'Accept' }}
                        </HorizonButton>

                        <HorizonButton
                          variant="secondary"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askRejectMember(member)"
                        >
                          {{ isMemberBusy(member, 'reject') ? 'Rejecting…' : 'Reject' }}
                        </HorizonButton>
                      </div>
                    </article>
                  </div>
                  <p v-else class="text-sm text-text-secondary">No applications are waiting for review.</p>
        </section>

        <section v-else-if="activeView === 'roster'" class="hz-surface-welcome space-y-4 rounded-md border border-white/[0.055] p-4 md:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 class="hz-title-lg">Squadron Roster</h2>
              <p class="mt-1 text-sm text-text-secondary">{{ activeMemberCount }} active &middot; {{ lieutenantMembers.length }} / 2 lieutenant slots filled</p>
            </div>
            <HorizonInput v-model="rosterSearch" type="search" aria-label="Search squadron roster" placeholder="Search name or rank" class="w-full sm:w-auto" />
          </div>

          <div v-if="hasRosterMatches || !rosterSearch.trim()" class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.35fr)]">
            <section v-if="(leaderMatchesSearch && (leaderMember || leader)) || visibleLieutenantMembers.length || !rosterSearch.trim()" class="min-w-0 space-y-3 rounded-md border border-white/[0.08] p-3">
              <h3 class="text-sm font-bold text-horizon-white">Command</h3>
                <div v-if="leaderMatchesSearch && (leaderMember || leader)" class="space-y-2">
                  <h4 class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Commanding Officer</h4>
                  <div class="flex items-center gap-2">
                    <img
                      v-if="leaderMember && memberAvatar(leaderMember)"
                      :src="memberAvatar(leaderMember)"
                      :alt="`${memberName(leaderMember)} Discord avatar`"
                      class="size-9 shrink-0 rounded-md object-cover"
                      loading="lazy"
                    />
                    <div
                      v-else
                      class="flex size-9 shrink-0 items-center justify-center rounded-md bg-white/[0.05] text-xs font-bold text-horizon-white"
                    >
                      {{ leaderMember ? memberInitial(leaderMember) : String(leader?.rsi_handle ?? leader?.display_name ?? leader?.name ?? 'L').slice(0, 1).toUpperCase() }}
                    </div>
                    <Link
                      v-if="leaderMember && memberProfileHref(leaderMember)"
                      :href="memberProfileHref(leaderMember)"
                      class="text-sm font-semibold text-horizon-white hover:underline"
                      :style="memberNameColor(leaderMember) ? { color: memberNameColor(leaderMember) } : undefined"
                    >
                      {{ memberName(leaderMember) }}
                    </Link>

                    <span
                      v-else
                      class="text-sm font-semibold text-horizon-white"
                      :style="leaderColor ? { color: leaderColor } : undefined"
                    >
                      {{ leader?.rsi_handle ?? leader?.display_name ?? leader?.name ?? 'None Assigned' }}
                    </span>
                  </div>
                </div>

                <section v-if="visibleLieutenantMembers.length || !rosterSearch.trim()" class="space-y-2">
                  <div class="flex items-center justify-between gap-3">
                    <div class="text-[11px] font-bold uppercase tracking-[0.18em] text-text-muted">
                      Lieutenants
                    </div>

                    <div class="text-xs font-semibold text-text-muted">
                      {{ lieutenantMembers.length }} / 2
                    </div>
                  </div>

                  <div v-if="visibleLieutenantMembers.length" class="space-y-2">
                    <article
                      v-for="member in visibleLieutenantMembers"
                      :key="member.id"
                      class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-[color:var(--squadron-accent-a)]/25 bg-white/[0.024] p-2"
                    >
                      <div class="flex items-start gap-3">
                        <div class="relative size-9 shrink-0 overflow-hidden rounded-md border border-[color:var(--squadron-accent-a)]/25 bg-white/[0.042]">
                          <img
                            v-if="memberAvatar(member)"
                            :src="memberAvatar(member)"
                            :alt="`${memberName(member)} Discord avatar`"
                            class="h-full w-full object-cover"
                            loading="lazy"
                          />

                          <div
                            v-else
                            class="flex h-full w-full items-center justify-center text-sm font-black text-horizon-white"
                          >
                            {{ memberInitial(member) }}
                          </div>
                        </div>

                        <div class="min-w-0 flex-1">
                          <Link
                            v-if="memberProfileHref(member)"
                            :href="memberProfileHref(member)"
                            class="font-semibold hover:underline"
                            :style="memberNameColor(member) ? { color: memberNameColor(member) } : undefined"
                          >
                            {{ memberName(member) }}
                          </Link>

                          <span v-else class="font-semibold text-horizon-white">
                            {{ memberName(member) }}
                          </span>

                          <div class="mt-1 text-xs uppercase tracking-wide text-text-muted">
                            {{ formatTitle(memberRank(member)) }}
                          </div>
                        </div>
                      </div>

                      <div v-if="canDemoteMembers || canManageMembers" class="flex flex-wrap gap-1">
                        <HorizonButton
                          v-if="canDemoteMembers"
                          variant="ghost"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askDemoteLieutenant(member)"
                        >
                          {{ isMemberBusy(member, 'demote') ? 'Demoting…' : 'Demote' }}
                        </HorizonButton>

                        <HorizonButton
                          v-if="canManageMembers"
                          variant="ghost"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askRemoveMember(member)"
                        >
                          {{ isMemberBusy(member, 'remove') ? 'Removing…' : 'Remove' }}
                        </HorizonButton>
                      </div>
                    </article>
                  </div>

                  <p v-else class="text-sm text-text-secondary">
                    No lieutenants are assigned yet.
                  </p>
                </section>
            </section>

                <section v-if="visibleRegularMembers.length || !rosterSearch.trim()" class="min-w-0 space-y-2 rounded-md border border-white/[0.08] p-3">
                  <h3 class="text-sm font-bold text-horizon-white">Members</h3>

                  <div v-if="visibleRegularMembers.length" class="divide-y divide-white/[0.08]">
                    <article
                      v-for="member in visibleRegularMembers"
                      :key="member.id"
                      class="flex flex-wrap items-center justify-between gap-2 py-2"
                    >
                      <div class="flex items-start gap-3">
                        <div class="relative size-9 shrink-0 overflow-hidden rounded-md border border-white/[0.055] bg-white/[0.042]">
                          <img
                            v-if="memberAvatar(member)"
                            :src="memberAvatar(member)"
                            :alt="`${memberName(member)} Discord avatar`"
                            class="h-full w-full object-cover"
                            loading="lazy"
                          />

                          <div
                            v-else
                            class="flex h-full w-full items-center justify-center text-sm font-black text-horizon-white"
                          >
                            {{ memberInitial(member) }}
                          </div>
                        </div>

                        <div class="min-w-0 flex-1">
                          <Link
                            v-if="memberProfileHref(member)"
                            :href="memberProfileHref(member)"
                            class="font-semibold hover:underline"
                            :style="memberNameColor(member) ? { color: memberNameColor(member) } : undefined"
                          >
                            {{ memberName(member) }}
                          </Link>

                          <span v-else class="font-semibold text-horizon-white">
                            {{ memberName(member) }}
                          </span>

                          <div class="mt-1 text-xs uppercase tracking-wide text-text-muted">
                            {{ formatTitle(memberRank(member)) }}
                          </div>
                        </div>
                      </div>

                      <div v-if="canPromoteMembers || canManageMembers" class="flex flex-wrap gap-1">
                        <HorizonButton
                          v-if="canPromoteMembers && canPromoteLieutenant"
                          variant="ghost"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askPromoteLieutenant(member)"
                        >
                          {{ isMemberBusy(member, 'promote') ? 'Promoting…' : 'Promote LT' }}
                        </HorizonButton>

                        <HorizonButton
                          v-if="canManageMembers"
                          variant="ghost"
                          size="xs"
                          :disabled="!!activeAction"
                          @click="askRemoveMember(member)"
                        >
                          {{ isMemberBusy(member, 'remove') ? 'Removing…' : 'Remove' }}
                        </HorizonButton>
                      </div>
                    </article>
                  </div>

                  <p v-else class="text-sm text-text-secondary">
                    No regular members are listed yet.
                  </p>
                </section>
          </div>
          <p v-else class="rounded-md border border-dashed border-white/15 p-4 text-sm text-text-secondary" role="status">No roster members match your search.</p>
        </section>

        <!-- Edit drawer -->
        <Teleport to="body">
        <HorizonDrawer
          v-if="isEditModalOpen"
          close-label="Close squadron editor"
          @close="closeEditModal"
        >
          <template #header>
            <div>
              <div class="text-xs font-bold uppercase tracking-[0.2em] text-[color:var(--horizon-text-secondary)]">
                Squadron Settings
              </div>
              <h2 class="mt-1 text-xl font-black text-horizon-white">
                {{ squadron.name }}
              </h2>
            </div>
          </template>

          <div class="space-y-4">
            <p v-if="errorMessage" class="hz-alert hz-alert-danger" role="alert">{{ errorMessage }}</p>
            <section class="hz-surface-welcome rounded-md border border-white/[0.055] p-4">
              <div class="flex flex-wrap items-center gap-4">
                  <div class="flex size-20 shrink-0 items-center justify-center overflow-hidden rounded-md border border-white/[0.055] bg-[color:var(--horizon-void-800)]">
                    <img
                      v-if="squadron.emblem_url"
                      :src="squadron.emblem?.medium_url || squadron.emblem?.url || squadron.emblem_url"
                      :alt="squadron.emblem?.alt_text || `${squadron.name} emblem`"
                      class="h-full w-full rounded-md object-contain p-2"
                      loading="lazy"
                    />
                    <div v-else class="text-3xl font-black text-horizon-white">
                      {{ String(squadron.name ?? 'S').slice(0, 1).toUpperCase() }}
                    </div>
                  </div>

                <div class="min-w-0 space-y-2">
                  <h3 class="text-sm font-bold text-horizon-white">Emblem</h3>
                  <p class="text-xs text-text-secondary">Emblem changes save immediately.</p>
                  <div class="flex flex-wrap gap-2">
                    <HorizonButton variant="primary" size="sm" :disabled="isSavingEmblem" @click="openEmblemPicker">
                      Choose Emblem
                    </HorizonButton>
                    <HorizonButton variant="ghost" size="sm" :disabled="isSavingEmblem || !squadron.emblem_url" @click="clearEmblem">
                      {{ isSavingEmblem ? 'Updating…' : 'Clear' }}
                    </HorizonButton>
                  </div>
                </div>

              </div>
            </section>

            <div class="space-y-4">
              <div>
                <label class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                  Motto
                </label>
                <HorizonInput
                  v-model="editForm.motto"
                  class="mt-2"
                  placeholder="Optional squadron motto"
                />
              </div>

              <div>
                <label class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                  About the Squadron
                </label>
                <div class="mt-2">
                  <HorizonRichTextEditor
                    v-model="editForm.description"
                    :rows="10"
                    placeholder="Write the squadron description..."
                  />
                </div>
              </div>

              <div>
                <label class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">
                  Recruitment
                </label>
                <div class="mt-2">
                  <HorizonRichTextEditor
                    v-model="editForm.recruitment_propaganda"
                    :rows="10"
                    placeholder="Write the squadron recruitment pitch..."
                  />
                </div>
              </div>
            </div>
          </div>

          <template #footer>
            <div class="flex items-center justify-end gap-2">
              <HorizonButton
                variant="ghost"
                size="sm"
                :disabled="isSavingSettings || isSavingEmblem"
                @click="closeEditModal"
              >
                Cancel
              </HorizonButton>

              <HorizonButton
                variant="primary"
                size="sm"
                :disabled="isSavingSettings || isSavingEmblem"
                @click="saveSquadronSettings"
              >
                {{ isSavingSettings ? 'Saving…' : 'Save Changes' }}
              </HorizonButton>
            </div>
          </template>
        </HorizonDrawer>
        </Teleport>

        <MediaPickerModal
          :open="isEmblemPickerOpen"
          collection="squadron_emblem"
          :squadron-id="squadron.id"
          title="Choose Squadron Emblem"
          :allow-upload="true"
          @close="closeEmblemPicker"
          @selected="setEmblem"
        />
      </template>
    </div>
  </HorizonContainer>

  <HorizonConfirmDialog
    ref="leaveConfirmDialog"
    title="Leave Squadron"
    confirm-label="Leave"
    cancel-label="Cancel"
    variant="warning"
    message="Leave this squadron? You will need to re-apply to rejoin."
    @confirm="leaveSquadron"
  />

  <HorizonConfirmDialog
    ref="clearEmblemConfirmDialog"
    title="Clear Emblem"
    confirm-label="Clear"
    cancel-label="Cancel"
    variant="warning"
    message="Remove the squadron emblem?"
    @confirm="() => setEmblem(null)"
  />

  <HorizonConfirmDialog
    ref="acceptConfirmDialog"
    title="Accept Application"
    confirm-label="Accept"
    cancel-label="Cancel"
    variant="default"
    message="Accept this member into the squadron?"
    @confirm="() => { if (pendingAcceptMember) acceptMember(pendingAcceptMember) }"
  />

  <HorizonConfirmDialog
    ref="rejectConfirmDialog"
    title="Reject Application"
    confirm-label="Reject"
    cancel-label="Cancel"
    variant="danger"
    message="Reject this member's application?"
    @confirm="() => { if (pendingRejectMember) rejectMember(pendingRejectMember) }"
  />

  <HorizonConfirmDialog
    ref="removeConfirmDialog"
    title="Remove Member"
    confirm-label="Remove"
    cancel-label="Cancel"
    variant="danger"
    message="Remove this member from the squadron?"
    @confirm="() => { if (pendingRemoveMember) removeMember(pendingRemoveMember) }"
  />

  <HorizonConfirmDialog
    ref="promoteConfirmDialog"
    title="Promote to Lieutenant"
    confirm-label="Promote"
    cancel-label="Cancel"
    variant="default"
    message="Promote this member to Lieutenant?"
    @confirm="() => { if (pendingPromoteMember) promoteLieutenant(pendingPromoteMember) }"
  />

  <HorizonConfirmDialog
    ref="demoteConfirmDialog"
    title="Demote Lieutenant"
    confirm-label="Demote"
    cancel-label="Cancel"
    variant="warning"
    message="Remove this member's Lieutenant rank?"
    @confirm="() => { if (pendingDemoteMember) demoteLieutenant(pendingDemoteMember) }"
  />
</template>

<style scoped>
:deep(.hz-rte-content .hz-rte-callout) {
  border-radius: 0 !important;
}
</style>
