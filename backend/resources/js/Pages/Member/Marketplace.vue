<script setup>
import { computed, ref, watch } from 'vue'
import { Head, Link, router, useForm, usePage } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

const props = defineProps({
  rows: Object, filters: Object, canManage: Boolean, canFulfill: Boolean, viewerId: Number,
  commandSquadrons: Array, balance: Number, tokenHistory: Array, squadrons: Array,
  rewardStock: Array, members: Array, delegates: Array,
  uexItems: Array,
})
const page = usePage()
const tabs = [
  { key: 'open', label: 'Open Marketplace', short: 'Open Market', mine: 'My Trades', tag: 'Member trades', search: 'Search listings...', noun: 'listing',
    hint: 'Trade directly with members for aUEC. Handle payment, delivery, and any issues directly with the other player.',
    icon: 'M4 8h16m-4-4 4 4-4 4M20 16H4m4-4-4 4 4 4' },
  { key: 'shop', label: 'Horizon Shop', mine: 'My Orders', tag: 'Activity Tokens', search: 'Search items...', noun: 'item',
    hint: 'Spend Activity Tokens on Horizon stock. Your items and tokens are held until staff confirms delivery.',
    icon: 'M4 8h16l1 13H3L4 8Zm4 2V7a4 4 0 1 1 8 0v3' },
  { key: 'contracts', label: 'Contracts', mine: 'My Turn-ins', tag: 'Organization requests', search: 'Search contracts...', noun: 'contract',
    hint: 'Deliver what Horizon needs. Earn the posted reward once staff verifies your contribution.',
    icon: 'M9 5H6a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-3M9 3h6v4H9V3Zm0 11 2 2 4-4' },
]
const base = '/portal/marketplace'
const current = computed(() => tabs.find(tab => tab.key === props.filters.tab))
const canQueue = computed(() => current.value.key === 'shop' ? props.canManage : current.value.key === 'contracts' && props.canFulfill)
const search = ref(props.filters.q)
watch(() => props.filters.q, value => { search.value = value })
const href = (tab, view = 'browse') => `${base}?tab=${tab}&view=${view}`
const num = value => Number(value ?? 0).toLocaleString()
const human = value => String(value || '').replaceAll('_', ' ')
const time = value => new Date(value?.replace(' ', 'T') + (value?.includes('T') ? '' : 'Z')).toLocaleString()
const mine = id => Number(id) === props.viewerId
const isCommand = row => !row.squadron_name || props.commandSquadrons.includes(Number(row.squadron_id))
const activeClaim = row => row.claimed_by && Date.parse(row.claim_until?.replace(' ', 'T') + 'Z') > Date.now()
const tradeOpen = row => row.status === 'open' || (row.status === 'reserved' && !row.owner_confirmed_at && !row.partner_confirmed_at
  && Date.parse(row.reserved_until?.replace(' ', 'T') + 'Z') <= Date.now())
const flash = computed(() => page.props.flash?.success)
const resultCount = computed(() => {
  const noun = props.filters.view === 'browse' ? current.value.noun
    : { open: 'trade', shop: 'order', contracts: 'turn-in' }[current.value.key]
  return `${num(props.rows.total)} ${noun}${Number(props.rows.total) === 1 ? '' : 's'}`
})
const hasFilters = computed(() => Boolean(props.filters.q || (current.value.key === 'open' && props.filters.kind)))
const emptyState = computed(() => {
  if (hasFilters.value) return { title: 'No matches', text: 'Try a different search or clear your filters.' }
  if (props.filters.view === 'staff') return { title: 'Fulfillment queue is clear', text: 'New handoffs will appear here when they need review.' }
  if (props.filters.view === 'mine') {
    return {
      open: { title: 'No trades yet', text: 'Post a listing or reserve one from another member to get started.' },
      shop: { title: 'No orders yet', text: 'Orders will appear here after you reserve stock in the Shop.' },
      contracts: { title: 'No turn-ins yet', text: 'Your contributions will appear here after you submit them.' },
    }[current.value.key]
  }
  return {
    open: { title: 'No active listings', text: 'Post an item for sale or tell members what you are looking for.' },
    shop: { title: 'No stock to show', text: 'Check back when Horizon adds more stock.' },
    contracts: { title: 'No contracts available', text: 'Check back for new Horizon requests.' },
  }[current.value.key]
})

function statusTone(status) {
  if (['completed', 'fulfilled', 'accepted'].includes(status)) return 'success'
  if (['reserved', 'pending', 'paused'].includes(status)) return 'warning'
  if (status === 'rejected') return 'danger'
  return status === 'open' ? 'info' : 'muted'
}

function filter(changes) {
  router.get(base, { ...props.filters, ...changes }, { preserveScroll: true, preserveState: true })
}

