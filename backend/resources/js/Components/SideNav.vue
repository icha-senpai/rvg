<script setup>
import { computed, nextTick, ref, watch, onMounted, onBeforeUnmount } from 'vue'
import { Link, router, usePage } from '@inertiajs/vue3'

import { canCreateOperation, isDirectorLike as userIsDirectorLike } from '@/auth'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import { getHighestOrgRoleSlug, getOrgRoleColor } from '@/roleColors'
import {
  buildArchiveCategoryChildren,
  itemChildListIsOpen as computeItemChildListIsOpen,
  itemChildrenAreOpen as computeItemChildrenAreOpen,
  itemHasOpenChildren as computeItemHasOpenChildren,
  itemIsOpen as computeItemIsOpen,
  itemRowTogglesChildren as computeItemRowTogglesChildren,
  navBadgeLabel,
} from '@/sideNavUtils'

const page = usePage()

const user = computed(() => page.props?.auth?.user ?? null)
const archiveNavigation = computed(() => page.props?.archiveNavigation ?? { categories: [] })
const ledgerEnabled = computed(() => Boolean(page.props?.features?.ledger))
const pendingTransferBadges = computed(() => page.props?.pendingTransferBadges ?? { personal: 0, squadron: 0, organization: 0 })
const pendingSquadronApplications = computed(() => Number(page.props?.pendingSquadronApplications ?? 0))
const hasUnreadFeedback = computed(() => Boolean(page.props?.unreadFeedback?.mine || page.props?.unreadFeedback?.inbox))
const rolePreview = computed(() => page.props?.rolePreview ?? {
  canManage: false,
  activeRoleSlug: null,
  activeRoleLabel: null,
  options: [],
})
const previewRoleSelection = ref('')

const rankLevel = computed(() => Number(user.value?.rank_level ?? 0))

const rankName = computed(() => {
  const existingRankName = user.value?.rank_name

  if (existingRankName) {
    return existingRankName
  }

  return (
    {
      1: 'Member',
      2: 'Lieutenant',
      3: 'Commander',
      4: 'Wing Commander',
      5: 'Admiral',
      6: 'Grand Admiral',
    }[rankLevel.value] ?? 'Unknown'
  )
})

const userNameColor = computed(() => {
  const u = user.value
  const slug = getHighestOrgRoleSlug(u?.roles, u?.rank)

  return getOrgRoleColor(slug)
})

const isDirectorLike = computed(() => {
  return userIsDirectorLike(user.value)
})

const canSeeEverything = computed(() => {
  return isDirectorLike.value
})

const canSeeOperationsDashboard = computed(() => {
  return canCreateOperation(user.value)
})

const mySquadron = computed(() => {
  const squadrons = user.value?.squadrons ?? []

  return (
    squadrons.find(squadron => squadron?.pivot?.membership_status === 'active') ??
    squadrons[0] ??
    null
  )
})

const canSeeSquadronLedger = computed(() => {
  if (!ledgerEnabled.value || !mySquadron.value) {
    return false
  }

  if (isDirectorLike.value || page.props?.auth?.can?.['ledger.manage-squadron-ledger']) {
    return true
  }

  if (mySquadron.value?.pivot?.membership_status !== 'active') {
    return false
  }

  return mySquadron.value?.pivot?.role === 'leader'
    || mySquadron.value?.pivot?.role === 'lieutenant'
})

const mySquadronLedgerRouteName = computed(() => {
  if (!mySquadron.value) return null

  return mySquadron.value?.slug ? 'squadrons.ledger' : 'squadrons.ledgerById'
})

const mySquadronLedgerRouteParams = computed(() => {
  if (!mySquadron.value) return undefined

  return {
    squadron: mySquadron.value.slug ?? mySquadron.value.id,
  }
})

const squadronLedgerActive = computed(() => {
  if (!mySquadron.value) return false

  if (mySquadron.value?.slug) {
    return page.url === `/portal/squadrons/${mySquadron.value.slug}/ledger`
      || page.url === `/portal/squadrons/${mySquadron.value.slug}/ledger/`
      || page.url.startsWith(`/portal/squadrons/${mySquadron.value.slug}/ledger?`)
  }

  return /^\/portal\/squadrons\/\d+\/ledger(\/|\?|$)/.test(page.url ?? '')
})

const canSeeOrgLedger = computed(() => {
  return Boolean(
    ledgerEnabled.value
      && (
        isDirectorLike.value
        || page.props?.auth?.can?.['manage-org-ledger']
      )
  )
})

const profileHref = computed(() => {
  if (!user.value) return null
  if (user.value?.rsi_handle) return route('member.profile', user.value.rsi_handle)
  if (user.value?.id) return `/portal/user/${user.value.id}`

  return null
})
const settingsHref = '/portal/settings'

const directorBadgeLabel = computed(() => {
  if (!isDirectorLike.value) return null

  const roles = user.value?.roles ?? []
  const roleSlugs = roles.map(role => role?.slug ?? role?.name ?? role).filter(Boolean)

  if (roleSlugs.includes('tech_director')) return 'TECH DIRECTOR'
  if (roleSlugs.includes('director')) return 'DIRECTOR'

  return 'DIRECTOR ACCESS'
})

const canManageRolePreview = computed(() => Boolean(rolePreview.value?.canManage))
const previewRoleOptions = computed(() => ([
  { value: '', label: 'Use My Real Access' },
  ...((rolePreview.value?.options ?? []).map(option => ({
    value: option?.value ?? '',
    label: option?.label ?? option?.value ?? 'Unknown role',
  }))),
]))
const activePreviewRoleLabel = computed(() => rolePreview.value?.activeRoleLabel ?? null)
const previewStatusLabel = computed(() => {
  if (activePreviewRoleLabel.value) {
    return `Previewing as ${activePreviewRoleLabel.value}`
  }

  return 'Using your real access'
})
const profileMenuOpen = ref(false)

watch(
  () => rolePreview.value?.activeRoleSlug,
  (nextSlug) => {
    previewRoleSelection.value = nextSlug ?? ''
  },
  { immediate: true }
)

function updateRolePreview(value) {
  const nextValue = typeof value === 'string' ? value : ''

  if (nextValue === (rolePreview.value?.activeRoleSlug ?? '')) {
    return
  }

  router.post(route('role-preview.update'), {
    role_slug: nextValue || null,
  }, {
    preserveScroll: true,
    preserveState: true,
  })
}

const profileEditHref = computed(() => {
  if (!profileHref.value) return null

  try {
    const resolved = new URL(profileHref.value, window.location.origin)
    resolved.searchParams.set('edit', '1')

    return `${resolved.pathname}${resolved.search}`
  } catch {
    const separator = profileHref.value.includes('?') ? '&' : '?'
    return `${profileHref.value}${separator}edit=1`
  }
})

function toggleProfileMenu() {
  profileMenuOpen.value = !profileMenuOpen.value
}

function closeProfileMenu() {
  profileMenuOpen.value = false
}

function visitProfile(href) {
  if (!href) return

  closeProfileMenu()
  closeMobileNav()

  router.visit(href, {
    preserveScroll: true,
    preserveState: true,
  })
}

function handlePointerDown(event) {
  if (!profileMenuOpen.value) return
  if (!event.target?.closest?.('[data-profile-menu-root]')) {
    closeProfileMenu()
  }
}

const archiveCategoryChildren = computed(() => {
  return buildArchiveCategoryChildren(
    archiveNavigation.value?.categories ?? [],
    page.url ?? '',
    window.location.origin,
  )
})

