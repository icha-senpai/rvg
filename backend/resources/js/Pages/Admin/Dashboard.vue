<script setup>
import { computed, ref, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import { Head, Link, usePage } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import HorizonContainer from '@/Components/HorizonContainer.vue'

import UsersPanel from './Partials/UsersPanel.vue'
import SquadronsPanel from './Partials/SquadronsPanel.vue'
import RolesPanel from './Partials/RolesPanel.vue'
import MediaPanel from './Partials/MediaPanel.vue'
import OperationsPanel from './Partials/OperationsPanel.vue'
import LedgerPanel from './Partials/LedgerPanel.vue'
import UexPanel from './Partials/UexPanel.vue'

defineProps({
  users: Object,
  squadrons: Array,
  roles: Array,
  operations: {
    type: Array,
    default: () => [],
  },
  operationSettlementLootOptions: {
    type: Object,
    default: null,
  },
  canceledOperations: {
    type: Array,
    default: () => [],
  },
  verifiedMembers: {
    type: Array,
    default: () => [],
  },
  filters: Object,
  eligibleLeaders: Array,
    archiveStats: { type: Object, default: () => ({}) },
  ledger: { type: Object, default: () => ({}) },
  uex: { type: Object, default: () => ({}) },
})

const allowedTabs = new Set(['users', 'squadrons', 'roles', 'media', 'operations', 'ledger', 'uex'])
const activeTabStorageKey = 'adminDashboard.activeTab'
const page = usePage()

const tabItems = [
  { key: 'users', label: 'Users' },
  { key: 'squadrons', label: 'Squadrons' },
  { key: 'roles', label: 'Roles' },
  { key: 'operations', label: 'Operations' },
  { key: 'media', label: 'Media' },
  { key: 'ledger', label: 'Ledger' },
  { key: 'uex', label: 'UEX' },
]

const savedTab = ref(typeof window === 'undefined' ? null : window.sessionStorage.getItem(activeTabStorageKey))
const activeTab = computed(() => {
  const query = new URLSearchParams(page.url.split('?')[1] ?? '')
  const tab = query.get('tab')
  if (allowedTabs.has(tab)) return tab
  return allowedTabs.has(savedTab.value) ? savedTab.value : 'users'
})

const scrollStorageKeyForTab = (tab) => `adminDashboard.scrollY.${tab}`
let scrollDebounceId = null

function persistScrollPosition() {
  if (scrollDebounceId) return

  scrollDebounceId = window.setTimeout(() => {
    scrollDebounceId = null
    window.sessionStorage.setItem(scrollStorageKeyForTab(activeTab.value), String(window.scrollY || 0))
  }, 50)
}

function restoreScrollPosition() {
  const raw = window.sessionStorage.getItem(scrollStorageKeyForTab(activeTab.value))
  const y = raw ? Number(raw) : 0

  if (!Number.isFinite(y) || y <= 0) return

  nextTick(() => {
    window.scrollTo({
      top: y,
      left: 0,
      behavior: 'auto',
    })
  })
}

watch(activeTab, (tab) => {
  savedTab.value = tab
  if (typeof window !== 'undefined') {
    window.sessionStorage.setItem(activeTabStorageKey, tab)
  }
}, { immediate: true })

onMounted(() => {
  restoreScrollPosition()
  window.addEventListener('scroll', persistScrollPosition, { passive: true })
})

onBeforeUnmount(() => {
  window.removeEventListener('scroll', persistScrollPosition)

  if (scrollDebounceId) {
    clearTimeout(scrollDebounceId)
    scrollDebounceId = null
  }
})
</script>

<template>
  <Head title="Admin Dashboard" />
  <HorizonContainer class="!px-3 !py-5 sm:!px-5 md:!py-8 xl:!px-8">
    <div class="mx-auto max-w-7xl space-y-4">
      <header class="hz-surface-welcome relative rounded-md border border-white/[0.08] p-4 sm:p-5">
        <div class="pointer-events-none absolute inset-0 opacity-40">
          <div class="absolute inset-x-4 top-0 h-px bg-linear-to-r from-[color:var(--horizon-sunset-blue)] via-white/15 to-[color:var(--horizon-sunset-magenta)]"></div>
        </div>

        <div class="relative flex flex-wrap items-center justify-between gap-3">
          <h1 class="hz-page-title">Admin Dashboard</h1>
          <Link :href="route('admin.archive.index')" class="hz-btn hz-btn-sm hz-btn-ghost gap-2 rounded-md">
            Archive Management
            <span aria-hidden="true">&rarr;</span>
          </Link>
        </div>

        <nav aria-label="Dashboard sections" class="relative mt-4 flex flex-wrap gap-1.5 border-t border-white/10 pt-3">
          <Link
            v-for="tab in tabItems"
            :key="tab.key"
            :href="route('admin.dashboard', { tab: tab.key })"
            :aria-current="activeTab === tab.key ? 'page' : undefined"
            class="hz-btn hz-btn-sm hz-btn-ghost min-h-9 rounded-md"
            :class="activeTab === tab.key ? '!border-[color:var(--horizon-sunset-blue)]/40 !bg-[color:var(--horizon-sunset-blue)]/15 !text-horizon-white' : ''"
          >
            {{ tab.label }}
          </Link>
        </nav>
      </header>

      <div :key="activeTab" class="min-w-0 hz-animate-fade">
        <UsersPanel v-if="activeTab === 'users'" :users="users" :roles="roles" :filters="filters" />
        <SquadronsPanel v-else-if="activeTab === 'squadrons'" :squadrons="squadrons" :eligible-leaders="eligibleLeaders" />
        <RolesPanel v-else-if="activeTab === 'roles'" :roles="roles" />
        <OperationsPanel
          v-else-if="activeTab === 'operations'"
          :operations="operations"
          :operation-settlement-loot-options="operationSettlementLootOptions"
          :canceled-operations="canceledOperations"
          :verified-members="verifiedMembers"
        />
        <MediaPanel v-else-if="activeTab === 'media'" />
        <LedgerPanel v-else-if="activeTab === 'ledger'" :ledger="ledger" />
        <UexPanel v-else-if="activeTab === 'uex'" :uex="uex" />
      </div>
    </div>
  </HorizonContainer>
</template>