const choices = values => values.map(([value, label]) => ({ value, label }))
const memberOptions = computed(() => props.members.map(member => ({ value: member.id, label: member.name })))
const form = useForm({
  title: '', uex_item_id: null, notes: '', kind: 'sale', quantity: 1, unit_price: '', price: '',
  available: 0, listed: true, quoted_price: null, requirement: '', instructions: '', target: 1,
  mode: 'partial', squadron_id: '', token_rate: 0, reward_stock_id: '', item_rate: '',
  user_id: '', amount: '', reason: '', enabled: true, action: '', accepted: '', confirm: false, partner_id: null,
})
const drawer = ref(null)
const catalogLoading = ref(false)
const needsItem = computed(() => ['listing', 'stock'].includes(drawer.value?.type))
const itemRequired = computed(() => needsItem.value && !drawer.value?.savedItem)
const itemOptions = computed(() => {
  const labels = (props.uexItems ?? []).map(item => ({
    value: item.uex_id,
    label: [...new Set([item.name.trim(), item.maker, item.category || item.type].filter(Boolean))].join(' · '),
  }))
  const counts = new Map()
  for (const option of labels) counts.set(option.label, (counts.get(option.label) ?? 0) + 1)
  return labels.map(option => counts.get(option.label) > 1
    ? { ...option, label: `${option.label} (#${option.value})` } : option)
})

function loadCatalog() {
  if (catalogLoading.value) return
  catalogLoading.value = true
  router.reload({
    only: ['uexItems'],
    showProgress: false,
    onFinish: () => { catalogLoading.value = false },
  })
}

watch(needsItem, needed => {
  if (needed) loadCatalog()
})

const fields = {
  listing: ['uex_item_id', 'kind', 'quantity', 'unit_price', 'notes'],
  stock: ['uex_item_id', 'available', 'price', 'notes', 'listed'],
  order: ['quantity', 'quoted_price'],
  contract: ['title', 'requirement', 'instructions', 'target', 'mode', 'squadron_id', 'token_rate', 'reward_stock_id', 'item_rate'],
  turn: ['quantity', 'notes'],
  adjustment: ['user_id', 'amount', 'reason'],
  delegation: ['user_id', 'enabled'],
  decision: ['action', 'accepted', 'partner_id'],
  wipe: ['confirm'],
}

function open(type, title, path, data = {}, context = {}) {
  form.reset()
  form.clearErrors()
  Object.assign(form, data)
  drawer.value = { type, title, path, ...context }
}

function post() {
  if (itemRequired.value && !form.uex_item_id) return
  const { type, path } = drawer.value
  form.transform(data => Object.fromEntries(fields[type].map(key => [key, data[key]]))).post(`${base}${path}`, {
    preserveScroll: true,
    onSuccess: () => { drawer.value = null },
  })
}

function decide(path, action, title, message, extra = {}) {
  open('decision', title, path, { action, accepted: extra.max ?? '', partner_id: extra.partnerId ?? null }, { message, ...extra })
}

function trade(row, action) {
  const copy = {
    reserve: ['Reserve Trade', 'This reserves the full listing for 24 hours. Coordinate the payment and item handoff in-game.'],
    confirm: ['Confirm Handoff', 'Only confirm after the in-game item and payment have both changed hands. Both players must confirm to complete the trade.'],
    release: ['Release Reservation', 'This makes the listing available again. Do not release if payment or delivery has already started.'],
    cancel: ['Cancel Listing', 'This removes your listing from the open board.'],
  }
  decide(`/trades/${row.id}`, action, ...copy[action], { partnerId: row.partner_id })
}

function stock(row = null) {
  open('stock', row ? 'Edit Shop Stock' : 'Add Shop Stock', row ? `/stock/${row.id}` : '/stock',
    row ? { notes: row.notes, available: row.available, price: row.price, listed: Boolean(row.listed) } : {},
    row ? { savedItem: row.item } : {})
}

function contract(row, action) {
  const copy = {
    claim: ['Claim Contract', 'This holds the whole job for three days. Contact Horizon to arrange the delivery.'],
    release: ['Release Claim', 'This opens the job to another eligible member.'],
    pause: ['Pause Contract', 'New turn-ins and acceptance stop until the contract is resumed.'],
    resume: ['Resume Contract', 'Resume only after confirming the requirements and rewards are still available in-game.'],
    close: ['Close Contract', 'Resolve all pending turn-ins first. Unused item rewards return to available Shop stock.'],
  }
  decide(`/contracts/${row.id}`, action, ...copy[action])
}