const adminDashboardChildren = computed(() => {
  if (!canSeeEverything.value) {
    return []
  }

  const url = page.url ?? ''
  const adminTabChildren = [
    {
      key: 'admin-users',
      label: 'Users',
      href: route('admin.dashboard', { tab: 'users' }),
      isActive: url === '/portal/admin' || url === '/portal/admin/' || url === '/portal/admin/dashboard' || url === '/portal/admin/dashboard/' || url === '/portal/admin?tab=users' || url === '/portal/admin/dashboard?tab=users',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-squadrons',
      label: 'Squadrons',
      href: route('admin.dashboard', { tab: 'squadrons' }),
      isActive: url === '/portal/admin?tab=squadrons' || url === '/portal/admin/dashboard?tab=squadrons',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-roles',
      label: 'Roles',
      href: route('admin.dashboard', { tab: 'roles' }),
      isActive: url === '/portal/admin?tab=roles' || url === '/portal/admin/dashboard?tab=roles',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-operations',
      label: 'Operations',
      href: route('admin.dashboard', { tab: 'operations' }),
      isActive: url === '/portal/admin?tab=operations' || url === '/portal/admin/dashboard?tab=operations',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-media',
      label: 'Media',
      href: route('admin.dashboard', { tab: 'media' }),
      isActive: url === '/portal/admin?tab=media' || url === '/portal/admin/dashboard?tab=media',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-ledger',
      label: 'Ledger',
      href: route('admin.dashboard', { tab: 'ledger' }),
      isActive: url === '/portal/admin?tab=ledger' || url === '/portal/admin/dashboard?tab=ledger',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-uex',
      label: 'UEX',
      href: route('admin.dashboard', { tab: 'uex' }),
      isActive: url === '/portal/admin?tab=uex' || url === '/portal/admin/dashboard?tab=uex',
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-archive-manage',
      label: 'Archive Management',
      href: route('admin.archive.index'),
      isActive: url.startsWith('/portal/admin/archive') && !url.startsWith('/portal/admin/archive/trash') && !url.startsWith('/portal/admin/archive/audit') && !url.startsWith('/portal/admin/archive/taxonomy'),
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-archive-trash',
      label: 'Archive Trash',
      href: route('admin.archive.trash.index'),
      isActive: url.startsWith('/portal/admin/archive/trash'),
      meta: null,
      showJump: false,
    },
    {
      key: 'admin-archive-audit',
      label: 'Archive Audit',
      href: route('admin.archive.audit.index'),
      isActive: url.startsWith('/portal/admin/archive/audit'),
      meta: null,
      showJump: false,
    },
  ]

  return adminTabChildren
})

const NAV_ICON_PATHS = Object.freeze({
  home: [
    { d: 'M3.75 10.5 12 4l8.25 6.5' },
    { d: 'M5.75 9.75V20h12.5V9.75' },
  ],
  operations: [
    { d: 'M12 3.5v3.25' },
    { d: 'M12 17.25v3.25' },
    { d: 'M3.5 12h3.25' },
    { d: 'M17.25 12h3.25' },
    { d: 'M6.75 6.75l2.2 2.2' },
    { d: 'M15.05 15.05l2.2 2.2' },
    { d: 'M17.25 6.75l-2.2 2.2' },
    { d: 'M8.95 15.05l-2.2 2.2' },
    { d: 'M12 8.25a3.75 3.75 0 1 0 0 7.5a3.75 3.75 0 0 0 0-7.5Z' },
  ],
  operations_dashboard: [
    { d: 'M4.5 19.5h15' },
    { d: 'M7.5 16v-4.5' },
    { d: 'M12 16V8' },
    { d: 'M16.5 16v-6.5' },
    { d: 'M5 6h14' },
  ],
  squadrons: [
    { d: 'M12 3.75 18.5 7.5v9L12 20.25 5.5 16.5v-9L12 3.75Z' },
  ],
  my_squadron: [
    { d: 'M12 3.75 18.5 6v5.5c0 4.05-2.55 7.15-6.5 9.5-3.95-2.35-6.5-5.45-6.5-9.5V6L12 3.75Z' },
    { d: 'M9.25 11.75 11 13.5l3.75-3.75' },
  ],
  members: [
    { d: 'M8 11a3 3 0 1 0 0-6a3 3 0 0 0 0 6Z' },
    { d: 'M16.5 12a2.5 2.5 0 1 0 0-5a2.5 2.5 0 0 0 0 5Z' },
    { d: 'M3.75 19.25a4.75 4.75 0 0 1 8.5-2.9' },
    { d: 'M13.5 18.25a4 4 0 0 1 5.75-1.35' },
  ],
  feedback: [
    { d: 'M5 5h14v10H10l-5 4V5Z' },
    { d: 'M8 9h8M8 12h5' },
  ],
  ledger: [
    { d: 'M6.5 5.25h9.25A2.25 2.25 0 0 1 18 7.5v11.25H8.75A2.25 2.25 0 0 0 6.5 21' },
    { d: 'M6.5 5.25A2.25 2.25 0 0 0 4.25 7.5v11.25A2.25 2.25 0 0 1 6.5 21' },
    { d: 'M8.75 8.75h6.25' },
  ],
  squadron_ledger: [
    { d: 'M4.75 8.5h14.5V19H4.75z' },
    { d: 'M7.5 8.5V6.75A1.75 1.75 0 0 1 9.25 5h5.5a1.75 1.75 0 0 1 1.75 1.75V8.5' },
    { d: 'M10 13h4' },
  ],
  treasury: [
    { d: 'M12 5.5c-4.14 0-7.5 1.46-7.5 3.25S7.86 12 12 12s7.5-1.46 7.5-3.25S16.14 5.5 12 5.5Z' },
    { d: 'M4.5 8.75V12c0 1.79 3.36 3.25 7.5 3.25s7.5-1.46 7.5-3.25V8.75' },
    { d: 'M4.5 12v3.25c0 1.79 3.36 3.25 7.5 3.25s7.5-1.46 7.5-3.25V12' },
  ],
  shop_bag: [
    { d: 'M6.25 8.25h11.5l-.9 10.75H7.15L6.25 8.25Z' },
    { d: 'M8.75 8.25V6.5a3.25 3.25 0 0 1 6.5 0v1.75' },
  ],
  shop_store: [
    { d: 'M4.5 8.5h15l-1 10.5h-13L4.5 8.5Z' },
    { d: 'M6.75 8.5V7a3.25 3.25 0 0 1 3.25-3.25h4A3.25 3.25 0 0 1 17.25 7v1.5' },
  ],
  archive: [
    { d: 'M4.75 7.75h14.5v11.5H4.75z' },
    { d: 'M8.25 7.75V6.25A1.75 1.75 0 0 1 10 4.5h4a1.75 1.75 0 0 1 1.75 1.75v1.5' },
    { d: 'M9.5 12h5' },
  ],
  admin: [
    { d: 'M12 8.75a3.25 3.25 0 1 0 0 6.5a3.25 3.25 0 0 0 0-6.5Z' },
    { d: 'M12 3.75v2.1' },
    { d: 'M12 18.15v2.1' },
    { d: 'M5.65 5.65l1.5 1.5' },
    { d: 'M16.85 16.85l1.5 1.5' },
    { d: 'M3.75 12h2.1' },
    { d: 'M18.15 12h2.1' },
    { d: 'M5.65 18.35l1.5-1.5' },
    { d: 'M16.85 7.15l1.5-1.5' },
  ],
})

function navIconPaths(icon) {
  return NAV_ICON_PATHS[icon] ?? NAV_ICON_PATHS.home
}

function groupHasNotificationDot(group) {
  if (group?.key === 'organization') {
    return pendingSquadronApplications.value > 0 || hasUnreadFeedback.value
  }

  if (group?.key === 'ledgers') {
    return Number(pendingTransferBadges.value.personal ?? 0) > 0
      || (canSeeSquadronLedger.value && Number(pendingTransferBadges.value.squadron ?? 0) > 0)
      || Number(pendingTransferBadges.value.organization ?? 0) > 0
  }

  return false
}

function itemHasNotificationDot(item) {
  if (item?.key === 'my_squadron') {
    return pendingSquadronApplications.value > 0
  }

  return false
}

const navGroups = computed(() => {
  if (!user.value) return []

  const url = page.url

  const groups = [
    {
      key: 'command',
      label: 'Command',
      eyebrow: 'Mission flow',
      tone: 'blue',
      items: [
        {
          key: 'home',
          label: 'Welcome',
          shortLabel: 'Home',
          icon: 'home',
          routeName: 'portal.home',
          params: undefined,
          isActive: /^\/portal\/?(?:\?|$)/.test(url),
          tone: 'blue',
          status: 'Hub',
        },
        {
          key: 'operations_member',
          label: 'Operations',
          shortLabel: 'Ops',
          icon: 'operations',
          routeName: 'operations.member',
          params: undefined,
          isActive:
            url === '/portal/operations' ||
            url === '/portal/operations/' ||
            url.startsWith('/portal/operations?') ||
            /^\/portal\/operations\/\d+/.test(url),
          tone: 'cyan',
          status: 'Live',
        },
        {
          key: 'operations_dashboard',
          label: 'Operations Dashboard',
          shortLabel: 'Ops Dash',
          icon: 'operations_dashboard',
          routeName: 'operations.index',
          params: undefined,
          isActive: url === '/portal/operations/dashboard' || url === '/portal/operations/dashboard/' || url.startsWith('/portal/operations/dashboard?'),
          show: canSeeOperationsDashboard.value,
          tone: 'magenta',
          status: 'Officer',
        },
      ],
    },
    {
      key: 'organization',
      label: 'Organization',
      eyebrow: 'People + units',
      tone: 'indigo',
      items: [
        {
          key: 'squadrons_index',
          label: 'Squadrons',
          shortLabel: 'Squads',
          icon: 'squadrons',
          routeName: 'squadrons.index',
          params: undefined,
          isActive: url === '/portal/squadrons' || url.startsWith('/portal/squadrons?'),
          tone: 'indigo',
          status: 'Units',
        },
        {
          key: 'my_squadron',
          label: 'My Squadron',
          shortLabel: 'Squad',
          icon: 'my_squadron',
          routeName: 'squadrons.show',
          params: mySquadron.value ? mySquadron.value.slug : undefined,
          isActive: mySquadron.value ? url === `/portal/squadrons/${mySquadron.value.slug}` : false,
          show: !!mySquadron.value,
          tone: 'cyan',
          status: 'Assigned',
          notificationDot: itemHasNotificationDot({ key: 'my_squadron' }),
        },
        {
          key: 'members_index',
          label: 'Members',
          shortLabel: 'Members',
          icon: 'members',
          routeName: 'members.index',
          params: undefined,
          isActive: url === '/portal/members' || url === '/portal/members/' || url.startsWith('/portal/members?'),
          tone: 'blue',
          status: 'Roster',
        },
        {
          key: 'marketplace',
          label: 'Marketplace',
          shortLabel: 'Market',
          icon: 'shop_bag',
          internalHref: '/portal/marketplace',
          isActive: /^\/portal\/marketplace(?:[/?]|$)/.test(url),
          tone: 'indigo',
        },
        {
          key: 'feedback',
          label: 'Feedback',
          shortLabel: 'Feedback',
          icon: 'feedback',
          internalHref: '/portal/feedback',
          isActive: /^\/portal\/feedback(?:[/?]|$)/.test(url),
          tone: 'indigo',
          notificationDot: hasUnreadFeedback.value,
          notificationLabel: 'Unread replies',
        },
      ],
    },
    {
      key: 'ledgers',
      label: 'Assets & Funds',
      eyebrow: 'Personal + shared assets',
      tone: 'amber',
      show: ledgerEnabled.value,
      items: [
        {
          key: 'ledger',
          label: 'My Assets & Funds',
          shortLabel: 'Assets',
          icon: 'ledger',
          routeName: 'ledger.index',
          params: undefined,
          isActive: url === '/portal/ledger' || url === '/portal/ledger/' || url.startsWith('/portal/ledger?'),
          tone: 'indigo',
          status: 'Personal',
          badge: navBadgeLabel(pendingTransferBadges.value.personal),
        },
        {
          key: 'squadron_ledger',
          label: 'Squadron Assets & Funds',
          shortLabel: 'Assets',
          icon: 'squadron_ledger',
          routeName: mySquadronLedgerRouteName.value,
          params: mySquadronLedgerRouteParams.value,
          isActive: squadronLedgerActive.value,
          show: canSeeSquadronLedger.value,
          tone: 'cyan',
          status: 'Squadron',
          badge: navBadgeLabel(pendingTransferBadges.value.squadron),
        },
        {
          key: 'org_ledger',
          label: 'Horizon Treasury',
          shortLabel: 'Horizon',
          icon: 'treasury',
          routeName: 'organization.ledger',
          params: undefined,
          isActive: url === '/portal/organization/ledger' || url === '/portal/organization/ledger/' || url.startsWith('/portal/organization/ledger?'),
          show: canSeeOrgLedger.value,
          tone: 'amber',
          status: 'Org',
          badge: navBadgeLabel(pendingTransferBadges.value.organization),
        },
      ],
    },
    {
      key: 'shop',
      label: 'Shop',
      eyebrow: 'Official merch',
      tone: 'cyan',
      items: [
        {
          key: 'eu_shop',
          label: 'EU Shop',
          shortLabel: 'EU Shop',
          icon: 'shop_bag',
          href: 'https://horizon-interstellar.myspreadshop.net/',
          isActive: false,
          tone: 'cyan',
          status: 'Europe',
        },
        {
          key: 'us_shop',
          label: 'US Shop',
          shortLabel: 'US Shop',
          icon: 'shop_store',
          href: 'https://horizon-interstellar.myspreadshop.com/',
          isActive: false,
          tone: 'blue',
          status: 'United States',
        },
      ],
    },
    {
      key: 'archive',
      label: 'Archive',
      eyebrow: 'Docs + records',
      tone: 'magenta',
      items: [
        {
          key: 'archive',
          label: 'Horizon Archive',
          shortLabel: 'Archive',
          icon: 'archive',
          routeName: 'archive.index',
          params: undefined,
          isActive: url === '/portal/archive' || url === '/portal/archive/' || url.startsWith('/portal/archive?') || url.startsWith('/portal/archive/'),
          tone: 'magenta',
          status: 'Docs',
          children: archiveCategoryChildren.value,
        },
      ],
    },
    {
      key: 'system',
      label: 'System',
      eyebrow: 'Director tools',
      show: canSeeEverything.value,
      tone: 'red',
      items: [
        {
          key: 'admin_dashboard',
          label: 'Admin Dashboard',
          shortLabel: 'Admin',
          icon: 'admin',
          routeName: 'admin.dashboard',
          params: undefined,
          isActive: url.startsWith('/portal/admin'),
          tone: 'red',
          status: 'Admin',
          children: adminDashboardChildren.value,
        },
      ],
    },
  ]

  return groups
    .filter(group => group.show !== false)
    .map(group => ({
      ...group,
      items: group.items.filter(item => item.show !== false),
    }))
    .filter(group => group.items.length > 0)
})

const mobileOpen = ref(false)
const mobileMenuTrigger = ref(null)
const mobileMenuClose = ref(null)
const mobileDrawer = ref(null)
const desktopExpanded = ref(true)
let desktopViewport
let ownsScrollLock = false
const manuallyExpandedGroups = ref(new Set())
const manuallyCollapsedGroups = ref(new Set())
const manuallyExpandedItems = ref(new Set())
const manuallyCollapsedItems = ref(new Set())