function review(row, action) {
  const copy = {
    accept: ['Accept Turn-in', 'Verify the in-game delivery before accepting. The accepted amount determines the reward.'],
    reject: ['Reject Turn-in', 'This closes the reported turn-in without issuing a reward.'],
    deliver: ['Confirm Item Reward', 'Only confirm once the item reward has been handed over in-game.'],
  }
  decide(`/turn-ins/${row.id}`, action, ...copy[action], action === 'accept'
    ? { max: Math.min(row.quantity, row.remaining), whole: row.mode === 'whole' } : {})
}
</script>

<template>
  <Head title="Marketplace" />
  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8">
    <div class="mx-auto max-w-6xl space-y-5">
      <header class="hz-surface-welcome overflow-hidden rounded-xl border border-white/[0.10]">
        <div class="px-4 py-5 sm:px-7 sm:py-7">
          <div class="flex flex-wrap items-center justify-between gap-4">
            <div class="min-w-0">
              <p class="hz-section-label">Horizon Interstellar</p>
              <h1 class="mt-1 text-3xl leading-tight font-black tracking-tight text-horizon-white sm:text-4xl">Marketplace</h1>
              <p class="mt-1 text-sm text-text-secondary">Member trades, Horizon stock, and organization contracts.</p>
            </div>
            <div v-if="current.key === 'shop'" class="hz-surface-soft rounded-lg border border-white/10 px-4 py-2.5">
              <p class="hz-section-label">Activity Tokens available</p>
              <p class="mt-0.5 text-2xl leading-tight font-black text-horizon-white tabular-nums">{{ num(balance) }}</p>
            </div>
          </div>
        </div>
        <nav aria-label="Marketplace sections" class="grid grid-cols-3 gap-px border-t border-white/10 bg-white/10">
          <Link v-for="tab in tabs" :key="tab.key" :href="href(tab.key)" :aria-current="tab.key === current.key ? 'page' : undefined"
            :aria-label="tab.label"
            class="flex min-w-0 flex-col items-center justify-center gap-1.5 border-b-2 px-1 py-2.5 text-center transition-colors focus-visible:z-10 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-current sm:flex-row sm:justify-start sm:gap-3 sm:px-5 sm:py-3 sm:text-left"
            :class="tab.key === current.key
              ? 'hz-surface-soft border-b-[var(--color-button-primary-bg)] text-horizon-white'
              : 'hz-surface-welcome border-b-transparent text-text-secondary hover:text-horizon-white'">
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" class="size-5 shrink-0">
              <path :d="tab.icon" />
            </svg>
            <span class="min-w-0">
              <span class="block text-xs font-bold sm:hidden">{{ tab.short || tab.label }}</span>
              <span class="hidden text-sm font-bold sm:block">{{ tab.label }}</span>
              <span class="hidden text-xs text-text-secondary sm:block">{{ tab.tag }}</span>
            </span>
          </Link>
        </nav>
      </header>

      <p v-if="flash" role="status" class="hz-surface-soft rounded-md px-3 py-2 text-sm text-text-primary">{{ flash }}</p>

      <section :aria-label="current.label" class="hz-surface-welcome overflow-hidden rounded-xl border border-white/[0.10]">
        <div class="space-y-4 p-4 sm:px-5">
          <div class="flex flex-wrap items-start justify-between gap-3">
            <p class="max-w-prose text-sm leading-relaxed text-text-secondary">{{ current.hint }}</p>
            <HorizonButton v-if="current.key === 'open'" size="sm" @click="open('listing', 'Post a Listing', '/trades')">+ Post a Listing</HorizonButton>
            <HorizonButton v-if="current.key === 'shop' && canManage" size="sm" @click="stock()">+ Add Stock</HorizonButton>
            <HorizonButton v-if="current.key === 'contracts' && canManage" size="sm" @click="open('contract', 'Publish a Contract', '/contracts')">+ Publish Contract</HorizonButton>
          </div>

          <nav aria-label="Marketplace views" class="flex flex-wrap gap-2">
            <Link v-for="[key, label] in [['browse', 'Browse'], ['mine', current.mine], ...(canQueue ? [['staff', 'Fulfillment']] : [])]"
              :key="key" :href="href(current.key, key)" :aria-current="filters.view === key ? 'page' : undefined"
              class="hz-btn hz-btn-sm hz-btn-primary"
              :class="{ 'underline underline-offset-4': filters.view === key }">{{ label }}</Link>
          </nav>
        </div>

        <form class="hz-surface-soft flex flex-wrap items-center justify-between gap-2 border-y border-white/[0.08] px-4 py-2.5 sm:px-5" @submit.prevent="filter({ q: search })">
          <div v-if="current.key === 'open'" role="group" aria-label="Listing type" class="flex flex-wrap gap-1">
            <HorizonButton v-for="[kind, label] in [['', 'All listings'], ['sale', 'For Sale'], ['wanted', 'Wanted']]" :key="kind" type="button" size="sm"
              :variant="filters.kind === kind ? 'secondary' : 'ghost'" :aria-pressed="filters.kind === kind"
              :class="{ 'underline underline-offset-4': filters.kind === kind }"
              @click="filter({ kind, q: search })">{{ label }}</HorizonButton>
          </div>
          <div class="flex w-full min-w-0 items-center gap-2 sm:ml-auto sm:w-auto sm:min-w-64">
            <HorizonInput v-model="search" class="min-w-0 flex-1" aria-label="Search marketplace" :placeholder="current.search" maxlength="160" />
            <HorizonButton type="submit" size="sm" variant="secondary">Search</HorizonButton>
            <HorizonButton v-if="hasFilters" type="button" size="sm" variant="ghost" @click="filter({ q: '', kind: '' })">Clear</HorizonButton>
          </div>
        </form>

        <div class="border-b border-white/[0.08] px-4 py-2 sm:px-5">
          <h2 class="hz-section-label" aria-live="polite">{{ resultCount }}</h2>
        </div>

        <ul v-if="rows.data.length" class="divide-y divide-white/[0.08]">
          <li v-for="row in rows.data" :key="row.id" class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-2.5 px-4 py-4 sm:grid-cols-[auto_minmax(0,1fr)_auto] sm:items-start sm:px-5">
            <span aria-hidden="true" class="hz-surface-soft grid size-9 place-items-center rounded-lg border border-white/10 text-text-secondary">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" class="size-5">
                <path v-if="current.key === 'open'" :d="row.kind === 'sale' ? 'M12 4v14m-5-5 5 5 5-5M5 21h14' : 'M12 20V6m-5 5 5-5 5 5M5 3h14'" />
                <path v-else :d="current.icon" />
              </svg>
            </span>
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="wrap-anywhere text-base leading-tight font-bold text-horizon-white">{{ row.item || row.title }}</h3>
                <HorizonBadge v-if="current.key === 'open'" size="xs" :variant="row.kind === 'sale' ? 'info' : 'accent'">{{ row.kind === 'sale' ? 'For Sale' : 'Wanted' }}</HorizonBadge>
                <HorizonBadge v-if="row.status && (current.key !== 'open' || filters.view === 'mine')" size="xs" :variant="statusTone(current.key === 'open' && tradeOpen(row) ? 'open' : row.status)" class="capitalize">
                  {{ current.key === 'open' && tradeOpen(row) ? 'Open' : human(row.status) }}
                </HorizonBadge>
                <HorizonBadge v-if="row.squadron_name" size="xs" variant="muted">{{ row.squadron_name }} only</HorizonBadge>
                <HorizonBadge v-if="current.key === 'shop' && filters.view === 'browse' && !row.listed" size="xs" variant="muted">Hidden</HorizonBadge>
              </div>

              <template v-if="current.key === 'open'">
                <p class="mt-1.5 flex flex-wrap items-baseline gap-x-2 text-sm text-text-secondary">
                  <strong class="text-horizon-white tabular-nums">{{ num(row.unit_price) }} aUEC{{ row.quantity > 1 ? ' each' : '' }}</strong>
                  <span>{{ num(row.quantity) }} {{ row.quantity === 1 ? 'unit' : 'units' }}<template v-if="row.quantity > 1"> &middot; {{ num(row.quantity * row.unit_price) }} aUEC total</template></span>
                </p>
                <p class="mt-1 text-xs text-text-secondary">Posted by {{ row.owner_name || 'Former member' }}<template v-if="!tradeOpen(row) && row.partner_name"> &middot; With {{ row.partner_name }}</template></p>
                <p v-if="!tradeOpen(row) && row.status === 'reserved'" class="mt-1 text-xs text-text-secondary">
                  {{ row.owner_confirmed_at || row.partner_confirmed_at ? 'One player has confirmed the handoff.' : `Reserved until ${time(row.reserved_until)}` }}
                </p>
              </template>
              <template v-else-if="current.key === 'shop'">
                <p v-if="filters.view === 'browse'" class="mt-1.5 flex flex-wrap items-baseline gap-x-2 text-sm text-text-secondary">
                  <strong class="text-horizon-white tabular-nums">{{ num(row.price) }} Tokens each</strong>
                  <span>{{ row.available > 0 ? `${num(row.available)} in stock` : 'Out of stock' }}</span>
                </p>
                <p v-else class="mt-1.5 text-sm text-text-secondary">
                  <strong class="text-horizon-white tabular-nums">{{ num(row.quantity * row.unit_price) }} Tokens</strong>
                  &middot; {{ num(row.quantity) }} {{ row.quantity === 1 ? 'unit' : 'units' }} <span v-if="filters.view === 'staff'">&middot; {{ row.member_name }}</span>
                </p>
              </template>
              <template v-else-if="filters.view === 'browse'">
                <p class="mt-1.5 wrap-anywhere text-sm text-text-secondary">{{ row.requirement }} &middot; {{ row.mode === 'whole' ? 'Whole job' : 'Partial turn-ins' }}</p>
                <div class="mt-2 max-w-64">
                  <p class="mb-1 text-xs text-text-secondary tabular-nums">{{ num(row.accepted) }} / {{ num(row.target) }} accepted</p>
                  <progress :value="row.accepted" :max="row.target" :aria-label="`${row.title} progress`"
                    class="block h-1.5 w-full appearance-none overflow-hidden rounded-full bg-[var(--color-divider-subtle)] [&::-moz-progress-bar]:bg-[var(--color-button-primary-bg)] [&::-webkit-progress-bar]:bg-[var(--color-divider-subtle)] [&::-webkit-progress-value]:bg-[var(--color-button-primary-bg)]"></progress>
                </div>
                <p class="mt-2 wrap-anywhere text-sm text-text-secondary">
                  <strong class="text-horizon-white">Reward:
                    <span v-if="row.token_rate">{{ num(row.token_rate) }} Tokens</span><span v-if="row.token_rate && row.item_rate"> + </span><span v-if="row.item_rate">{{ num(row.item_rate) }} &times; {{ row.reward_item }}</span>
                  </strong>
                  {{ row.mode === 'whole' ? 'on completion' : 'per accepted unit' }}<span v-if="row.squadron_name"> &middot; Shared squadron reward</span>
                </p>
                <details class="mt-2 text-sm text-text-secondary">
                  <summary class="w-fit cursor-pointer rounded font-semibold hover:text-horizon-white">Handoff instructions</summary>
                  <p class="mt-1 whitespace-pre-wrap wrap-anywhere">{{ row.instructions }}</p>
                </details>
              </template>
              <template v-else>
                <p class="mt-1 text-sm text-text-primary">{{ num(row.quantity) }} submitted &middot; {{ num(row.quantity_accepted) }} accepted <span v-if="filters.view === 'staff'">&middot; {{ row.member_name }}</span></p>
                <p v-if="row.status === 'accepted' && row.reward_item" class="mt-1 text-xs text-text-secondary">
                  {{ num(row.item_rate * (row.mode === 'whole' ? 1 : row.quantity_accepted)) }} &times; {{ row.reward_item }} &middot; {{ row.reward_delivered_at ? 'Delivered' : 'Awaiting item handoff' }}
                </p>
              </template>
              <p v-if="row.notes" class="mt-1.5 whitespace-pre-wrap wrap-anywhere text-xs text-text-secondary">{{ row.notes }}</p>
            </div>

            <div class="col-start-2 flex min-w-0 max-w-64 flex-wrap items-center gap-2 empty:hidden sm:col-start-3 sm:justify-end">
              <template v-if="current.key === 'open'">
                <HorizonButton v-if="filters.view === 'browse' && tradeOpen(row) && !mine(row.owner_id)" size="sm" @click="trade(row, 'reserve')">Reserve</HorizonButton>
                <template v-if="filters.view === 'mine'">
                  <HorizonButton v-if="tradeOpen(row) && mine(row.owner_id)" size="sm" variant="ghost" @click="trade(row, 'cancel')">Cancel Listing</HorizonButton>
                  <template v-if="row.status === 'reserved' && !tradeOpen(row)">
                    <HorizonButton v-if="!(mine(row.owner_id) ? row.owner_confirmed_at : row.partner_confirmed_at)" size="sm" @click="trade(row, 'confirm')">Confirm Handoff</HorizonButton>
                    <HorizonButton v-if="!row.owner_confirmed_at && !row.partner_confirmed_at" size="sm" variant="ghost" @click="trade(row, 'release')">Release</HorizonButton>
                  </template>
                  <Link :href="`${base}/history/trade/${row.id}`" class="hz-btn hz-btn-sm hz-btn-ghost">History</Link>
                </template>
              </template>
              <template v-else-if="current.key === 'shop'">
                <template v-if="filters.view === 'browse'">
                  <HorizonButton v-if="row.listed && Number(row.available) > 0" size="sm" :disabled="row.price > balance"
                    @click="open('order', `Order ${row.item}`, `/stock/${row.id}/order`, { quoted_price: row.price }, { max: Math.min(row.available, Math.floor(balance / row.price)), price: row.price })">Order</HorizonButton>
                  <span v-if="row.listed && row.available && row.price > balance" class="text-xs text-text-secondary">Not enough tokens</span>
                  <HorizonButton v-if="canManage" size="sm" variant="ghost" @click="stock(row)">Edit Stock</HorizonButton>
                </template>
                <template v-else>
                  <HorizonButton v-if="filters.view === 'staff' && row.status === 'reserved'" size="sm" @click="decide(`/orders/${row.id}`, 'fulfill', 'Confirm Delivery', 'Confirm only after the member has received the items. The reserved tokens are then spent.')">Fulfill</HorizonButton>
                  <HorizonButton v-if="filters.view === 'staff' && row.status === 'paused'" size="sm" @click="decide(`/orders/${row.id}`, 'resume', 'Resume Order', 'Resume only after confirming the reserved items still exist in-game.')">Resume</HorizonButton>
                  <HorizonButton v-if="filters.view === 'staff'" size="sm" variant="ghost" @click="decide(`/orders/${row.id}`, 'cancel', 'Cancel Order', 'This releases reserved stock and returns the held tokens.')">Cancel</HorizonButton>
                  <Link :href="`${base}/history/order/${row.id}`" class="hz-btn hz-btn-sm hz-btn-ghost">History</Link>
                </template>
              </template>
              <template v-else-if="filters.view === 'browse'">
                <template v-if="row.status === 'open' && isCommand(row) && !Number(row.my_pending)">
                  <HorizonButton v-if="row.mode === 'whole' && !activeClaim(row) && !Number(row.pending_count)" size="sm" @click="contract(row, 'claim')">Claim</HorizonButton>
                  <HorizonButton v-if="row.mode === 'partial' || (activeClaim(row) && mine(row.claimed_by) && !Number(row.pending_count))"
                    size="sm" @click="open('turn', 'Record a Turn-in', `/contracts/${row.id}/turn-in`, { quantity: row.mode === 'whole' ? row.target : 1 }, { max: row.target - row.accepted, whole: row.mode === 'whole' })">Submit Turn-in</HorizonButton>
                  <HorizonButton v-if="row.mode === 'whole' && activeClaim(row) && mine(row.claimed_by) && !Number(row.pending_count)" size="sm" variant="ghost" @click="contract(row, 'release')">Release</HorizonButton>
                </template>
                <span v-if="Number(row.my_pending)" class="text-xs text-text-secondary">Your turn-in is under review</span>
                <span v-else-if="row.status === 'open' && !isCommand(row)" class="text-xs text-text-secondary">Squadron command submits</span>
                <span v-else-if="row.status === 'open' && row.mode === 'whole' && !mine(row.claimed_by) && (activeClaim(row) || Number(row.pending_count))" class="text-xs text-text-secondary">Already claimed</span>
                <HorizonButton v-if="canManage && ['open', 'paused'].includes(row.status)" size="sm" variant="ghost" @click="contract(row, row.status === 'open' ? 'pause' : 'resume')">{{ row.status === 'open' ? 'Pause' : 'Resume' }}</HorizonButton>
                <HorizonButton v-if="canManage && ['open', 'paused'].includes(row.status)" size="sm" variant="ghost" @click="contract(row, 'close')">Close</HorizonButton>
              </template>
              <template v-else>
                <template v-if="filters.view === 'staff' && !mine(row.user_id)">
                  <HorizonButton v-if="row.status === 'pending' && row.contract_status === 'open'" size="sm" @click="review(row, 'accept')">Accept</HorizonButton>
                  <HorizonButton v-if="row.status === 'pending'" size="sm" variant="ghost" @click="review(row, 'reject')">Reject</HorizonButton>
                  <HorizonButton v-if="row.status === 'accepted' && row.reward_item && !row.reward_delivered_at" size="sm" @click="review(row, 'deliver')">Confirm Reward</HorizonButton>
                </template>
                <Link :href="`${base}/history/turn-in/${row.id}`" class="hz-btn hz-btn-sm hz-btn-ghost">History</Link>
              </template>
            </div>
          </li>
        </ul>
        <div v-else class="px-4 py-8 text-center sm:px-5">
          <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" class="mx-auto mb-2 size-6 text-text-secondary">
            <path :d="current.icon" />
          </svg>
          <h3 class="font-bold text-horizon-white">{{ emptyState.title }}</h3>
          <p class="mt-1 text-sm text-text-secondary">{{ emptyState.text }}</p>
        </div>

        <nav v-if="rows.last_page > 1" aria-label="Marketplace pages" class="hz-surface-soft flex flex-wrap items-center justify-center gap-3 border-t border-white/[0.08] p-3 text-sm text-text-secondary">
          <Link v-if="rows.prev_page_url" :href="rows.prev_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Previous</Link>
          <span>Page {{ rows.current_page }} of {{ rows.last_page }}</span>
          <Link v-if="rows.next_page_url" :href="rows.next_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Next</Link>
        </nav>
      </section>

      <section v-if="tokenHistory.length" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <h2 class="hz-title-lg">Recent Token Activity</h2>
        <ul class="mt-2 divide-y divide-white/[0.08]">
          <li v-for="entry in tokenHistory" :key="entry.id" class="flex justify-between gap-4 py-2 text-sm">
            <div class="min-w-0 wrap-anywhere text-text-secondary"><span class="capitalize">{{ human(entry.source) }}</span><span v-if="entry.note"> &middot; {{ entry.note }}</span></div>
            <strong class="shrink-0 text-horizon-white">{{ entry.amount > 0 ? '+' : '' }}{{ num(entry.amount) }}</strong>
          </li>
        </ul>
      </section>

      <details v-if="canManage && current.key !== 'open'" class="hz-surface-welcome rounded-md border border-white/[0.08] p-4 sm:p-5">
        <summary class="cursor-pointer font-bold text-horizon-white">Organization controls</summary>
        <div class="mt-3 flex flex-wrap gap-2">
          <template v-if="current.key === 'shop'">
            <HorizonButton size="sm" variant="secondary" @click="open('adjustment', 'Adjust a Token Balance', '/tokens/adjust')">Adjust Tokens</HorizonButton>
            <HorizonButton size="sm" variant="ghost" @click="open('wipe', 'Pause for a Game Wipe', '/game-wipe')">Game Wipe Controls</HorizonButton>
          </template>
          <HorizonButton v-else size="sm" variant="secondary" @click="open('delegation', 'Delegate Contract Handoffs', '/contracts/delegate')">Manage Delegates <span v-if="delegates.length">({{ delegates.length }})</span></HorizonButton>
        </div>
      </details>
    </div>
  </HorizonContainer>

  <HorizonDrawer v-if="drawer" close-label="Close marketplace form" @close="drawer = null">
    <template #header><h2 class="hz-title-lg">{{ drawer.title }}</h2></template>
    <form id="marketplace-form" class="space-y-4" @submit.prevent="post">
      <template v-if="drawer.type === 'listing'">
        <HorizonSelect v-model="form.kind" label="Listing Type" :options="choices([['sale', 'For Sale'], ['wanted', 'Wanted']])" />
      </template>
      <div v-if="needsItem" class="space-y-2">
        <p v-if="drawer.savedItem" class="text-sm text-text-secondary">Current item: <strong class="text-text-primary">{{ drawer.savedItem }}</strong></p>
        <HorizonSelect v-model="form.uex_item_id" :label="drawer.savedItem ? 'Change Item (optional)' : 'UEX Item'"
          :options="drawer.savedItem ? [{ value: null, label: 'Keep current item' }, ...itemOptions] : itemOptions"
          :disabled="catalogLoading || !itemOptions.length" :max-results="40" searchable
          :placeholder="drawer.savedItem ? 'Keep current item' : 'Choose an item'"
          search-placeholder="Search by item, manufacturer, or category..." />
        <p v-if="catalogLoading" role="status" class="text-xs text-text-secondary">Loading UEX items...</p>
        <p v-else-if="props.uexItems && !itemOptions.length" class="text-xs text-text-secondary">No synced UEX items are available yet.</p>
        <div v-else-if="!props.uexItems" class="flex flex-wrap items-center gap-2 text-xs text-text-secondary">
          <span>Could not load the UEX catalog.</span>
          <HorizonButton type="button" size="sm" variant="ghost" @click="loadCatalog">Retry</HorizonButton>
        </div>
      </div>
      <template v-if="drawer.type === 'listing'">
        <HorizonInput v-model.number="form.quantity" label="Quantity" type="number" required min="1" max="100000" />
        <HorizonInput v-model.number="form.unit_price" label="Price per Unit (aUEC)" type="number" required min="1" max="1000000000000" />
        <HorizonInput v-model="form.notes" label="Handoff Notes (optional)" type="textarea" maxlength="2000" />
      </template>
      <template v-if="drawer.type === 'stock'">
        <HorizonInput v-model.number="form.available" label="Unreserved Units Available" type="number" required min="0" max="100000" />
        <HorizonInput v-model.number="form.price" label="Activity Tokens per Unit" type="number" required min="1" max="100000" />
        <HorizonInput v-model="form.notes" label="Handoff Notes (optional)" type="textarea" maxlength="2000" />
        <label class="flex items-center gap-2 text-sm text-text-primary"><input v-model="form.listed" type="checkbox" /> Show in the Shop</label>
      </template>
      <template v-if="drawer.type === 'order'">
        <HorizonInput v-model.number="form.quantity" label="Quantity" type="number" required min="1" :max="drawer.max" />
        <p class="text-sm text-text-secondary">{{ num(form.quantity * drawer.price) }} Activity Tokens will be held until delivery.</p>
      </template>
      <template v-if="drawer.type === 'contract'">
        <HorizonInput v-model="form.title" label="Contract Title" required maxlength="160" />
        <div class="space-y-1">
          <HorizonInput v-model="form.requirement" label="What should members turn in?"
            placeholder="e.g. Hydrogen Fuel (SCU)" aria-describedby="contract-requirement-hint" required maxlength="160" />
          <p id="contract-requirement-hint" class="text-xs text-text-secondary">Enter the item or contribution and its unit, if needed. Set the amount under Target Quantity.</p>
        </div>
        <HorizonInput v-model="form.instructions" label="Instructions and Handoff" type="textarea" required maxlength="4000" />
        <HorizonSelect v-model="form.mode" label="Turn-in Type" :options="choices([['partial', 'Accept partial turn-ins'], ['whole', 'Whole job only']])" />
        <HorizonInput v-model.number="form.target" label="Target Quantity" type="number" required min="1" max="100000" />
        <HorizonSelect v-model="form.squadron_id" label="Who Can Take Part" :options="choices([['', 'All members'], ...squadrons.map(squadron => [squadron.id, squadron.name])])"
          @update:model-value="form.token_rate = 0" />
        <HorizonInput v-if="!form.squadron_id" v-model.number="form.token_rate" :label="form.mode === 'whole' ? 'Completion Reward (Tokens)' : 'Tokens per Accepted Unit'" type="number" required min="0" max="100000" />
        <HorizonSelect v-model="form.reward_stock_id" label="Item Reward from Shop Stock" searchable :options="choices([['', 'No item reward'], ...rewardStock.map(item => [item.id, `${item.item} (${item.available} available)`])])"
          @update:model-value="form.item_rate = ''" />
        <HorizonInput v-if="form.reward_stock_id" v-model.number="form.item_rate" :label="form.mode === 'whole' ? 'Items on Completion' : 'Items per Accepted Unit'" type="number" required min="1" max="100000" />
        <p class="text-sm text-text-secondary">Publishing sets the reward and reserves any item stock. Squadron-only contracts award shared items to the squadron.</p>
      </template>
      <template v-if="drawer.type === 'turn'">
        <HorizonInput v-model.number="form.quantity" label="Quantity Delivered" type="number" required min="1" :max="drawer.max" :readonly="drawer.whole" />
        <HorizonInput v-model="form.notes" label="Handoff Details (optional)" type="textarea" maxlength="2000" />
        <p class="text-sm text-text-secondary">Record what was handed over in-game. No rewards are issued until the delivery is verified.</p>
      </template>
      <template v-if="drawer.type === 'adjustment' || drawer.type === 'delegation'">
        <HorizonSelect v-model="form.user_id" label="Member" :options="memberOptions" searchable />
        <template v-if="drawer.type === 'adjustment'">
          <HorizonInput v-model.number="form.amount" label="Token Change (positive or negative)" type="number" required min="-100000" max="100000" />
          <HorizonInput v-model="form.reason" label="Reason" required maxlength="255" />
        </template>
        <template v-else>
          <p class="text-sm text-text-secondary">Delegation is available to Commanders and above. It grants contract handoffs only, not Shop or token adjustment access.</p>
          <HorizonSelect v-model="form.enabled" label="Access" :options="choices([[true, 'Grant'], [false, 'Revoke']])" />
          <p v-if="form.user_id" class="text-sm text-text-secondary">Current delegation: {{ delegates.some(id => Number(id) === Number(form.user_id)) ? 'Granted' : 'Not granted' }}</p>
        </template>
      </template>
      <template v-if="drawer.type === 'decision'">
        <p class="text-sm text-text-secondary">{{ drawer.message }}</p>
        <HorizonInput v-if="drawer.max && !drawer.whole" v-model.number="form.accepted" label="Quantity Accepted" type="number" required min="1" :max="drawer.max" />
      </template>
      <template v-if="drawer.type === 'wipe'">
        <p class="text-sm text-text-secondary">Close unconfirmed player listings, hide Shop stock, and pause reserved orders and open contracts. Earned tokens stay intact. Review outstanding handoffs before resuming.</p>
        <label class="flex items-start gap-2 text-sm text-text-primary"><input v-model="form.confirm" type="checkbox" required /> I understand this closes unconfirmed listings.</label>
      </template>
    </form>
    <template #footer>
      <ul v-if="form.hasErrors" role="alert" class="mb-3 space-y-1 text-sm text-red-300">
        <li v-for="(error, key) in form.errors" :key="key">{{ error }}</li>
      </ul>
      <HorizonButton type="submit" form="marketplace-form" :disabled="form.processing || (itemRequired && !form.uex_item_id)">{{ form.processing ? 'Saving...' : drawer.title }}</HorizonButton>
    </template>
  </HorizonDrawer>
</template>