const activeGroupKeys = computed(() => new Set(
  navGroups.value
    .filter(group => group.items.some(item => item.isActive))
    .map(group => group.key)
))

async function openMobileNav() {
  if (mobileOpen.value) return
  mobileOpen.value = true
  ownsScrollLock = !document.documentElement.classList.contains('overflow-hidden')
  document.documentElement.classList.add('overflow-hidden')
  await nextTick()
  mobileMenuClose.value?.$el.focus()
}

async function closeMobileNav(restoreFocus = true) {
  if (!mobileOpen.value) return
  mobileOpen.value = false
  closeProfileMenu()
  unlockMobileScroll()
  if (restoreFocus) {
    await nextTick()
    mobileMenuTrigger.value?.$el.focus()
  }
}

function unlockMobileScroll() {
  if (!ownsScrollLock) return
  document.documentElement.classList.remove('overflow-hidden')
  ownsScrollLock = false
}

function handleViewportChange(event) {
  if (event.matches) closeMobileNav(false)
}

function trapMobileTab(event) {
  const controls = [...(mobileDrawer.value?.querySelectorAll('a[href], button:not(:disabled), input:not(:disabled), [tabindex="0"]') ?? [])]
    .filter(control => control.tabIndex >= 0 && control.getClientRects().length)
  const first = controls[0]
  const last = controls.at(-1)

  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last?.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first?.focus()
  }
}

function toggleDesktopNav() {
  closeProfileMenu()
  desktopExpanded.value = !desktopExpanded.value

  try {
    window.localStorage.setItem('horizon.sidebar.expanded', desktopExpanded.value ? '1' : '0')
  } catch {
    // Local storage is optional.
  }
}

function toggleGroup(group) {
  const nextExpanded = new Set(manuallyExpandedGroups.value)
  const nextCollapsed = new Set(manuallyCollapsedGroups.value)

  if (groupIsOpen(group)) {
    nextExpanded.delete(group.key)
    nextCollapsed.add(group.key)
  } else {
    nextCollapsed.delete(group.key)
    nextExpanded.add(group.key)
  }

  manuallyExpandedGroups.value = nextExpanded
  manuallyCollapsedGroups.value = nextCollapsed
}

function groupIsActive(group) {
  return activeGroupKeys.value.has(group.key)
}

function groupIsOpen(group) {
  if (manuallyCollapsedGroups.value.has(group.key)) {
    return false
  }

  return groupIsActive(group) || manuallyExpandedGroups.value.has(group.key)
}

function toggleItem(item) {
  const nextExpanded = new Set(manuallyExpandedItems.value)
  const nextCollapsed = new Set(manuallyCollapsedItems.value)

  if (itemIsOpen(item)) {
    nextExpanded.delete(item.key)
    nextCollapsed.add(item.key)
  } else {
    nextCollapsed.delete(item.key)
    nextExpanded.add(item.key)
  }

  manuallyExpandedItems.value = nextExpanded
  manuallyCollapsedItems.value = nextCollapsed
}

function openDesktopItem(group, item) {
  if (desktopExpanded.value) {
    toggleItem(item)
    return
  }

  toggleDesktopNav()
  if (!groupIsOpen(group)) toggleGroup(group)
  if (!itemIsOpen(item)) toggleItem(item)
}

function getItemHref(item) {
  if (item.internalHref) return item.internalHref
  if (item.href) return item.href

  return route(item.routeName, item.params)
}

function itemHasOpenChildren(item) {
  return computeItemHasOpenChildren(item)
}

function itemRowTogglesChildren(item) {
  return computeItemRowTogglesChildren(item)
}

function itemIsOpen(item) {
  return computeItemIsOpen(item, manuallyExpandedItems.value, manuallyCollapsedItems.value)
}

function itemChildrenAreOpen(item) {
  return computeItemChildrenAreOpen(item, manuallyExpandedItems.value, manuallyCollapsedItems.value)
}

function itemChildListIsOpen(item) {
  return computeItemChildListIsOpen(item, manuallyExpandedItems.value, manuallyCollapsedItems.value)
}

function sidebarExpansionContext(url) {
  const value = String(url ?? '')

  if (value.startsWith('/portal/archive')) return 'archive'
  if (value.startsWith('/portal/admin')) return 'admin'

  return null
}

function archiveCategoryRowClass(item) {
  if (item.isActive) {
    return 'bg-[color:var(--color-panel-active)] text-horizon-white'
  }

  if (itemChildrenAreOpen(item)) {
    return 'bg-[color:var(--color-panel-open)] text-text-secondary'
  }

  return 'text-text-secondary hover:bg-[color:var(--color-hover-frost)] hover:text-horizon-white'
}

function archiveCategoryMetaClass(item) {
  if (item.isActive) {
    return 'text-horizon-white/80'
  }

  if (itemChildrenAreOpen(item)) {
    return 'text-text-secondary'
  }

  return 'text-text-muted'
}

function archiveTopicRowClass(item) {
  if (item.isActive) {
    return 'bg-[color:var(--color-panel-active)] text-horizon-white'
  }

  if (itemChildrenAreOpen(item)) {
    return 'bg-[color:var(--color-panel-open)] text-text-secondary'
  }

  return 'text-text-muted hover:bg-[color:var(--color-hover-frost)] hover:text-text-secondary'
}

function archiveTopicMetaClass(item) {
  if (item.isActive) {
    return 'text-horizon-white/80'
  }

  if (itemChildrenAreOpen(item)) {
    return 'text-text-secondary'
  }

  return 'text-text-muted'
}

function archiveEntryRowClass(item) {
  if (item.isActive) {
    return 'bg-[color:var(--color-panel-active)] text-horizon-white'
  }

  return 'text-text-muted hover:bg-[color:var(--color-hover-frost)] hover:text-text-secondary'
}

function groupLabelClass(group) {
  return groupIsActive(group)
    ? 'text-horizon-white'
    : 'text-text-muted hover:text-text-secondary'
}

function itemRowClass(item) {
  if (item.isActive) {
    return 'bg-[color:var(--color-panel-active)] text-horizon-white'
  }

  return 'text-text-secondary hover:bg-[color:var(--color-hover-frost)] hover:text-horizon-white'
}

function activeRailClass(item) {
  const tone = item?.tone ?? 'blue'

  switch (tone) {
    case 'magenta':
      return 'bg-[color:var(--horizon-sunset-magenta)]'
    case 'indigo':
      return 'bg-[color:var(--horizon-sunset-indigo)]'
    case 'red':
      return 'bg-red-300'
    case 'cyan':
    case 'blue':
    default:
      return 'bg-[color:var(--horizon-sunset-blue)]'
  }
}

watch(
  () => page.url,
  (nextUrl, previousUrl) => {
    closeProfileMenu()
    if (nextUrl !== previousUrl) closeMobileNav(false)
    const nextContext = sidebarExpansionContext(nextUrl)
    const previousContext = sidebarExpansionContext(previousUrl)

    if (nextContext !== previousContext) {
      manuallyExpandedGroups.value = new Set()
      manuallyCollapsedGroups.value = new Set()
      manuallyExpandedItems.value = new Set()
      manuallyCollapsedItems.value = new Set()
    }
  }
)

function handleKeydown(event) {
  if (event.key !== 'Escape' || event.defaultPrevented) return
  if (profileMenuOpen.value) {
    const trigger = [...document.querySelectorAll('[data-profile-menu-root] button[aria-expanded="true"]')]
      .find(control => control.getClientRects().length)
    closeProfileMenu()
    trigger?.focus()
    return
  }

  if (mobileOpen.value) closeMobileNav()
}

onMounted(() => {
  desktopViewport = window.matchMedia('(min-width: 48rem)')
  desktopViewport.addEventListener('change', handleViewportChange)
  window.addEventListener('keydown', handleKeydown)
  document.addEventListener('mousedown', handlePointerDown)

  try {
    const savedValue = window.localStorage.getItem('horizon.sidebar.expanded')

    if (savedValue === '0') {
      desktopExpanded.value = false
    }

    if (savedValue === '1') {
      desktopExpanded.value = true
    }
  } catch {
    // Local storage is optional.
  }
})

onBeforeUnmount(() => {
  desktopViewport?.removeEventListener('change', handleViewportChange)
  unlockMobileScroll()
  window.removeEventListener('keydown', handleKeydown)
  document.removeEventListener('mousedown', handlePointerDown)
})
</script>

<template>
  <header v-if="user" class="hz-shell-header sticky top-0 z-[35] flex items-center justify-between gap-3 border-b pb-2 pl-[max(0.75rem,env(safe-area-inset-left))] pr-[max(0.75rem,env(safe-area-inset-right))] pt-[max(0.5rem,env(safe-area-inset-top))] md:hidden">
    <HorizonButton ref="mobileMenuTrigger" type="button" variant="ghost" size="sm" class="inline-flex min-h-11 items-center gap-2" aria-controls="horizon-mobile-navigation" :aria-expanded="mobileOpen" @click="openMobileNav">
      <svg viewBox="0 0 24 24" class="size-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <path d="M4 6h16M4 12h16M4 18h16" />
      </svg>
      Menu
      <span v-if="hasUnreadFeedback" class="size-2.5 shrink-0 rounded-md bg-red-500">
        <span class="sr-only">Unread feedback replies</span>
      </span>
    </HorizonButton>
    <Link :href="route('portal.home')" aria-label="Horizon home" class="min-w-0 rounded-md focus-visible:outline-2 focus-visible:outline-[color:var(--horizon-sunset-blue)]">
      <img src="/images/PNG_Horizontally_Logo.png" alt="" class="h-8 max-w-32 object-contain object-right" />
    </Link>
  </header>

  <!-- Mobile drawer -->
  <div
    v-if="user && mobileOpen"
    class="fixed inset-x-0 top-0 z-[70] h-dvh md:hidden"
  >
    <div
      class="hz-overlay-scrim absolute inset-0 backdrop-blur-sm"
      @click="closeMobileNav"
    ></div>

    <aside id="horizon-mobile-navigation" ref="mobileDrawer" role="dialog" aria-modal="true" aria-label="Horizon navigation" class="hz-shell-surface absolute inset-y-0 left-0 w-80 max-w-[calc(100%-1.75rem)] overflow-hidden rounded-r-md border-r backdrop-blur-xl motion-safe:animate-[hz-slide-in-left_180ms_ease-out]" @keydown.tab="trapMobileTab">
      <div class="flex h-full min-h-0 flex-col">
        <header class="hz-shell-header flex shrink-0 items-center justify-between gap-3 border-b px-3 pb-2 pt-[max(0.5rem,env(safe-area-inset-top))]">
          <img src="/images/PNG_Horizontally_Logo.png" alt="Horizon Interstellar" class="h-9 min-w-0 max-w-40 object-contain object-left" />
          <HorizonButton ref="mobileMenuClose" type="button" variant="ghost" size="sm" class="inline-flex size-11 shrink-0 items-center justify-center" aria-label="Close navigation" @click="closeMobileNav()">
            <svg viewBox="0 0 24 24" class="size-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
              <path d="m6 6 12 12M18 6 6 18" />
            </svg>
          </HorizonButton>
        </header>

        <nav aria-label="Main navigation" class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto overscroll-contain p-3">
          <section
            v-for="group in navGroups"
            :key="group.key"
            class="hz-divider-subtle space-y-1 border-b pb-2 last:border-0"
          >
            <button
              type="button"
              class="hz-shell-hover flex min-h-10 w-full items-center justify-between rounded-md px-2 text-left text-[11px] font-bold uppercase tracking-[0.16em] transition"
              :class="groupLabelClass(group)"
              :aria-expanded="groupIsOpen(group)"
              @click="toggleGroup(group)"
            >
              <span class="flex min-w-0 items-center gap-2">
                <span class="truncate">{{ group.label }}</span>
                <span
                  v-if="groupHasNotificationDot(group)"
                  class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                />
              </span>
              <svg viewBox="0 0 16 16" class="size-4 shrink-0 transition-transform" :class="groupIsOpen(group) ? 'rotate-90' : ''" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 4 4 4-4 4" /></svg>
            </button>

            <div v-if="groupIsOpen(group)" class="space-y-1">
              <template
                v-for="item in group.items"
                :key="item.key"
              >
                <div
                  v-if="!item.href && itemHasOpenChildren(item)"
                  class="flex items-center gap-1"
                >
                  <button
                    v-if="itemRowTogglesChildren(item)"
                    type="button"
                    class="group relative flex min-w-0 flex-1 items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-semibold transition"
                    :class="itemRowClass(item)"
                    :aria-expanded="itemChildListIsOpen(item) ? 'true' : 'false'"
                    @click="toggleItem(item)"
                  >
                    <span
                      v-if="item.isActive"
                      class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                      :class="activeRailClass(item)"
                    />

                    <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                      <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-mobile-link-${index}`" :d="path.d" />
                      </svg>
                    </span>

                    <span class="flex min-w-0 flex-1 items-center gap-2">
                      <span class="truncate">{{ item.label }}</span>
                      <span
                        v-if="item.notificationDot"
                        class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                      />
                    </span>

                    <span
                      v-if="item.badge"
                      class="grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                    >
                      {{ item.badge }}
                    </span>
                  </button>

                  <Link
                    v-else
                    :href="getItemHref(item)"
                    :aria-current="item.isActive ? 'page' : undefined"
                    class="group relative flex min-w-0 flex-1 items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-semibold transition"
                    :class="itemRowClass(item)"
                    @click="closeMobileNav"
                  >
                    <span
                      v-if="item.isActive"
                      class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                      :class="activeRailClass(item)"
                    />

                    <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                      <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-mobile-link-${index}`" :d="path.d" />
                      </svg>
                    </span>

                    <span class="flex min-w-0 flex-1 items-center gap-2">
                      <span class="truncate">{{ item.label }}</span>
                      <span
                        v-if="item.notificationDot"
                        class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                      />
                    </span>

                    <span
                      v-if="item.badge"
                      class="grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                    >
                      {{ item.badge }}
                    </span>
                  </Link>

                  <button
                    type="button"
                    class="hz-shell-hover shrink-0 rounded-sm px-2 py-1.5 text-xs font-bold text-text-muted transition hover:text-text-secondary"
                    :aria-label="`Toggle ${item.label} links`"
                    :aria-expanded="itemChildListIsOpen(item)"
                    @click.stop="toggleItem(item)"
                  >
                    <span class="block transition-transform" :class="itemChildListIsOpen(item) ? 'rotate-90' : ''">›</span>
                  </button>
                </div>

                <Link
                  v-else-if="!item.href"
                  :href="getItemHref(item)"
                  :aria-current="item.isActive ? 'page' : undefined"
                  class="group relative flex items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-semibold transition"
                  :class="itemRowClass(item)"
                  @click="closeMobileNav"
                >
                  <span
                    v-if="item.isActive"
                    class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                    :class="activeRailClass(item)"
                  />

                  <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                    <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-mobile-link-${index}`" :d="path.d" />
                    </svg>
                  </span>

                  <span class="flex min-w-0 flex-1 items-center gap-2">
                    <span class="truncate">{{ item.label }}</span>
                    <span
                      v-if="item.notificationDot"
                      class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                    ><span v-if="item.notificationLabel" class="sr-only">{{ item.notificationLabel }}</span></span>
                  </span>

                  <span
                    v-if="item.badge"
                    class="grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                  >
                    {{ item.badge }}
                  </span>
                </Link>

                <a
                  v-else
                  :href="item.href"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="group relative flex items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-semibold text-text-secondary transition hover:bg-[color:var(--color-hover-frost)] hover:text-horizon-white"
                  @click="closeMobileNav"
                >
                  <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                    <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-mobile-external-${index}`" :d="path.d" />
                    </svg>
                  </span>

                  <span class="min-w-0 flex-1 truncate">
                    {{ item.label }}
                  </span>

                  <span class="text-sm text-text-muted">↗</span>
                </a>

                <div
                  v-if="itemChildListIsOpen(item)"
                  class="hz-divider-subtle ml-6 mt-1 space-y-1 border-l pl-3"
                >
                  <div
                    v-for="child in item.children"
                    :key="child.key"
                    class="space-y-1"
                  >
                    <div class="flex items-center gap-1">
                      <Link
                        v-if="!(child.topics?.length || child.entries?.length)"
                        :href="child.href"
                        class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                        :class="archiveCategoryRowClass(child)"
                        @click="closeMobileNav"
                      >
                        <div class="flex items-center justify-between gap-2">
                          <span class="truncate">{{ child.label }}</span>
                          <span v-if="child.meta" class="shrink-0 text-[10px]" :class="archiveCategoryMetaClass(child)">{{ child.meta }}</span>
                        </div>
                      </Link>

                      <button
                        v-else
                        type="button"
                        class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                        :class="archiveCategoryRowClass(child)"
                        :aria-expanded="itemChildrenAreOpen(child)"
                        @click="toggleItem(child)"
                      >
                        <div class="flex items-center justify-between gap-2">
                          <span class="truncate">{{ child.label }}</span>
                          <span v-if="child.meta" class="shrink-0 text-[10px]" :class="archiveCategoryMetaClass(child)">{{ child.meta }}</span>
                        </div>
                      </button>

                    </div>

                    <div
                      v-if="itemChildrenAreOpen(child) && (child.entries?.length || child.topics?.length)"
                      class="hz-divider-subtle ml-3 space-y-1 border-l pl-2"
                    >
                      <Link
                        v-for="entry in child.entries"
                        :key="entry.key"
                        :href="entry.href"
                        :aria-current="entry.isActive ? 'page' : undefined"
                        class="block rounded-sm px-2 py-1.5 text-[11px] font-semibold leading-4 transition"
                        :class="archiveEntryRowClass(entry)"
                      >
                        {{ entry.label }}
                      </Link>

                      <div
                        v-for="topic in child.topics"
                        :key="topic.key"
                        class="space-y-1"
                      >
                        <div class="flex items-center gap-1">
                          <button
                            type="button"
                            class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                            :class="archiveTopicRowClass(topic)"
                            :aria-expanded="itemChildrenAreOpen(topic)"
                            @click="toggleItem(topic)"
                          >
                            <div class="flex items-center justify-between gap-2">
                              <span class="truncate">{{ topic.label }}</span>
                              <span v-if="topic.meta" class="shrink-0 text-[10px]" :class="archiveTopicMetaClass(topic)">{{ topic.meta }}</span>
                            </div>
                          </button>

                        </div>

                        <div
                          v-if="itemChildrenAreOpen(topic) && topic.entries?.length"
                          class="hz-divider-subtle ml-3 space-y-1 border-l pl-2"
                        >
                          <Link
                            v-for="entry in topic.entries"
                            :key="entry.key"
                            :href="entry.href"
                            :aria-current="entry.isActive ? 'page' : undefined"
                            class="block rounded-sm px-2 py-1.5 text-[11px] font-semibold leading-4 transition"
                            :class="archiveEntryRowClass(entry)"
                          >
                            {{ entry.label }}
                          </Link>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </template>
            </div>
          </section>
        </nav>

        <div data-profile-menu-root class="hz-shell-header relative shrink-0 border-t px-3 pt-2 pb-[max(0.5rem,env(safe-area-inset-bottom))]">
          <button
            type="button"
            class="flex w-full items-center gap-3 rounded-md px-1 py-1 text-left transition hover:bg-[color:var(--color-hover-frost)]"
            aria-label="Profile menu"
            :aria-expanded="profileMenuOpen"
            @click="toggleProfileMenu"
          >
            <span class="block shrink-0" title="Open profile menu">
              <img
                v-if="user.discord_avatar"
                :src="user.discord_avatar"
                alt=""
                class="h-11 w-11 rounded-xl object-cover"
              />

              <span
                v-else
                class="hz-shell-avatar flex h-11 w-11 items-center justify-center rounded-xl text-sm font-black"
              >
                {{ String(user.rsi_handle ?? user.discord_name ?? 'M').slice(0, 1).toUpperCase() }}
              </span>
            </span>

            <span class="min-w-0 flex-1">
              <span
                class="block truncate text-sm font-bold text-horizon-white"
                :style="userNameColor ? { color: userNameColor } : undefined"
              >
                {{ user.rsi_handle ?? user.discord_name ?? 'Member' }}
              </span>

              <span class="block truncate text-sm text-text-secondary">
                {{ rankName }}<span v-if="directorBadgeLabel"> · {{ directorBadgeLabel }}</span>
              </span>
            </span>

            <span class="text-sm text-text-muted transition-transform" :class="profileMenuOpen ? 'rotate-180' : ''">⌃</span>
          </button>

          <div
            v-if="profileMenuOpen"
            class="hz-popover-surface absolute inset-x-3 bottom-full z-20 mb-2 rounded-md p-2 backdrop-blur-xl"
          >
            <div class="space-y-2">
              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(profileHref)"
              >
                <span>View Profile</span>
                <span class="text-text-muted" aria-hidden="true">↗</span>
              </button>

              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(settingsHref)"
              >
                <span>Settings</span>
                <span class="text-text-muted" aria-hidden="true">⚙</span>
              </button>

              <button
                v-if="profileEditHref"
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(profileEditHref)"
              >
                <span>Edit Profile</span>
                <span class="text-text-muted" aria-hidden="true">✎</span>
              </button>

              <Link
                :href="route('logout')"
                method="post"
                as="button"
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-red-300 transition hover:bg-red-500/10"
              >
                Log out
                <span aria-hidden="true">⇥</span>
              </Link>
            </div>

            <div v-if="canManageRolePreview" class="hz-divider-subtle mt-3 border-t pt-3">
              <div class="text-[11px] font-black uppercase tracking-[0.2em] text-text-muted">
                Role Preview
              </div>
              <div class="mt-1 text-xs text-text-secondary">
                {{ previewStatusLabel }}
              </div>
              <div class="mt-3">
                <HorizonSelect
                  v-model="previewRoleSelection"
                  :options="previewRoleOptions"
                  placeholder="Select a role"
                  @update:model-value="updateRolePreview"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </aside>
  </div>

  <!-- Desktop expandable sidebar -->
  <aside
    v-if="user"
    class="sticky top-0 z-[35] hidden h-dvh shrink-0 motion-safe:transition-[width] motion-safe:duration-200 md:block"
    :class="desktopExpanded ? 'w-[17rem]' : 'w-[4.75rem]'"
  >
    <div class="hz-shell-surface relative h-full border-r backdrop-blur-xl">
      <div class="relative flex h-full min-h-0 flex-col">
        <header class="hz-shell-header flex shrink-0 items-center gap-2 border-b px-3 py-2" :class="desktopExpanded ? 'justify-between' : 'flex-col'">
          <Link :href="route('portal.home')" aria-label="Horizon home" class="min-w-0 rounded-md px-1 focus-visible:outline-2 focus-visible:outline-[color:var(--horizon-sunset-blue)]">
            <img :src="desktopExpanded ? '/images/PNG_Horizontally_Logo.png' : '/images/PNG_Symbolly_logo.png'" alt="" class="h-9 object-contain object-left" :class="desktopExpanded ? 'max-w-full' : 'w-9'" />
          </Link>
          <HorizonButton type="button" variant="ghost" size="xs" class="inline-flex size-9 shrink-0 items-center justify-center" :aria-label="desktopExpanded ? 'Collapse sidebar' : 'Expand sidebar'" aria-controls="horizon-desktop-navigation" :aria-expanded="desktopExpanded" @click="toggleDesktopNav">
            <svg viewBox="0 0 24 24" class="size-4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path :d="desktopExpanded ? 'm15 6-6 6 6 6' : 'm9 6 6 6-6 6'" />
            </svg>
          </HorizonButton>
        </header>

        <nav id="horizon-desktop-navigation" aria-label="Main navigation" class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto overscroll-contain p-2" :class="desktopExpanded ? 'px-3' : ''">
          <section
            v-for="group in navGroups"
            :key="group.key"
            class="hz-divider-subtle space-y-1 border-b pb-2 last:border-0"
          >
            <button
              v-if="desktopExpanded"
              type="button"
              class="hz-shell-hover flex min-h-8 w-full items-center justify-between rounded-md px-2 text-left text-[11px] font-bold uppercase tracking-[0.16em] transition"
              :class="groupLabelClass(group)"
              :aria-expanded="groupIsOpen(group)"
              @click="toggleGroup(group)"
            >
              <span class="flex min-w-0 items-center gap-2">
                <span class="truncate">{{ group.label }}</span>
                <span
                  v-if="groupHasNotificationDot(group)"
                  class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                />
              </span>
              <svg viewBox="0 0 16 16" class="size-4 shrink-0 transition-transform" :class="groupIsOpen(group) ? 'rotate-90' : ''" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 4 4 4-4 4" /></svg>
            </button>

            <div
              v-if="desktopExpanded ? groupIsOpen(group) : true"
              class="space-y-1"
            >
              <template
                v-for="item in group.items"
                :key="item.key"
              >
                <div
                  v-if="!item.href && itemHasOpenChildren(item)"
                  class="flex items-center gap-1"
                >
                  <button
                    v-if="itemRowTogglesChildren(item)"
                    type="button"
                    class="group relative flex min-w-0 flex-1 items-center rounded-md text-sm font-semibold transition"
                    :class="[
                      desktopExpanded ? 'gap-2.5 px-2.5 py-1.5' : 'justify-center p-1.5',
                      itemRowClass(item)
                    ]"
                    :title="desktopExpanded ? undefined : item.label"
                    :aria-expanded="desktopExpanded && itemChildListIsOpen(item)"
                    @click="openDesktopItem(group, item)"
                  >
                    <span v-if="!desktopExpanded && (item.badge || item.notificationDot)" class="absolute right-1 top-1 size-2 rounded-md bg-red-500">
                      <span class="sr-only">Pending activity</span>
                    </span>
                    <span
                      v-if="item.isActive"
                      class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                      :class="activeRailClass(item)"
                    />

                    <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                      <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-desktop-link-${index}`" :d="path.d" />
                      </svg>
                    </span>

                    <span
                      class="min-w-0 flex-1 transition-all duration-200"
                      :class="desktopExpanded ? 'opacity-100' : 'sr-only'"
                    >
                      <span class="flex min-w-0 items-center gap-2">
                        <span class="truncate">{{ item.label }}</span>
                        <span
                          v-if="item.notificationDot"
                          class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                        />
                      </span>
                    </span>

                    <span
                      v-if="desktopExpanded && item.badge"
                      class="ml-auto grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                    >
                      {{ item.badge }}
                    </span>
                  </button>

                  <Link
                    v-else
                    :href="getItemHref(item)"
                    :aria-current="item.isActive ? 'page' : undefined"
                    class="group relative flex min-w-0 flex-1 items-center rounded-md text-sm font-semibold transition"
                    :class="[
                      desktopExpanded ? 'gap-2.5 px-2.5 py-1.5' : 'justify-center p-1.5',
                      itemRowClass(item)
                    ]"
                    :title="desktopExpanded ? undefined : item.label"
                  >
                    <span v-if="!desktopExpanded && (item.badge || item.notificationDot)" class="absolute right-1 top-1 size-2 rounded-md bg-red-500">
                      <span class="sr-only">Pending activity</span>
                    </span>
                    <span
                      v-if="item.isActive"
                      class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                      :class="activeRailClass(item)"
                    />

                    <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                      <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-desktop-link-${index}`" :d="path.d" />
                      </svg>
                    </span>

                    <span
                      class="min-w-0 flex-1 transition-all duration-200"
                      :class="desktopExpanded ? 'opacity-100' : 'sr-only'"
                    >
                      <span class="flex min-w-0 items-center gap-2">
                        <span class="truncate">{{ item.label }}</span>
                        <span
                          v-if="item.notificationDot"
                          class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                        />
                      </span>
                    </span>

                    <span
                      v-if="desktopExpanded && item.badge"
                      class="ml-auto grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                    >
                      {{ item.badge }}
                    </span>
                  </Link>

                  <button
                    v-if="desktopExpanded"
                    type="button"
                    class="hz-shell-hover shrink-0 rounded-sm px-2 py-1.5 text-xs font-bold text-text-muted transition hover:text-text-secondary"
                    :aria-label="`Toggle ${item.label} links`"
                    :aria-expanded="itemChildListIsOpen(item)"
                    @click.stop="toggleItem(item)"
                  >
                    <span class="block transition-transform" :class="itemChildListIsOpen(item) ? 'rotate-90' : ''">›</span>
                  </button>
                </div>

                <Link
                  v-else-if="!item.href"
                  :href="getItemHref(item)"
                  :aria-current="item.isActive ? 'page' : undefined"
                  class="group relative flex items-center rounded-md text-sm font-semibold transition"
                  :class="[
                    desktopExpanded ? 'gap-2.5 px-2.5 py-1.5' : 'justify-center p-1.5',
                    itemRowClass(item)
                  ]"
                  :title="desktopExpanded ? undefined : item.label"
                >
                  <span v-if="!desktopExpanded && (item.badge || item.notificationDot)" class="absolute right-1 top-1 size-2 rounded-md bg-red-500">
                    <span v-if="!item.notificationLabel" class="sr-only">Pending activity</span>
                  </span>
                  <span
                    v-if="item.isActive"
                    class="absolute left-0 top-1/2 h-7 w-1 -translate-y-1/2 rounded-r-md"
                    :class="activeRailClass(item)"
                  />

                  <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                    <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-desktop-link-${index}`" :d="path.d" />
                    </svg>
                  </span>

                  <span
                    class="min-w-0 flex-1 transition-all duration-200"
                    :class="desktopExpanded ? 'opacity-100' : 'sr-only'"
                  >
                    <span class="flex min-w-0 items-center gap-2">
                      <span class="truncate">{{ item.label }}</span>
                      <span
                        v-if="item.notificationDot"
                        class="h-2.5 w-2.5 shrink-0 rounded-md bg-red-500"
                      ><span v-if="item.notificationLabel" class="sr-only">{{ item.notificationLabel }}</span></span>
                    </span>
                  </span>

                  <span
                    v-if="desktopExpanded && item.badge"
                    class="ml-auto grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
                  >
                    {{ item.badge }}
                  </span>
                </Link>

                <a
                  v-else
                  :href="item.href"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="group relative flex items-center rounded-md text-base font-semibold text-text-secondary transition hover:bg-[color:var(--color-hover-frost)] hover:text-horizon-white"
                  :class="desktopExpanded ? 'gap-2.5 px-2.5 py-1.5' : 'justify-center p-1.5'"
                  :title="desktopExpanded ? undefined : item.label"
                >
                  <span class="hz-shell-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                    <svg viewBox="0 0 24 24" class="h-[18px] w-[18px]" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path v-for="(path, index) in navIconPaths(item.icon)" :key="`${item.key}-desktop-external-${index}`" :d="path.d" />
                    </svg>
                  </span>

                  <span
                    class="min-w-0 flex-1 truncate transition-all duration-200"
                    :class="desktopExpanded ? 'opacity-100' : 'sr-only'"
                  >
                    {{ item.label }}
                  </span>

                  <span
                    v-if="desktopExpanded"
                    class="ml-auto text-sm text-text-muted"
                  >
                    ↗
                  </span>
                </a>

                <div
                  v-if="desktopExpanded && itemChildListIsOpen(item)"
                  class="hz-divider-subtle ml-6 mt-1 space-y-1 border-l pl-3"
                >
                  <div
                    v-for="child in item.children"
                    :key="child.key"
                    class="space-y-1"
                  >
                    <div class="flex items-center gap-1">
                      <Link
                        v-if="!(child.topics?.length || child.entries?.length)"
                        :href="child.href"
                        class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                        :class="archiveCategoryRowClass(child)"
                      >
                        <div class="flex items-center justify-between gap-2">
                          <span class="truncate">{{ child.label }}</span>
                          <span v-if="child.meta" class="shrink-0 text-[10px]" :class="archiveCategoryMetaClass(child)">{{ child.meta }}</span>
                        </div>
                      </Link>

                      <button
                        v-else
                        type="button"
                        class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                        :class="archiveCategoryRowClass(child)"
                        :aria-expanded="itemChildrenAreOpen(child)"
                        @click="toggleItem(child)"
                      >
                        <div class="flex items-center justify-between gap-2">
                          <span class="truncate">{{ child.label }}</span>
                          <span v-if="child.meta" class="shrink-0 text-[10px]" :class="archiveCategoryMetaClass(child)">{{ child.meta }}</span>
                        </div>
                      </button>

                    </div>

                    <div
                      v-if="itemChildrenAreOpen(child) && (child.entries?.length || child.topics?.length)"
                      class="hz-divider-subtle ml-3 space-y-1 border-l pl-2"
                    >
                      <Link
                        v-for="entry in child.entries"
                        :key="entry.key"
                        :href="entry.href"
                        :aria-current="entry.isActive ? 'page' : undefined"
                        class="block rounded-sm px-2 py-1.5 text-[11px] font-semibold leading-4 transition"
                        :class="archiveEntryRowClass(entry)"
                      >
                        {{ entry.label }}
                      </Link>

                      <div
                        v-for="topic in child.topics"
                        :key="topic.key"
                        class="space-y-1"
                      >
                        <div class="flex items-center gap-1">
                          <button
                            type="button"
                            class="min-w-0 flex-1 rounded-sm px-2.5 py-1.5 text-left text-sm font-semibold transition"
                            :class="archiveTopicRowClass(topic)"
                            :aria-expanded="itemChildrenAreOpen(topic)"
                            @click="toggleItem(topic)"
                          >
                            <div class="flex items-center justify-between gap-2">
                              <span class="truncate">{{ topic.label }}</span>
                              <span v-if="topic.meta" class="shrink-0 text-[10px]" :class="archiveTopicMetaClass(topic)">{{ topic.meta }}</span>
                            </div>
                          </button>

                        </div>

                        <div
                          v-if="itemChildrenAreOpen(topic) && topic.entries?.length"
                          class="hz-divider-subtle ml-3 space-y-1 border-l pl-2"
                        >
                          <Link
                            v-for="entry in topic.entries"
                            :key="entry.key"
                            :href="entry.href"
                            :aria-current="entry.isActive ? 'page' : undefined"
                            class="block rounded-sm px-2 py-1.5 text-[11px] font-semibold leading-4 transition"
                            :class="archiveEntryRowClass(entry)"
                          >
                            {{ entry.label }}
                          </Link>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </template>
            </div>
          </section>
        </nav>

        <div
          data-profile-menu-root
          class="hz-shell-header relative shrink-0 border-t p-2"
          :class="desktopExpanded ? 'px-3' : ''"
        >
          <button
            type="button"
            class="flex w-full items-center rounded-md transition hover:bg-[color:var(--color-hover-frost)]"
            :class="desktopExpanded ? 'gap-3 px-1 py-1 text-left' : 'justify-center px-0 py-1'"
            aria-label="Profile menu"
            :aria-expanded="profileMenuOpen"
            @click="toggleProfileMenu"
          >
            <img
              v-if="user.discord_avatar"
              :src="user.discord_avatar"
              alt=""
              class="h-11 w-11 shrink-0 rounded-xl object-cover"
            />

            <div
              v-else
              class="hz-shell-avatar flex h-11 w-11 shrink-0 items-center justify-center rounded-xl text-sm font-black"
            >
              {{ String(user.rsi_handle ?? user.discord_name ?? 'M').slice(0, 1).toUpperCase() }}
            </div>

            <div
              class="min-w-0 flex-1 transition-all duration-200"
              :class="desktopExpanded ? 'opacity-100' : 'sr-only'"
            >
              <div
                class="truncate text-sm font-bold text-horizon-white"
                :style="userNameColor ? { color: userNameColor } : undefined"
              >
                {{ user.rsi_handle ?? user.discord_name ?? 'Member' }}
              </div>

              <div class="truncate text-sm text-text-secondary">
                {{ rankName }}<span v-if="directorBadgeLabel"> · {{ directorBadgeLabel }}</span>
              </div>
            </div>

            <span
              v-if="desktopExpanded"
              class="text-sm text-text-muted transition-transform"
              :class="profileMenuOpen ? 'rotate-180' : ''"
            >
              ⌃
            </span>
          </button>

          <div
            v-if="profileMenuOpen"
            class="hz-popover-surface absolute z-20 rounded-md p-2 backdrop-blur-xl"
            :class="desktopExpanded ? 'inset-x-3 bottom-full mb-2' : 'bottom-2 left-full ml-2 w-64'"
          >
            <div class="space-y-2">
              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(profileHref)"
              >
                <span>View Profile</span>
                <span class="text-text-muted" aria-hidden="true">↗</span>
              </button>

              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(settingsHref)"
              >
                <span>Settings</span>
                <span class="text-text-muted" aria-hidden="true">⚙</span>
              </button>

              <button
                v-if="profileEditHref"
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-horizon-white transition hover:bg-[color:var(--color-hover-frost)]"
                @click="visitProfile(profileEditHref)"
              >
                <span>Edit Profile</span>
                <span class="text-text-muted" aria-hidden="true">✎</span>
              </button>

              <Link
                :href="route('logout')"
                method="post"
                as="button"
                type="button"
                class="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm font-semibold text-red-300 transition hover:bg-red-500/10"
              >
                Log out
                <span aria-hidden="true">⇥</span>
              </Link>
            </div>

            <div v-if="canManageRolePreview" class="hz-divider-subtle mt-3 border-t pt-3">
              <div class="text-[11px] font-black uppercase tracking-[0.2em] text-text-muted">
                Role Preview
              </div>
              <div class="mt-1 text-xs text-text-secondary">
                {{ previewStatusLabel }}
              </div>
              <div class="mt-3">
                <HorizonSelect
                  v-model="previewRoleSelection"
                  :options="previewRoleOptions"
                  placeholder="Select a role"
                  @update:model-value="updateRolePreview"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </aside>
</template>

<style scoped>
@keyframes hz-slide-in-left {
  from {
    opacity: 0;
    transform: translateX(-1rem);
  }

  to {
    opacity: 1;
    transform: translateX(0);
  }
}
</style>
