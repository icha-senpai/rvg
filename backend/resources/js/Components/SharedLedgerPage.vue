<script setup>
import { computed, ref, watch } from 'vue'
import { router, useForm, usePage } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonDateTimePicker from '@/Components/HorizonDateTimePicker.vue'
import HorizonDisclosure from '@/Components/HorizonDisclosure.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonModal from '@/Components/HorizonModal.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'
import { notifyErrorFromErrors } from '@/errors'

const props = defineProps({
  squadron: {
    type: Object,
    default: null,
  },
  ledger: {
    type: Object,
    required: true,
  },
  permissions: {
    type: Object,
    default: () => ({}),
  },
  context: {
    type: Object,
    default: () => ({
      mode: 'personal',
    }),
  },
  filters: {
    type: Object,
    default: () => ({
      wipe: 'current',
    }),
  },
})
const page = usePage()

const activeTab = ref('overview')
const wipeFilter = ref(props.filters?.wipe ?? props.ledger?.activeWipeFilter ?? 'current')
const transferHelpDialogOpen = ref(false)

const currentWipe = computed(() => props.ledger?.currentWipe ?? null)
const selectedWipe = computed(() => props.ledger?.selectedWipe ?? null)
const wipeCycles = computed(() => props.ledger?.wipeCycles ?? [])
const cycleLoading = ref(false)
const wipeFilterOptions = computed(() => ([
  { label: 'Current cycle only', value: 'current' },
  { label: 'All cycles', value: 'all' },
  ...wipeCycles.value.map((wipe) => ({
    label: wipe.name,
    value: String(wipe.id),
  })),
]))
const references = computed(() => ({
  ships: props.ledger?.references?.ships,
  items: page.props.ledgerItemOptions,
  commodities: page.props.ledgerCommodityOptions,
  tradePricing: page.props.ledgerTradePricing,
  inventoryValuations: page.props.ledgerInventoryValuations,
  shipPricing: page.props.ledgerShipPricing,
}))
const cycleSummaries = computed(() => props.ledger?.overview?.cycleSummaries ?? [])
const cycleComparison = computed(() => props.ledger?.overview?.cycleComparison ?? null)
const isSquadronLedger = computed(() => props.context?.mode === 'squadron')
const isOrganizationLedger = computed(() => props.context?.mode === 'organization')
const canEditLedger = computed(() => (isSquadronLedger.value || isOrganizationLedger.value)
  ? props.permissions?.can_edit_ledger === true
  : true)
const loadedWipeFilter = computed(() => String(props.filters?.wipe ?? props.ledger?.activeWipeFilter ?? 'current'))
const isHistoryView = computed(() => loadedWipeFilter.value === 'all' || Boolean(selectedWipe.value && !selectedWipe.value.is_current))
const canEditCurrentView = computed(() => canEditLedger.value && !isHistoryView.value && !cycleLoading.value && String(wipeFilter.value) === loadedWipeFilter.value)
const cycleViewName = computed(() => loadedWipeFilter.value === 'all'
  ? 'All Cycles'
  : selectedWipe.value?.name ?? currentWipe.value?.name ?? 'Current Live')
const currentUser = computed(() => page.props?.auth?.user ?? null)
const currentUserDisplayName = computed(() => {
  return currentUser.value?.username
    ?? currentUser.value?.rsi_handle
    ?? currentUser.value?.discord_name
    ?? currentUser.value?.name
    ?? 'Member'
})
const currentUserAvatar = computed(() => currentUser.value?.discord_avatar ?? null)
const ledgerTitle = computed(() => {
  if (isSquadronLedger.value) return props.squadron?.name ?? 'Squadron Accounting'
  if (isOrganizationLedger.value) return 'Horizon Treasury'
  return `${currentUserDisplayName.value}'s Assets & Funds`
})
const squadronEmblemSrc = computed(() => {
  if (!isSquadronLedger.value) return null

  return props.squadron?.emblem?.medium_url
    ?? props.squadron?.emblem?.url
    ?? props.squadron?.emblem_url
    ?? null
})
const squadronEmblemAlt = computed(() => {
  return props.squadron?.emblem?.alt_text
    ?? `${props.squadron?.name ?? 'Squadron'} emblem`
})
const organizationTreasuryLogoSrc = '/images/PNG_Symbolly_logo.png'
const settingsHeading = computed(() => {
  if (isSquadronLedger.value) return 'Squadron Defaults'
  if (isOrganizationLedger.value) return 'Organization Defaults'
  return 'Launch Defaults'
})
const tabs = [
  { key: 'overview', label: 'Overview' },
  { key: 'transactions', label: 'Transactions' },
  { key: 'transfers', label: 'Transfers' },
  { key: 'trades', label: 'Trades' },
  { key: 'inventory', label: 'Inventory' },
  { key: 'ships', label: 'Ships' },
  { key: 'reports', label: 'Reports' },
]

const transactionTypeOptions = [
  { label: 'Income', value: 'income' },
  { label: 'Expense', value: 'expense' },
  { label: 'Adjustment', value: 'adjustment' },
]

const transactionRelatedTypeOptions = [
  { label: 'No related UEX reference', value: '' },
  { label: 'Commodity', value: 'commodity' },
  { label: 'Item', value: 'item' },
  { label: 'Component', value: 'component' },
  { label: 'Ship', value: 'vehicle' },
]

const inventorySourceTypeOptions = [
  { label: 'Item', value: 'item' },
  { label: 'Component', value: 'component' },
  { label: 'Commodity', value: 'commodity' },
  { label: 'Custom', value: 'custom' },
]

const shipStatusOptions = [
  { label: 'Owned', value: 'owned' },
  { label: 'Pledged', value: 'pledged' },
  { label: 'Rented', value: 'rented' },
  { label: 'Loaner', value: 'loaner' },
]

const transferHelpNotes = [
  'Ledger-to-ledger transfers write matched records on both sides, while Outside Horizon transfers record the outflow in the source ledger only.',
  'Some destinations need approval before the move lands, so pending requests stay visible here until someone accepts or rejects them.',
  'Inventory moves can transfer the full stack or just part of it. Partial moves split the quantity into a new destination record and lock the transfer chain afterward.',
  'Fund transfer records and their reversals stay locked so the two books never drift out of sync.',
  'Use clear notes so both sides of the movement still make sense later when you review the cycle history.',
]

const reportPalette = [
  { solid: 'rgba(125, 211, 252, 0.96)', soft: 'rgba(125, 211, 252, 0.18)' },
  { solid: 'rgba(96, 165, 250, 0.96)', soft: 'rgba(96, 165, 250, 0.18)' },
  { solid: 'rgba(56, 189, 248, 0.96)', soft: 'rgba(56, 189, 248, 0.18)' },
  { solid: 'rgba(45, 212, 191, 0.96)', soft: 'rgba(45, 212, 191, 0.18)' },
  { solid: 'rgba(251, 191, 36, 0.96)', soft: 'rgba(251, 191, 36, 0.18)' },
  { solid: 'rgba(248, 113, 113, 0.96)', soft: 'rgba(248, 113, 113, 0.18)' },
]

const LEDGER_PAGE_SIZE = 12
const TRANSFER_HISTORY_PAGE_SIZE = 5

const profitLossReportRows = computed(() => props.ledger?.reports?.profitLossByWipe ?? [])
const maxCycleResult = computed(() => Math.max(1, ...profitLossReportRows.value.map(row => Math.abs(row.value))))

const incomeSourceReportRows = computed(() => normalizeReportRows(props.ledger?.reports?.incomeBySource ?? [], {
  limit: 5,
  aggregateRemainder: true,
}))

const tradeCommodityReportRows = computed(() => normalizeReportRows(props.ledger?.reports?.tradeProfitByCommodity ?? [], {
  limit: 0,
}))
const maxCommodityResult = computed(() => Math.max(1, ...tradeCommodityReportRows.value.map(row => Math.abs(row.value))))

const inventoryCategoryReportRows = computed(() => normalizeReportRows(props.ledger?.reports?.inventoryValueByCategory ?? [], {
  limit: 5,
  aggregateRemainder: true,
}))

const reportSummaryCards = computed(() => [
  {
    label: 'Net Across Shown Cycles',
    value: formatSignedMoney(sumReportValues(profitLossReportRows.value)),
    detail: `${profitLossReportRows.value.length || 0} cycle snapshots`,
  },
  {
    label: 'Tracked Income',
    value: formatMoney(sumReportValues(incomeSourceReportRows.value)),
    detail: topReportLabel(incomeSourceReportRows.value, 'No income logged'),
  },
  {
    label: 'Net Commodity Profit',
    value: formatSignedMoney(sumReportValues(tradeCommodityReportRows.value)),
    detail: `${formatCount(tradeCommodityReportRows.value.length)} commodities with a nonzero result`,
  },
  {
    label: 'Tracked Inventory Value',
    value: formatMoney(sumReportValues(inventoryCategoryReportRows.value)),
    detail: topReportLabel(inventoryCategoryReportRows.value, 'No valued inventory yet'),
  },
])
const tabKeys = tabs.map(tab => tab.key)
const ledgerTabStorageKey = computed(() => {
  if (isSquadronLedger.value) {
    return `horizon.ledger.active-tab.squadron.${props.squadron?.id ?? 'current'}`
  }

  if (isOrganizationLedger.value) {
    return 'horizon.ledger.active-tab.organization'
  }

  return 'horizon.ledger.active-tab.personal'
})

const editingTransactionId = ref(null)
const editingTradeId = ref(null)
const editingInventoryItemId = ref(null)
const editingShipId = ref(null)
const transactionDrawerOpen = ref(false)
const tradeDrawerOpen = ref(false)
const inventoryDrawerOpen = ref(false)
const shipDrawerOpen = ref(false)
const fundTransferDrawerOpen = ref(false)
const inventoryTransferDrawerOpen = ref(false)
const suppressInventorySourceReset = ref(false)
const confirmDialog = ref(null)
const pendingConfirmation = ref(null)
const lastAppliedTradeBuyPrice = ref(null)
const lastAppliedTradeSellPrice = ref(null)
const lastAppliedInventoryPurchasePrice = ref(null)
const lastAppliedInventoryEstimatedValue = ref(null)
const lastAppliedInventoryCategory = ref(null)
const lastAppliedInventoryUnitLabel = ref(null)
const lastAppliedShipPurchasePrice = ref(null)

const LEDGER_DEFAULTS_KEY = 'horizon-ledger-defaults-v1'
const DEFAULT_TRADE_UNIT_TYPE = 'SCU'
const rememberedDefaults = ref(readRememberedLedgerDefaults())

const transactionForm = useForm({
  ledger_account_id: props.ledger?.account?.id ?? null,
  wipe_cycle_id: null,
  type: 'income',
  amount: '',
  currency: props.ledger?.account?.currency ?? 'aUEC',
  source_type: '',
  description: '',
  transaction_date: '',
  related_operation_id: '',
  related_uex_type: '',
  related_uex_id: '',
  notes: '',
})

const transferForm = useForm({
  wipe_cycle_id: null,
  destination_type: '',
  destination_user_id: '',
  destination_squadron_id: '',
  amount: '',
  description: '',
  transaction_date: '',
  notes: '',
})

const inventoryTransferForm = useForm({
  inventory_item_id: '',
  destination_type: '',
  destination_user_id: '',
  destination_squadron_id: '',
  quantity: '',
  notes: '',
})

const tradeForm = useForm({
  ledger_account_id: props.ledger?.account?.id ?? null,
  wipe_cycle_id: null,
  commodity_uex_id: '',
  quantity: '',
  unit_type: 'SCU',
  buy_price_per_unit: '',
  sell_price_per_unit: '',
  cargo_capacity_used: '',
  trade_date: '',
  notes: '',
})

const inventoryForm = useForm({
  wipe_cycle_id: null,
  source_type: 'item',
  uex_reference_type: 'item',
  uex_reference_id: '',
  custom_name: '',
  category: '',
  quantity: 1,
  unit_label: '',
  location_name: '',
  purchase_price: '',
  estimated_value: '',
  currency: props.ledger?.account?.currency ?? 'aUEC',
  status: 'owned',
  acquired_at: '',
  notes: '',
})

const shipForm = useForm({
  wipe_cycle_id: null,
  vehicle_uex_id: '',
  custom_name: '',
  serial_or_label: '',
  purchase_price: '',
  currency: props.ledger?.account?.currency ?? 'aUEC',
  acquisition_source: '',
  current_location: '',
  status: 'owned',
  acquired_at: '',
  notes: '',
})

const editorReferencesLoading = ref(false)
const requiredEditorReferences = computed(() => {
  if (!canEditCurrentView.value) return []

  if (activeTab.value === 'trades' && tradeDrawerOpen.value) return ['ledgerCommodityOptions', 'ledgerTradePricing']
  if (activeTab.value === 'inventory' && inventoryDrawerOpen.value) return ['ledgerItemOptions', 'ledgerCommodityOptions', 'ledgerInventoryValuations']
  if (activeTab.value === 'ships' && shipDrawerOpen.value) return ['ledgerShipPricing']

  if (activeTab.value === 'transactions' && transactionDrawerOpen.value) {
    if (transactionForm.related_uex_type === 'commodity') return ['ledgerCommodityOptions']
    if (['item', 'component'].includes(transactionForm.related_uex_type)) return ['ledgerItemOptions']
  }

  return []
})
const missingEditorReferences = computed(() => requiredEditorReferences.value.filter(key => page.props[key] == null))
const waitingEditor = computed(() => {
  if (!missingEditorReferences.value.length) return null

  if (activeTab.value === 'trades') return closeTradeDrawer
  if (activeTab.value === 'inventory') return closeInventoryDrawer
  if (activeTab.value === 'ships') return closeShipDrawer

  return null
})

function loadEditorReferences() {
  if (editorReferencesLoading.value || !missingEditorReferences.value.length) return

  const only = missingEditorReferences.value
  editorReferencesLoading.value = true
  router.reload({
    only,
    preserveUrl: true,
    showProgress: false,
    onFinish: () => {
      editorReferencesLoading.value = false
      // The transaction reference type can change while its lookup is in flight.
      if (missingEditorReferences.value.some(key => !only.includes(key))) loadEditorReferences()
    },
  })
}

watch(requiredEditorReferences, loadEditorReferences)

const transactionRelatedOptions = computed(() => {
  switch (transactionForm.related_uex_type) {
    case 'commodity':
      return references.value.commodities ?? []
    case 'vehicle':
    case 'ship':
      return references.value.ships ?? []
    case 'item':
    case 'component':
      return references.value.items ?? []
    default:
      return []
  }
})

const inventoryReferenceOptions = computed(() => {
  switch (inventoryForm.source_type) {
    case 'commodity':
      return references.value.commodities ?? []
    case 'component':
    case 'item':
      return references.value.items ?? []
    default:
      return []
  }
})

const cycleSelectOptions = computed(() => wipeCycles.value.map(wipe => ({
  value: String(wipe.id),
  label: wipe.is_current ? `${wipe.name} (Current)` : wipe.name,
})))
const formCycleOptions = computed(() => {
  const current = currentWipe.value ?? wipeCycles.value.find(wipe => wipe.is_current)

  if (! current) {
    return cycleSelectOptions.value.filter(option => option.label.endsWith('(Current)'))
  }

  return [{
    value: String(current.id),
    label: `${current.name} (Current)`,
  }]
})

const transactionRelatedSelectOptions = computed(() => transactionRelatedOptions.value.map(option => ({
  value: String(option.uex_id),
  label: option.name,
})))

const commoditySelectOptions = computed(() => (references.value.commodities ?? []).map(commodity => ({
  value: String(commodity.uex_id),
  label: commodity.name,
})))

const transferTargets = computed(() => props.ledger?.transferTargets ?? [])
const transferInventoryItems = computed(() => props.ledger?.transferInventoryOptions ?? [])
const pendingFundTransfers = computed(() => props.ledger?.pendingFundTransfers ?? [])
const pendingInventoryTransfers = computed(() => props.ledger?.pendingInventoryTransfers ?? [])
const recentFundTransfers = computed(() => props.ledger?.recentFundTransfers ?? [])
const recentInventoryTransfers = computed(() => props.ledger?.recentInventoryTransfers ?? [])
const pendingTransferCount = computed(() => pendingFundTransfers.value.length + pendingInventoryTransfers.value.length)
const transferApprovalCount = computed(() => [...pendingFundTransfers.value, ...pendingInventoryTransfers.value]
    .filter(transfer => transfer?.can_approve)
    .length)
const transferTabBadge = computed(() => transferApprovalCount.value > 99 ? '99+' : transferApprovalCount.value || null)
const transferTargetOptions = computed(() => transferTargets.value.map(target => ({
  value: target.key,
  label: target.label,
})))
const transferInventoryItemOptions = computed(() => transferInventoryItems.value.map(item => ({
  value: String(item.id),
  label: `${item.label} (${formatLedgerQuantity(item.quantity)} ${item.unit_label})`,
})))
const operationEntryFilterOptions = [
  { value: 'all', label: 'All Entries' },
  { value: 'operation', label: 'Operation Linked' },
]
const transactionSearch = ref('')
const transactionEntryFilter = ref('all')
const transactionTypeFilter = ref('')
const inventorySearch = ref('')
const inventoryEntryFilter = ref('all')
const inventorySourceFilter = ref('')
const tradeSearch = ref('')
const tradeResultFilter = ref('')
const shipSearch = ref('')
const shipStatusFilter = ref('')
const tradeResultOptions = [
  { value: '', label: 'All Results' },
  { value: 'profit', label: 'Profit' },
  { value: 'loss', label: 'Loss' },
  { value: 'even', label: 'Break Even' },
]
const fundTransferHistoryPage = ref(1)
const inventoryTransferHistoryPage = ref(1)
const transactions = computed(() => props.ledger?.transactions ?? [])
const filteredTransactions = computed(() => {
  const query = transactionSearch.value.trim().toLowerCase()

  return transactions.value.filter(transaction => {
    if (transactionTypeFilter.value && transaction.type !== transactionTypeFilter.value) return false

    if (transactionEntryFilter.value === 'operation' && !isOperationLinkedEntry(transaction)) {
      return false
    }

    if (!query) {
      return true
    }

    return [
      transaction.description,
      transaction.source_type,
      transaction.notes,
      transaction.operation_title,
    ].some(value => String(value ?? '').toLowerCase().includes(query))
  })
})
const transactionResultsLabel = computed(() => {
  if (!filteredTransactions.value.length) {
    return transactionEntryFilter.value === 'operation'
      ? 'No operation-linked entries match this filter yet.'
      : 'No transactions match this search yet.'
  }

  return ledgerPageRange('transactions', 'transactions')
})
const inventoryItems = computed(() => props.ledger?.inventoryItems ?? [])
const filteredInventoryItems = computed(() => {
  const query = inventorySearch.value.trim().toLowerCase()

  return inventoryItems.value.filter(item => {
    if (inventorySourceFilter.value && item.source_type !== inventorySourceFilter.value) return false

    if (inventoryEntryFilter.value === 'operation' && !isOperationLinkedEntry(item)) {
      return false
    }

    if (!query) {
      return true
    }

    return [
      item.reference_label,
      item.custom_name,
      item.category,
      item.location_name,
      item.status,
      item.unit_label,
      item.notes,
      item.operation_title,
    ].some(value => String(value ?? '').toLowerCase().includes(query))
  })
})
const inventoryResultsLabel = computed(() => {
  if (!filteredInventoryItems.value.length) {
    return inventoryEntryFilter.value === 'operation'
      ? 'No operation-linked inventory matches this filter yet.'
      : 'No inventory records match this search.'
  }

  return ledgerPageRange('inventory', 'inventory records')
})
const trades = computed(() => props.ledger?.trades ?? [])
const filteredTrades = computed(() => trades.value.filter(trade => {
  const profit = Number(trade.profit ?? 0)
  const result = profit > 0 ? 'profit' : profit < 0 ? 'loss' : 'even'
  return (!tradeResultFilter.value || result === tradeResultFilter.value)
    && matchesLedgerSearch(tradeSearch.value, [trade.commodity, trade.buy_terminal, trade.sell_terminal, trade.ship_asset, trade.notes])
}))
const ships = computed(() => props.ledger?.shipAssets ?? [])
const filteredShips = computed(() => ships.value.filter(ship =>
  (!shipStatusFilter.value || ship.status === shipStatusFilter.value)
  && matchesLedgerSearch(shipSearch.value, [ship.ship_name, ship.custom_name, ship.serial_or_label, ship.current_location, ship.notes])
))
const fleetStatusOptions = computed(() => [
  { value: '', label: 'All Statuses' },
  ...[...new Set(ships.value.map(ship => ship.status).filter(Boolean))].sort().map(status => ({
    value: status,
    label: formatLedgerStatus(status),
  })),
])
const ledgerLists = {
  transactions: filteredTransactions,
  trades: filteredTrades,
  inventory: filteredInventoryItems,
  ships: filteredShips,
}
const ledgerListHeading = ref(null)
const ledgerListPages = ref({ transactions: 1, trades: 1, inventory: 1, ships: 1 })
const activeLedgerPage = computed(() => ledgerLists[activeTab.value] ? ledgerListPages.value[activeTab.value] : 1)
const activeLedgerPageCount = computed(() => ledgerLists[activeTab.value] ? ledgerPageCount(activeTab.value) : 1)

function ledgerPageCount(key) {
  return Math.max(1, Math.ceil(ledgerLists[key].value.length / LEDGER_PAGE_SIZE))
}

function ledgerPageStart(key) {
  return (ledgerListPages.value[key] - 1) * LEDGER_PAGE_SIZE
}

function paginatedLedgerRecords(key) {
  const start = ledgerPageStart(key)
  return ledgerLists[key].value.slice(start, start + LEDGER_PAGE_SIZE)
}

function ledgerPageRange(key, label) {
  const total = ledgerLists[key].value.length
  if (!total) return `0 ${label}`
  const start = ledgerPageStart(key)
  return `Showing ${start + 1}-${Math.min(start + LEDGER_PAGE_SIZE, total)} of ${total} ${label}`
}

function changeLedgerPage(direction) {
  const page = activeLedgerPage.value + direction
  if (page < 1 || page > activeLedgerPageCount.value) return

  ledgerListPages.value[activeTab.value] = page
  ledgerListHeading.value?.focus()
  ledgerListHeading.value?.scrollIntoView({ block: 'start' })
}

const recentFundTransferPageCount = computed(() => Math.max(1, Math.ceil(recentFundTransfers.value.length / TRANSFER_HISTORY_PAGE_SIZE)))
const paginatedRecentFundTransfers = computed(() => {
  const start = (fundTransferHistoryPage.value - 1) * TRANSFER_HISTORY_PAGE_SIZE
  return recentFundTransfers.value.slice(start, start + TRANSFER_HISTORY_PAGE_SIZE)
})
const recentFundTransferResultsLabel = computed(() => {
  if (!recentFundTransfers.value.length) {
    return 'No recent fund transfers yet.'
  }

  const start = ((fundTransferHistoryPage.value - 1) * TRANSFER_HISTORY_PAGE_SIZE) + 1
  const end = Math.min(fundTransferHistoryPage.value * TRANSFER_HISTORY_PAGE_SIZE, recentFundTransfers.value.length)

  return `Showing ${start}-${end} of ${recentFundTransfers.value.length} recent fund transfers`
})
const recentInventoryTransferPageCount = computed(() => Math.max(1, Math.ceil(recentInventoryTransfers.value.length / TRANSFER_HISTORY_PAGE_SIZE)))
const paginatedRecentInventoryTransfers = computed(() => {
  const start = (inventoryTransferHistoryPage.value - 1) * TRANSFER_HISTORY_PAGE_SIZE
  return recentInventoryTransfers.value.slice(start, start + TRANSFER_HISTORY_PAGE_SIZE)
})
const recentInventoryTransferResultsLabel = computed(() => {
  if (!recentInventoryTransfers.value.length) {
    return 'No recent item transfers yet.'
  }

  const start = ((inventoryTransferHistoryPage.value - 1) * TRANSFER_HISTORY_PAGE_SIZE) + 1
  const end = Math.min(inventoryTransferHistoryPage.value * TRANSFER_HISTORY_PAGE_SIZE, recentInventoryTransfers.value.length)

  return `Showing ${start}-${end} of ${recentInventoryTransfers.value.length} recent item transfers`
})

const inventoryReferenceSelectOptions = computed(() => inventoryReferenceOptions.value.map(option => ({
  value: String(option.uex_id),
  label: option.name,
})))

const shipSelectOptions = computed(() => (references.value.ships ?? []).map(ship => ({
  value: String(ship.uex_id),
  label: ship.name,
})))
const shipReferenceByVehicleId = computed(() => mapSuggestionsByUexId(references.value.ships ?? []))

const transactionSourceSuggestions = computed(() => rememberedDefaults.value.transactionSourceHistory ?? [])
const shipAcquisitionSourceSuggestions = computed(() => rememberedDefaults.value.shipAcquisitionSourceHistory ?? [])

const tradePricingByCommodityId = computed(() => mapSuggestionsByUexId(references.value.tradePricing ?? []))
const inventoryCommodityValuationsById = computed(() => mapSuggestionsByUexId(references.value.inventoryValuations?.commodities ?? []))
const inventoryItemValuationsById = computed(() => mapSuggestionsByUexId(references.value.inventoryValuations?.items ?? []))
const itemOptionsById = computed(() => mapSuggestionsByUexId(references.value.items ?? []))
const shipPricingByVehicleId = computed(() => mapSuggestionsByUexId(references.value.shipPricing ?? []))
const selectedTransferTargetKey = ref('')
const selectedTransferTarget = computed(() => transferTargets.value.find(target => target.key === selectedTransferTargetKey.value) ?? null)
const canTransferFunds = computed(() => canEditCurrentView.value && transferTargets.value.length > 0)
const selectedInventoryTransferTargetKey = ref('')
const selectedInventoryTransferTarget = computed(() => transferTargets.value.find(target => target.key === selectedInventoryTransferTargetKey.value) ?? null)
const selectedInventoryTransferItem = computed(() => transferInventoryItems.value.find(item => String(item.id) === String(inventoryTransferForm.inventory_item_id ?? '')) ?? null)
const canTransferInventory = computed(() => canEditCurrentView.value && transferTargets.value.length > 0 && transferInventoryItems.value.length > 0)
const openTransferPanels = ref({
  recent: false,
  recentInventory: false,
  funds: false,
  inventory: false,
})

const selectedTradePricing = computed(() => tradePricingByCommodityId.value[String(tradeForm.commodity_uex_id ?? '')] ?? null)
const selectedInventorySuggestion = computed(() => {
  const referenceId = String(inventoryForm.uex_reference_id ?? '')

  if (!referenceId) {
    return null
  }

  if (inventoryForm.source_type === 'commodity') {
    return inventoryCommodityValuationsById.value[referenceId] ?? null
  }

  if (inventoryForm.source_type === 'item' || inventoryForm.source_type === 'component') {
    return inventoryItemValuationsById.value[referenceId] ?? null
  }

  return null
})
const selectedShipPricing = computed(() => shipPricingByVehicleId.value[String(shipForm.vehicle_uex_id ?? '')] ?? null)
const selectedShipReference = computed(() => shipReferenceByVehicleId.value[String(shipForm.vehicle_uex_id ?? '')] ?? null)

function shipImageUrlForVehicle(vehicleUexId) {
  return shipReferenceByVehicleId.value[String(vehicleUexId ?? '')]?.image_url ?? null
}

function isTransferPanelOpen(panel) {
  return openTransferPanels.value[panel] === true
}

function toggleTransferPanel(panel) {
  openTransferPanels.value[panel] = !openTransferPanels.value[panel]
}

function readOnlySectionContent(title, noun) {
  if (isHistoryView.value) {
    return {
      heading: `${title} History`,
      body: `This cycle view is archived, so ${noun} are locked. Switch back to the current cycle to add, edit, move, or delete records.`,
    }
  }

  if (isOrganizationLedger.value) {
    return {
      heading: `Organization ${title} History`,
      body: `These shared ${noun} stay visible here, but only org ledger managers can change them.`,
    }
  }

  if (isSquadronLedger.value) {
    return {
      heading: `Squadron ${title} History`,
      body: `These shared ${noun} stay visible here, but only squadron ledger managers can change them.`,
    }
  }

  return {
    heading: `${title} History`,
    body: `This ledger view is read only right now, so ${noun} cannot be changed from here.`,
  }
}
const overviewScopeLabel = computed(() => {
  if (loadedWipeFilter.value === 'all') {
    return 'All Cycles Snapshot'
  }

  if (selectedWipe.value && !selectedWipe.value.is_current) {
    return `${selectedWipe.value.name} Snapshot`
  }

  return 'This Cycle Snapshot'
})
const tradeRouteAssist = computed(() => {
  if (!selectedTradePricing.value) {
    return null
  }

  const buyPrice = normalizeNumericValue(selectedTradePricing.value.buy_price_per_unit)
  const sellPrice = normalizeNumericValue(selectedTradePricing.value.sell_price_per_unit)
  const hasQuantity = !isBlankValue(tradeForm.quantity)
  const quantity = effectiveQuantity(tradeForm.quantity)
  const marginPerUnit = buyPrice !== null && sellPrice !== null
    ? Math.round(sellPrice - buyPrice)
    : null
  const estimatedProfit = marginPerUnit !== null && hasQuantity
    ? Math.round(marginPerUnit * quantity)
    : null

  return {
    buyPrice,
    buyTerminalName: selectedTradePricing.value.buy_terminal_name,
    sellPrice,
    sellTerminalName: selectedTradePricing.value.sell_terminal_name,
    marginPerUnit,
    estimatedProfit,
    quantity,
  }
})

const wipeBanner = computed(() => {
  if (!selectedWipe.value || selectedWipe.value.is_current) {
    return null
  }

  if (isSquadronLedger.value) {
    return `Viewing archived squadron ledger data from ${selectedWipe.value.name}.`
  }

  if (isOrganizationLedger.value) {
    return `Viewing archived organization ledger data from ${selectedWipe.value.name}.`
  }

  return `Viewing archived Ledger data from ${selectedWipe.value.name}.`
})

const transactionModeLabel = computed(() => (editingTransactionId.value ? 'Edit Transaction' : 'Add Transaction'))
const tradeModeLabel = computed(() => (editingTradeId.value ? 'Edit Trade' : 'Log Trade'))
const inventoryModeLabel = computed(() => (editingInventoryItemId.value ? 'Edit Inventory' : 'Add Inventory'))
const shipModeLabel = computed(() => (editingShipId.value ? 'Edit Ship Asset' : 'Add Ship Asset'))

function isOperationLinkedEntry(entry) {
  return Boolean(
    entry?.is_operation_settlement
    || entry?.related_operation_id
    || entry?.operation_title,
  )
}

function ledgerIndexHref(params = {}) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger', params)
  }

  if (isSquadronLedger.value) {
    if (props.squadron?.slug) {
      return route('squadrons.ledger', { squadron: props.squadron.slug, ...params })
    }

    return route('squadrons.ledgerById', { squadron: props.squadron?.id, ...params })
  }

  return route('ledger.index', params)
}

function transactionStoreHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.store')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.store', { squadron: props.squadron?.id })
  }

  return route('ledger.transactions.store')
}

function transactionUpdateHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.update', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.update', { squadron: props.squadron?.id, transaction: id })
  }

  return route('ledger.transactions.update', id)
}

function transactionDestroyHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.destroy', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.destroy', { squadron: props.squadron?.id, transaction: id })
  }

  return route('ledger.transactions.destroy', id)
}

function transactionTransferHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.transfer')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.transfer', { squadron: props.squadron?.id })
  }

  return route('ledger.transactions.transfer')
}

function transactionTransferApproveHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.transfer.approve', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.transfer.approve', { squadron: props.squadron?.id, transferRequest: id })
  }

  return route('ledger.transactions.transfer.approve', id)
}

function transactionTransferRejectHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.transfer.reject', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.transfer.reject', { squadron: props.squadron?.id, transferRequest: id })
  }

  return route('ledger.transactions.transfer.reject', id)
}

function transactionTransferReverseHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.transactions.transfer.reverse', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.transactions.transfer.reverse', { squadron: props.squadron?.id, transferRequest: id })
  }

  return route('ledger.transactions.transfer.reverse', id)
}

function inventoryTransferHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.inventory.transfer')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.transfer', { squadron: props.squadron?.id })
  }

  return route('ledger.inventory.transfer')
}

function inventoryTransferApproveHref(id) {
  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.transfer.approve', { squadron: props.squadron?.id, transferRequest: id })
  }

  return route('ledger.inventory.transfer.approve', id)
}

function inventoryTransferRejectHref(id) {
  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.transfer.reject', { squadron: props.squadron?.id, transferRequest: id })
  }

  return route('ledger.inventory.transfer.reject', id)
}

function tradeStoreHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.trades.store')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.trades.store', { squadron: props.squadron?.id })
  }

  return route('ledger.trades.store')
}

function tradeUpdateHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.trades.update', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.trades.update', { squadron: props.squadron?.id, trade: id })
  }

  return route('ledger.trades.update', id)
}

function tradeDestroyHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.trades.destroy', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.trades.destroy', { squadron: props.squadron?.id, trade: id })
  }

  return route('ledger.trades.destroy', id)
}

function inventoryStoreHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.inventory.store')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.store', { squadron: props.squadron?.id })
  }

  return route('ledger.inventory.store')
}

function inventoryUpdateHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.inventory.update', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.update', { squadron: props.squadron?.id, inventoryItem: id })
  }

  return route('ledger.inventory.update', id)
}

function inventoryDestroyHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.inventory.destroy', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.inventory.destroy', { squadron: props.squadron?.id, inventoryItem: id })
  }

  return route('ledger.inventory.destroy', id)
}

function shipStoreHref() {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.ships.store')
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.ships.store', { squadron: props.squadron?.id })
  }

  return route('ledger.ships.store')
}

function shipUpdateHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.ships.update', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.ships.update', { squadron: props.squadron?.id, ship: id })
  }

  return route('ledger.ships.update', id)
}

function shipDestroyHref(id) {
  if (isOrganizationLedger.value) {
    return route('organization.ledger.ships.destroy', id)
  }

  if (isSquadronLedger.value) {
    return route('squadrons.ledger.ships.destroy', { squadron: props.squadron?.id, ship: id })
  }

  return route('ledger.ships.destroy', id)
}

watch(
  [() => tradeForm.commodity_uex_id, () => references.value.tradePricing],
  () => {
    if (references.value.tradePricing) applyTradeSuggestions()
  }
)

watch(
  ledgerTabStorageKey,
  () => {
    if (typeof window === 'undefined') {
      return
    }

    try {
      const storedTab = window.localStorage.getItem(ledgerTabStorageKey.value)

      if (storedTab && tabKeys.includes(storedTab)) {
        activeTab.value = storedTab
        return
      }
    } catch {
      // Ignore local storage issues and keep the default overview tab.
    }

    activeTab.value = 'overview'
  },
  { immediate: true }
)

watch(activeTab, value => {
  if (typeof window === 'undefined' || !tabKeys.includes(value)) {
    return
  }

  window.localStorage.setItem(ledgerTabStorageKey.value, value)
})

const ledgerListFilters = {
  transactions: [transactionSearch, transactionEntryFilter, transactionTypeFilter],
  trades: [tradeSearch, tradeResultFilter],
  inventory: [inventorySearch, inventoryEntryFilter, inventorySourceFilter],
  ships: [shipSearch, shipStatusFilter],
}

for (const key of Object.keys(ledgerLists)) {
  watch([...ledgerListFilters[key], loadedWipeFilter, ledgerTabStorageKey], () => {
    ledgerListPages.value[key] = 1
  })
  watch(() => ledgerPageCount(key), count => {
    ledgerListPages.value[key] = Math.min(ledgerListPages.value[key], count)
  })
}

watch(recentFundTransfers, items => {
  if (!items.length) {
    fundTransferHistoryPage.value = 1
    return
  }

  if (fundTransferHistoryPage.value > recentFundTransferPageCount.value) {
    fundTransferHistoryPage.value = recentFundTransferPageCount.value
  }
})

watch(recentInventoryTransfers, items => {
  if (!items.length) {
    inventoryTransferHistoryPage.value = 1
    return
  }

  if (inventoryTransferHistoryPage.value > recentInventoryTransferPageCount.value) {
    inventoryTransferHistoryPage.value = recentInventoryTransferPageCount.value
  }
})

watch(wipeFilter, value => {
  if (String(value) === loadedWipeFilter.value) return

  router.visit(ledgerIndexHref(value && value !== 'current' ? { wipe: value } : {}), {
    data: value && value !== 'current' ? { wipe: value } : {},
    preserveState: true,
    preserveScroll: true,
    replace: true,
    only: ['ledger', 'filters', 'flash'],
    onStart: () => { cycleLoading.value = true },
    onFinish: () => {
      cycleLoading.value = false
      wipeFilter.value = loadedWipeFilter.value
    },
  })
})

watch(loadedWipeFilter, value => {
  wipeFilter.value = value
})

watch(
  () => inventoryForm.source_type,
  value => {
    if (suppressInventorySourceReset.value) {
      return
    }

    inventoryForm.uex_reference_type = value === 'custom' ? '' : value
    inventoryForm.uex_reference_id = ''
  }
)

watch(
  () => selectedTransferTargetKey.value,
  () => {
    if (!selectedTransferTarget.value) {
      transferForm.destination_type = ''
      transferForm.destination_user_id = ''
      transferForm.destination_squadron_id = ''
      return
    }

    transferForm.destination_type = selectedTransferTarget.value.type ?? ''
    transferForm.destination_user_id = selectedTransferTarget.value.user_id ?? ''
    transferForm.destination_squadron_id = selectedTransferTarget.value.squadron_id ?? ''
  }
)

watch(
  () => selectedInventoryTransferTargetKey.value,
  () => {
    if (!selectedInventoryTransferTarget.value) {
      inventoryTransferForm.destination_type = ''
      inventoryTransferForm.destination_user_id = ''
      inventoryTransferForm.destination_squadron_id = ''
      return
    }

    inventoryTransferForm.destination_type = selectedInventoryTransferTarget.value.type ?? ''
    inventoryTransferForm.destination_user_id = selectedInventoryTransferTarget.value.user_id ?? ''
    inventoryTransferForm.destination_squadron_id = selectedInventoryTransferTarget.value.squadron_id ?? ''
  }
)

watch(
  [canTransferFunds, canTransferInventory],
  ([fundsAvailable, inventoryAvailable]) => {
    if (!fundsAvailable) {
      openTransferPanels.value.funds = false
      closeFundTransferDrawer()
    }

    if (!inventoryAvailable) {
      openTransferPanels.value.inventory = false
      closeInventoryTransferDrawer()
    }
  },
  { immediate: true }
)

watch(
  () => inventoryTransferForm.inventory_item_id,
  () => {
    if (!selectedInventoryTransferItem.value) {
      inventoryTransferForm.quantity = ''
      return
    }

    inventoryTransferForm.quantity = selectedInventoryTransferItem.value.quantity
  }
)

watch(
  [
    () => inventoryForm.source_type,
    () => inventoryForm.uex_reference_id,
    () => inventoryForm.quantity,
    () => references.value.inventoryValuations,
  ],
  () => {
    if (references.value.inventoryValuations) applyInventorySuggestions()
  }
)

watch(
  [() => shipForm.vehicle_uex_id, () => references.value.shipPricing],
  () => {
    if (references.value.shipPricing) applyShipSuggestions()
  }
)

resetTransactionForm()
resetTransferForm()
resetInventoryTransferForm()
resetTradeForm()
resetInventoryForm()
resetShipForm()

function defaultFormWipeId() {
  return preferredCycleId()
}

function withSuppressedInventorySourceReset(callback) {
  suppressInventorySourceReset.value = true
  callback()
  queueMicrotask(() => {
    suppressInventorySourceReset.value = false
  })
}

function showLedgerFormError(errors, fallbackMessage, title) {
  notifyErrorFromErrors(errors, fallbackMessage, title)
}

function isPositiveFormNumber(value) {
  if (value === null || value === undefined || String(value).trim() === '') {
    return false
  }

  const numericValue = Number(value)
  return Number.isInteger(numericValue) && numericValue > 0
}

function validateLedgerRequiredFields(form, validations, title, fallbackMessage = 'Please fill in the required fields and try again.') {
  form.clearErrors()

  const errors = Object.fromEntries(
    validations
      .filter(validation => validation.isMissing())
      .map(validation => [validation.field, validation.message])
  )

  if (!Object.keys(errors).length) {
    return true
  }

  form.setError(errors)
  showLedgerFormError(errors, fallbackMessage, title)
  return false
}

function readRememberedLedgerDefaults() {
  if (typeof window === 'undefined') {
    return {}
  }

  try {
    const stored = window.localStorage.getItem(LEDGER_DEFAULTS_KEY)
    return stored ? JSON.parse(stored) : {}
  } catch {
    return {}
  }
}

function persistRememberedLedgerDefaults(nextDefaults) {
  rememberedDefaults.value = {
    ...rememberedDefaults.value,
    ...nextDefaults,
  }

  if (typeof window === 'undefined') {
    return
  }

  window.localStorage.setItem(LEDGER_DEFAULTS_KEY, JSON.stringify(rememberedDefaults.value))
}

function rememberHistoryEntry(items = [], nextValue) {
  const trimmedValue = String(nextValue ?? '').trim()

  if (!trimmedValue) {
    return items
  }

  return [trimmedValue, ...items.filter(item => item !== trimmedValue)].slice(0, 6)
}

function preferredCycleId() {
  const preferredId = rememberedDefaults.value.preferredCycleId

  if (selectedWipe.value?.is_current && wipeFilter.value !== 'all') {
    return String(selectedWipe.value.id)
  }

  if (preferredId && wipeCycles.value.some(wipe => String(wipe.id) === String(preferredId) && wipe.is_current)) {
    return String(preferredId)
  }

  return currentWipe.value?.id ? String(currentWipe.value.id) : null
}

function rememberCommonLedgerDefaults(extraDefaults = {}) {
  persistRememberedLedgerDefaults({
    preferredCycleId: extraDefaults.preferredCycleId ?? preferredCycleId(),
    ...extraDefaults,
  })
}

function mapSuggestionsByUexId(entries = []) {
  return Object.fromEntries(entries.map(entry => [String(entry.uex_id), entry]))
}

function isBlankValue(value) {
  return value === null || value === undefined || String(value).trim() === ''
}

function normalizeNumericValue(value, precision = 0) {
  if (isBlankValue(value)) {
    return null
  }

  const numericValue = Number(value)

  if (Number.isNaN(numericValue)) {
    return null
  }

  return Number(numericValue.toFixed(precision))
}

function valuesMatch(currentValue, suggestedValue, precision = 0) {
  const normalizedCurrent = normalizeNumericValue(currentValue, precision)
  const normalizedSuggested = normalizeNumericValue(suggestedValue, precision)

  return normalizedCurrent !== null
    && normalizedSuggested !== null
    && normalizedCurrent === normalizedSuggested
}

function canReplaceSuggestedNumericValue(currentValue, lastAppliedValue, precision = 0) {
  return isBlankValue(currentValue) || valuesMatch(currentValue, lastAppliedValue, precision)
}

function canReplaceSuggestedTextValue(currentValue, lastAppliedValue) {
  return isBlankValue(currentValue) || String(currentValue) === String(lastAppliedValue ?? '')
}

function formatInputNumber(value, precision = 0) {
  const normalizedValue = normalizeNumericValue(value, precision)

  if (normalizedValue === null) {
    return ''
  }

  return normalizedValue
    .toFixed(precision)
    .replace(/\.0+$/, '')
    .replace(/(\.\d*?)0+$/, '$1')
}

function applySuggestedNumericField(form, field, nextValue, tracker, precision = 0) {
  if (nextValue === null || nextValue === undefined) {
    tracker.value = null
    return
  }

  if (!canReplaceSuggestedNumericValue(form[field], tracker.value, precision)) {
    return
  }

  const formattedValue = formatInputNumber(nextValue, precision)

  form[field] = formattedValue
  tracker.value = formattedValue
}

function applySuggestedTextField(form, field, nextValue, tracker) {
  if (!nextValue) {
    tracker.value = null
    return
  }

  if (!canReplaceSuggestedTextValue(form[field], tracker.value)) {
    return
  }

  form[field] = nextValue
  tracker.value = nextValue
}

function effectiveQuantity(value) {
  const normalizedQuantity = normalizeNumericValue(value)

  if (normalizedQuantity === null || normalizedQuantity <= 0) {
    return 1
  }

  return normalizedQuantity
}

function resetTradeSuggestionTracking() {
  lastAppliedTradeBuyPrice.value = null
  lastAppliedTradeSellPrice.value = null
}

function resetInventorySuggestionTracking() {
  lastAppliedInventoryPurchasePrice.value = null
  lastAppliedInventoryEstimatedValue.value = null
  lastAppliedInventoryCategory.value = null
  lastAppliedInventoryUnitLabel.value = null
}

function resetShipSuggestionTracking() {
  lastAppliedShipPurchasePrice.value = null
}

function applyTradeSuggestions() {
  const suggestion = selectedTradePricing.value

  if (!suggestion) {
    resetTradeSuggestionTracking()
    return
  }

  applySuggestedNumericField(tradeForm, 'buy_price_per_unit', suggestion.buy_price_per_unit, lastAppliedTradeBuyPrice)
  applySuggestedNumericField(tradeForm, 'sell_price_per_unit', suggestion.sell_price_per_unit, lastAppliedTradeSellPrice)
}

function applyInventorySuggestions() {
  if (inventoryForm.source_type === 'custom' || !inventoryForm.uex_reference_id) {
    resetInventorySuggestionTracking()
    return
  }

  const suggestion = selectedInventorySuggestion.value
  const itemOption = itemOptionsById.value[String(inventoryForm.uex_reference_id ?? '')] ?? null
  const quantity = effectiveQuantity(inventoryForm.quantity)
  const categorySuggestion = suggestion?.category
    ?? (inventoryForm.source_type === 'commodity'
      ? 'Commodity'
      : (itemOption?.type || (inventoryForm.source_type === 'component' ? 'Component' : 'Item')))
  const unitLabelSuggestion = suggestion?.unit_label ?? (inventoryForm.source_type === 'commodity' ? 'SCU' : 'units')

  applySuggestedTextField(inventoryForm, 'category', categorySuggestion, lastAppliedInventoryCategory)
  applySuggestedTextField(inventoryForm, 'unit_label', unitLabelSuggestion, lastAppliedInventoryUnitLabel)

  if (!suggestion) {
    return
  }

  if (suggestion.unit_purchase_price !== null && suggestion.unit_purchase_price !== undefined) {
    applySuggestedNumericField(
      inventoryForm,
      'purchase_price',
      suggestion.unit_purchase_price * quantity,
      lastAppliedInventoryPurchasePrice
    )
  }

  if (suggestion.unit_estimated_value !== null && suggestion.unit_estimated_value !== undefined) {
    applySuggestedNumericField(
      inventoryForm,
      'estimated_value',
      suggestion.unit_estimated_value * quantity,
      lastAppliedInventoryEstimatedValue
    )
  }
}

function applyShipSuggestions() {
  const suggestion = selectedShipPricing.value

  if (!suggestion) {
    resetShipSuggestionTracking()
    return
  }

  applySuggestedNumericField(shipForm, 'purchase_price', suggestion.purchase_price, lastAppliedShipPurchasePrice)
}

function resetTransactionForm() {
  editingTransactionId.value = null
  transactionForm.clearErrors()
  transactionForm.reset()
  transactionForm.ledger_account_id = props.ledger?.account?.id ?? null
  transactionForm.wipe_cycle_id = defaultFormWipeId()
  transactionForm.type = 'income'
  transactionForm.amount = ''
  transactionForm.currency = props.ledger?.account?.currency ?? 'aUEC'
  transactionForm.source_type = rememberedDefaults.value.lastTransactionSourceType ?? ''
  transactionForm.description = ''
  transactionForm.transaction_date = ''
  transactionForm.related_operation_id = ''
  transactionForm.related_uex_type = ''
  transactionForm.related_uex_id = ''
  transactionForm.notes = ''
}

function resetTransferForm() {
  transferForm.clearErrors()
  transferForm.reset()
  transferForm.wipe_cycle_id = defaultFormWipeId()
  transferForm.amount = ''
  transferForm.description = ''
  transferForm.transaction_date = ''
  transferForm.notes = ''
  selectedTransferTargetKey.value = transferTargets.value.length === 1
    ? transferTargets.value[0].key
    : ''
  transferForm.destination_type = selectedTransferTarget.value?.type ?? ''
  transferForm.destination_user_id = selectedTransferTarget.value?.user_id ?? ''
  transferForm.destination_squadron_id = selectedTransferTarget.value?.squadron_id ?? ''
}

function resetInventoryTransferForm() {
  inventoryTransferForm.clearErrors()
  inventoryTransferForm.reset()
  inventoryTransferForm.inventory_item_id = transferInventoryItems.value.length === 1
    ? String(transferInventoryItems.value[0].id)
    : ''
  inventoryTransferForm.quantity = selectedInventoryTransferItem.value?.quantity ?? ''
  inventoryTransferForm.notes = ''
  selectedInventoryTransferTargetKey.value = transferTargets.value.length === 1
    ? transferTargets.value[0].key
    : ''
  inventoryTransferForm.destination_type = selectedInventoryTransferTarget.value?.type ?? ''
  inventoryTransferForm.destination_user_id = selectedInventoryTransferTarget.value?.user_id ?? ''
  inventoryTransferForm.destination_squadron_id = selectedInventoryTransferTarget.value?.squadron_id ?? ''
}

function resetTradeForm() {
  editingTradeId.value = null
  tradeForm.clearErrors()
  tradeForm.reset()
  resetTradeSuggestionTracking()
  tradeForm.ledger_account_id = props.ledger?.account?.id ?? null
  tradeForm.wipe_cycle_id = defaultFormWipeId()
  tradeForm.commodity_uex_id = ''
  tradeForm.quantity = ''
  tradeForm.unit_type = rememberedDefaults.value.lastTradeUnitType ?? DEFAULT_TRADE_UNIT_TYPE
  tradeForm.buy_price_per_unit = ''
  tradeForm.sell_price_per_unit = ''
  tradeForm.cargo_capacity_used = ''
  tradeForm.trade_date = ''
  tradeForm.notes = ''
}

function resetInventoryForm() {
  editingInventoryItemId.value = null
  inventoryForm.clearErrors()
  inventoryForm.reset()
  resetInventorySuggestionTracking()

  withSuppressedInventorySourceReset(() => {
    inventoryForm.wipe_cycle_id = defaultFormWipeId()
    inventoryForm.source_type = rememberedDefaults.value.lastInventorySourceType ?? 'item'
    inventoryForm.uex_reference_type = inventoryForm.source_type === 'custom' ? '' : inventoryForm.source_type
    inventoryForm.uex_reference_id = ''
  })

  inventoryForm.custom_name = ''
  inventoryForm.category = ''
  inventoryForm.quantity = 1
  inventoryForm.unit_label = ''
  inventoryForm.location_name = ''
  inventoryForm.purchase_price = ''
  inventoryForm.estimated_value = ''
  inventoryForm.currency = props.ledger?.account?.currency ?? 'aUEC'
  inventoryForm.status = 'owned'
  inventoryForm.acquired_at = ''
  inventoryForm.notes = ''
}

function resetShipForm() {
  editingShipId.value = null
  shipForm.clearErrors()
  shipForm.reset()
  resetShipSuggestionTracking()
  shipForm.wipe_cycle_id = defaultFormWipeId()
  shipForm.vehicle_uex_id = ''
  shipForm.custom_name = ''
  shipForm.serial_or_label = ''
  shipForm.purchase_price = ''
  shipForm.currency = props.ledger?.account?.currency ?? 'aUEC'
  shipForm.acquisition_source = rememberedDefaults.value.lastShipAcquisitionSource ?? ''
  shipForm.current_location = ''
  shipForm.status = 'owned'
  shipForm.acquired_at = ''
  shipForm.notes = ''
}

function openTransactionDrawer() {
  resetTransactionForm()
  transactionDrawerOpen.value = true
}

function closeTransactionDrawer() {
  transactionDrawerOpen.value = false
  resetTransactionForm()
}

function openTradeDrawer() {
  resetTradeForm()
  tradeDrawerOpen.value = true
}

function closeTradeDrawer() {
  tradeDrawerOpen.value = false
  resetTradeForm()
}

function openInventoryDrawer() {
  resetInventoryForm()
  inventoryDrawerOpen.value = true
}

function closeInventoryDrawer() {
  inventoryDrawerOpen.value = false
  resetInventoryForm()
}

function openShipDrawer() {
  resetShipForm()
  shipDrawerOpen.value = true
}

function closeShipDrawer() {
  shipDrawerOpen.value = false
  resetShipForm()
}

function openFundTransferDrawer() {
  resetTransferForm()
  fundTransferDrawerOpen.value = true
}

function closeFundTransferDrawer() {
  fundTransferDrawerOpen.value = false
  resetTransferForm()
}

function openInventoryTransferDrawer() {
  resetInventoryTransferForm()
  inventoryTransferDrawerOpen.value = true
}

function closeInventoryTransferDrawer() {
  inventoryTransferDrawerOpen.value = false
  resetInventoryTransferForm()
}

function toLocalInputValue(value) {
  if (!value) return ''

  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''

  const localDate = new Date(date.getTime() - date.getTimezoneOffset() * 60000)
  return localDate.toISOString().slice(0, 16)
}

function ledgerDatePayload(value, original) {
  if (!value) return value
  // The picker uses local minutes; keep the original instant (including seconds) unless it was changed.
  if (original && value === toLocalInputValue(original)) return original
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toISOString()
}

function startTransactionEdit(transaction) {
  editingTransactionId.value = transaction.id
  transactionDrawerOpen.value = true
  transactionForm.clearErrors()
  transactionForm.ledger_account_id = transaction.ledger_account_id ?? props.ledger?.account?.id ?? null
  transactionForm.wipe_cycle_id = transaction.wipe_cycle_id ?? defaultFormWipeId()
  transactionForm.type = transaction.type ?? 'income'
  transactionForm.amount = transaction.amount ?? ''
  transactionForm.currency = transaction.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  transactionForm.source_type = transaction.source_type ?? ''
  transactionForm.description = transaction.description ?? ''
  transactionForm.transaction_date = toLocalInputValue(transaction.transaction_date)
  transactionForm.related_operation_id = transaction.related_operation_id ?? ''
  transactionForm.related_uex_type = transaction.related_uex_type ?? ''
  transactionForm.related_uex_id = transaction.related_uex_id ?? ''
  transactionForm.notes = transaction.notes ?? ''
}

function startTradeEdit(trade) {
  editingTradeId.value = trade.id
  tradeDrawerOpen.value = true
  tradeForm.clearErrors()
  resetTradeSuggestionTracking()
  tradeForm.ledger_account_id = trade.ledger_account_id ?? props.ledger?.account?.id ?? null
  tradeForm.wipe_cycle_id = trade.wipe_cycle_id ?? defaultFormWipeId()
  tradeForm.commodity_uex_id = trade.commodity_uex_id ?? ''
  tradeForm.quantity = trade.quantity ?? ''
  tradeForm.unit_type = trade.unit_type ?? 'SCU'
  tradeForm.buy_price_per_unit = trade.buy_price_per_unit ?? ''
  tradeForm.sell_price_per_unit = trade.sell_price_per_unit ?? ''
  tradeForm.cargo_capacity_used = trade.cargo_capacity_used ?? ''
  tradeForm.trade_date = toLocalInputValue(trade.trade_date)
  tradeForm.notes = trade.notes ?? ''
}

function startInventoryEdit(item) {
  editingInventoryItemId.value = item.id
  inventoryDrawerOpen.value = true
  inventoryForm.clearErrors()
  resetInventorySuggestionTracking()

  withSuppressedInventorySourceReset(() => {
    inventoryForm.wipe_cycle_id = item.wipe_cycle_id ?? defaultFormWipeId()
    inventoryForm.source_type = item.source_type ?? 'item'
    inventoryForm.uex_reference_type = item.source_type === 'custom'
      ? ''
      : (item.uex_reference_type ?? item.source_type ?? 'item')
    inventoryForm.uex_reference_id = item.uex_reference_id ?? ''
  })

  inventoryForm.custom_name = item.custom_name ?? ''
  inventoryForm.category = item.category ?? ''
  inventoryForm.quantity = item.quantity ?? 1
  inventoryForm.unit_label = item.unit_label ?? ''
  inventoryForm.location_name = item.location_name ?? ''
  inventoryForm.purchase_price = item.purchase_price ?? ''
  inventoryForm.estimated_value = item.estimated_value ?? ''
  inventoryForm.currency = item.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  inventoryForm.status = item.status ?? 'owned'
  inventoryForm.acquired_at = toLocalInputValue(item.acquired_at)
  inventoryForm.notes = item.notes ?? ''
}

function startShipEdit(ship) {
  editingShipId.value = ship.id
  shipDrawerOpen.value = true
  shipForm.clearErrors()
  resetShipSuggestionTracking()
  shipForm.wipe_cycle_id = ship.wipe_cycle_id ?? defaultFormWipeId()
  shipForm.vehicle_uex_id = ship.vehicle_uex_id ?? ''
  shipForm.custom_name = ship.custom_name ?? ''
  shipForm.serial_or_label = ship.serial_or_label ?? ''
  shipForm.purchase_price = ship.purchase_price ?? ''
  shipForm.currency = ship.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  shipForm.acquisition_source = ship.acquisition_source ?? ''
  shipForm.current_location = ship.current_location ?? ''
  shipForm.status = ship.status ?? 'owned'
  shipForm.acquired_at = toLocalInputValue(ship.acquired_at)
  shipForm.notes = ship.notes ?? ''
}

function duplicateTransaction(transaction) {
  resetTransactionForm()
  transactionDrawerOpen.value = true
  transactionForm.wipe_cycle_id = transaction.wipe_cycle_id ?? defaultFormWipeId()
  transactionForm.type = transaction.type ?? 'income'
  transactionForm.amount = transaction.amount ?? ''
  transactionForm.currency = transaction.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  transactionForm.source_type = transaction.source_type ?? ''
  transactionForm.description = transaction.description ?? ''
  transactionForm.transaction_date = toLocalInputValue(transaction.transaction_date)
  transactionForm.related_operation_id = transaction.related_operation_id ?? ''
  transactionForm.related_uex_type = transaction.related_uex_type ?? ''
  transactionForm.related_uex_id = transaction.related_uex_id ?? ''
  transactionForm.notes = transaction.notes ?? ''
}

function duplicateTrade(trade) {
  resetTradeForm()
  tradeDrawerOpen.value = true
  tradeForm.wipe_cycle_id = trade.wipe_cycle_id ?? defaultFormWipeId()
  tradeForm.commodity_uex_id = trade.commodity_uex_id ?? ''
  tradeForm.quantity = trade.quantity ?? ''
  tradeForm.unit_type = trade.unit_type ?? DEFAULT_TRADE_UNIT_TYPE
  tradeForm.buy_price_per_unit = trade.buy_price_per_unit ?? ''
  tradeForm.sell_price_per_unit = trade.sell_price_per_unit ?? ''
  tradeForm.cargo_capacity_used = trade.cargo_capacity_used ?? ''
  tradeForm.trade_date = toLocalInputValue(trade.trade_date)
  tradeForm.notes = trade.notes ?? ''
}

function duplicateInventoryItem(item) {
  resetInventoryForm()
  inventoryDrawerOpen.value = true

  withSuppressedInventorySourceReset(() => {
    inventoryForm.wipe_cycle_id = item.wipe_cycle_id ?? defaultFormWipeId()
    inventoryForm.source_type = item.source_type ?? 'item'
    inventoryForm.uex_reference_type = item.source_type === 'custom'
      ? ''
      : (item.uex_reference_type ?? item.source_type ?? 'item')
    inventoryForm.uex_reference_id = item.uex_reference_id ?? ''
  })

  inventoryForm.custom_name = item.custom_name ?? ''
  inventoryForm.category = item.category ?? ''
  inventoryForm.quantity = item.quantity ?? 1
  inventoryForm.unit_label = item.unit_label ?? ''
  inventoryForm.location_name = item.location_name ?? ''
  inventoryForm.purchase_price = item.purchase_price ?? ''
  inventoryForm.estimated_value = item.estimated_value ?? ''
  inventoryForm.currency = item.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  inventoryForm.status = item.status ?? 'owned'
  inventoryForm.acquired_at = toLocalInputValue(item.acquired_at)
  inventoryForm.notes = item.notes ?? ''
}

function duplicateShip(ship) {
  resetShipForm()
  shipDrawerOpen.value = true
  shipForm.wipe_cycle_id = ship.wipe_cycle_id ?? defaultFormWipeId()
  shipForm.vehicle_uex_id = ship.vehicle_uex_id ?? ''
  shipForm.custom_name = ship.custom_name ?? ''
  shipForm.serial_or_label = ship.serial_or_label ?? ''
  shipForm.purchase_price = ship.purchase_price ?? ''
  shipForm.currency = ship.currency ?? props.ledger?.account?.currency ?? 'aUEC'
  shipForm.acquisition_source = ship.acquisition_source ?? ''
  shipForm.current_location = ship.current_location ?? ''
  shipForm.status = ship.status ?? 'owned'
  shipForm.acquired_at = toLocalInputValue(ship.acquired_at)
  shipForm.notes = ship.notes ?? ''
}

function submitTransaction() {
  const originalDate = transactions.value.find(transaction => transaction.id === editingTransactionId.value)?.transaction_date
  transactionForm.transform(data => ({ ...data, transaction_date: ledgerDatePayload(data.transaction_date, originalDate) }))
  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please fill in the required transaction details.', 'Missing Transaction Info')
    },
    onSuccess: () => {
      rememberCommonLedgerDefaults({
        preferredCycleId: transactionForm.wipe_cycle_id,
        lastTransactionSourceType: transactionForm.source_type,
        transactionSourceHistory: rememberHistoryEntry(transactionSourceSuggestions.value, transactionForm.source_type),
      })
      closeTransactionDrawer()
    },
  }

  if (editingTransactionId.value) {
    transactionForm.put(transactionUpdateHref(editingTransactionId.value), options)
    return
  }

  transactionForm.post(transactionStoreHref(), options)
}

function submitTransfer() {
  if (!validateLedgerRequiredFields(transferForm, [
    {
      field: 'destination_type',
      message: 'Choose where you want to send these funds before submitting the transfer.',
      isMissing: () => !selectedTransferTarget.value || !String(transferForm.destination_type ?? '').trim(),
    },
    {
      field: 'amount',
      message: 'Enter a transfer amount greater than zero.',
      isMissing: () => !isPositiveFormNumber(transferForm.amount),
    },
    {
      field: 'description',
      message: 'Add a reason or short description for this fund transfer.',
      isMissing: () => !String(transferForm.description ?? '').trim(),
    },
  ], 'Missing Transfer Info', 'Please choose a destination, amount, and reason for the transfer.')) {
    return
  }

  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please choose a destination, amount, and reason for the transfer.', 'Missing Transfer Info')
    },
    onSuccess: () => {
      closeFundTransferDrawer()
    },
  }

  transferForm.post(transactionTransferHref(), options)
}

function submitInventoryTransfer() {
  if (!validateLedgerRequiredFields(inventoryTransferForm, [
    {
      field: 'inventory_item_id',
      message: 'Choose which item or record you want to move first.',
      isMissing: () => !String(inventoryTransferForm.inventory_item_id ?? '').trim(),
    },
    {
      field: 'destination_type',
      message: 'Choose where you want to send this item before submitting the transfer.',
      isMissing: () => !selectedInventoryTransferTarget.value || !String(inventoryTransferForm.destination_type ?? '').trim(),
    },
    {
      field: 'quantity',
      message: 'Enter a quantity greater than zero for this item transfer.',
      isMissing: () => !isPositiveFormNumber(inventoryTransferForm.quantity),
    },
  ], 'Missing Inventory Transfer Info', 'Please choose an inventory record, destination, and quantity to move.')) {
    return
  }

  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please choose an inventory record, destination, and quantity to move.', 'Missing Inventory Transfer Info')
    },
    onSuccess: () => {
      closeInventoryTransferDrawer()
    },
  }

  inventoryTransferForm.post(inventoryTransferHref(), options)
}

function approveFundTransfer(transfer) {
  pendingConfirmation.value = {
    title: 'Approve Transfer',
    message: 'Approve this fund transfer request?',
    confirmLabel: 'Approve',
    variant: 'success',
    action: ({ close, finish }) => {
      router.post(transactionTransferApproveHref(transfer.id), {}, {
        preserveScroll: true,
        onSuccess: () => {
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function rejectFundTransfer(transfer) {
  pendingConfirmation.value = {
    title: 'Reject Transfer',
    message: 'Reject this fund transfer request?',
    confirmLabel: 'Reject',
    variant: 'danger',
    action: ({ close, finish }) => {
      router.post(transactionTransferRejectHref(transfer.id), {}, {
        preserveScroll: true,
        onSuccess: () => {
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function reverseFundTransfer(transfer) {
  pendingConfirmation.value = {
    title: 'Reverse Transfer',
    message: 'Reverse this completed fund transfer and write the matching undo records?',
    confirmLabel: 'Reverse',
    variant: 'danger',
    action: ({ close, finish }) => {
      router.post(transactionTransferReverseHref(transfer.id), {}, {
        preserveScroll: true,
        onSuccess: () => {
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function approveInventoryTransfer(transfer) {
  pendingConfirmation.value = {
    title: 'Approve Inventory Move',
    message: 'Approve this inventory transfer request?',
    confirmLabel: 'Approve',
    variant: 'success',
    action: ({ close, finish }) => {
      router.post(inventoryTransferApproveHref(transfer.id), {}, {
        preserveScroll: true,
        onSuccess: () => {
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function rejectInventoryTransfer(transfer) {
  pendingConfirmation.value = {
    title: 'Reject Inventory Move',
    message: 'Reject this inventory transfer request?',
    confirmLabel: 'Reject',
    variant: 'danger',
    action: ({ close, finish }) => {
      router.post(inventoryTransferRejectHref(transfer.id), {}, {
        preserveScroll: true,
        onSuccess: () => {
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function submitTrade() {
  const originalDate = trades.value.find(trade => trade.id === editingTradeId.value)?.trade_date
  tradeForm.transform(data => ({ ...data, trade_date: ledgerDatePayload(data.trade_date, originalDate) }))
  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please fill in the required trade details.', 'Missing Trade Info')
    },
    onSuccess: () => {
      rememberCommonLedgerDefaults({
        preferredCycleId: tradeForm.wipe_cycle_id,
        lastTradeUnitType: tradeForm.unit_type || DEFAULT_TRADE_UNIT_TYPE,
      })
      closeTradeDrawer()
    },
  }

  if (editingTradeId.value) {
    tradeForm.put(tradeUpdateHref(editingTradeId.value), options)
    return
  }

  tradeForm.post(tradeStoreHref(), options)
}

function submitInventory() {
  const originalDate = inventoryItems.value.find(item => item.id === editingInventoryItemId.value)?.acquired_at
  inventoryForm.transform(data => ({ ...data, acquired_at: ledgerDatePayload(data.acquired_at, originalDate) }))
  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please fill in the required inventory details.', 'Missing Inventory Info')
    },
    onSuccess: () => {
      rememberCommonLedgerDefaults({
        preferredCycleId: inventoryForm.wipe_cycle_id,
        lastInventorySourceType: inventoryForm.source_type,
      })
      closeInventoryDrawer()
    },
  }

  if (editingInventoryItemId.value) {
    inventoryForm.put(inventoryUpdateHref(editingInventoryItemId.value), options)
    return
  }

  inventoryForm.post(inventoryStoreHref(), options)
}

function submitShip() {
  const originalDate = ships.value.find(ship => ship.id === editingShipId.value)?.acquired_at
  shipForm.transform(data => ({ ...data, acquired_at: ledgerDatePayload(data.acquired_at, originalDate) }))
  const options = {
    preserveScroll: true,
    onError: (errors) => {
      showLedgerFormError(errors, 'Please fill in the required ship details.', 'Missing Ship Info')
    },
    onSuccess: () => {
      rememberCommonLedgerDefaults({
        preferredCycleId: shipForm.wipe_cycle_id,
        lastShipAcquisitionSource: shipForm.acquisition_source,
        shipAcquisitionSourceHistory: rememberHistoryEntry(shipAcquisitionSourceSuggestions.value, shipForm.acquisition_source),
      })
      closeShipDrawer()
    },
  }

  if (editingShipId.value) {
    shipForm.put(shipUpdateHref(editingShipId.value), options)
    return
  }

  shipForm.post(shipStoreHref(), options)
}

function deleteLedgerRecord(href, message, onSuccess) {
  pendingConfirmation.value = {
    title: 'Delete Record',
    message,
    confirmLabel: 'Delete',
    variant: 'danger',
    action: ({ close, finish }) => {
      router.delete(href, {
        preserveScroll: true,
        onSuccess: () => {
          onSuccess?.()
          close()
        },
        onFinish: () => {
          finish()
        },
      })
    },
  }

  confirmDialog.value?.show()
}

function handleConfirmDialogConfirm(controls) {
  pendingConfirmation.value?.action?.(controls)
}

function normalizeReportRows(rows, options = {}) {
  const {
    limit = 6,
    aggregateRemainder = false,
  } = options

  const cleanedRows = (rows ?? [])
    .map((row) => ({
      label: String(row?.label ?? 'Unknown'),
      value: Number(row?.value ?? 0),
    }))
    .filter((row) => row.label && Number.isFinite(row.value) && row.value !== 0)

  if (!cleanedRows.length) {
    return []
  }

  const trimmedRows = limit > 0 ? cleanedRows.slice(0, limit) : [...cleanedRows]
  const remainderRows = limit > 0 ? cleanedRows.slice(limit) : []

  if (aggregateRemainder && remainderRows.length) {
    trimmedRows.push({
      label: 'Other',
      value: remainderRows.reduce((total, row) => total + row.value, 0),
    })
  }

  const total = trimmedRows.reduce((sum, row) => sum + Math.abs(row.value), 0)

  return trimmedRows.map((row, index) => {
    const palette = reportPalette[index % reportPalette.length]

    return {
      ...row,
      color: palette.solid,
      softColor: palette.soft,
      share: total > 0 ? Math.abs(row.value) / total : 0,
    }
  })
}

function sumReportValues(rows) {
  return (rows ?? []).reduce((sum, row) => sum + Number(row?.value ?? 0), 0)
}

function topReportLabel(rows, fallback) {
  return rows?.[0]?.label ?? fallback
}

function formatMoney(value) {
  const amount = Number(value ?? 0)
  return `${amount.toLocaleString('en-US', { minimumFractionDigits: 0, maximumFractionDigits: 0 })} aUEC`
}

function matchesLedgerSearch(search, fields) {
  const query = search.trim().toLowerCase()
  return !query || fields.some(value => String(value ?? '').toLowerCase().includes(query))
}

function moneyTone(value) {
  return value > 0 ? 'hz-ledger-value-positive' : value < 0 ? 'hz-ledger-value-negative' : 'text-horizon-white'
}

function transactionDisplayAmount(transaction) {
  const amount = Number(transaction.amount ?? 0)
  return transaction.type === 'expense' ? -Math.abs(amount) : amount
}

function formatCompactMoney(value) {
  const amount = Number(value ?? 0)

  return new Intl.NumberFormat('en-US', {
    notation: 'compact',
    maximumFractionDigits: amount >= 100000 ? 1 : 0,
  }).format(amount)
}

function formatSignedMoney(value) {
  const amount = Number(value ?? 0)

  if (amount > 0) {
    return `+${formatMoney(amount)}`
  }

  if (amount < 0) {
    return `-${formatMoney(Math.abs(amount))}`
  }

  return formatMoney(0)
}

function formatCount(value) {
  return Number(value ?? 0).toLocaleString('en-US')
}

function formatLedgerQuantity(value) {
  const quantity = Number(value ?? 0)
  return quantity.toLocaleString('en-US', { minimumFractionDigits: 0, maximumFractionDigits: 0 })
}

function buildDonutStyle(rows) {
  if (!rows?.length) {
    return {
      background: 'conic-gradient(rgba(148, 163, 184, 0.14) 0deg 360deg)',
    }
  }

  let currentAngle = 0

  const slices = rows.map((row) => {
    const start = currentAngle
    const size = row.share * 360
    const end = start + size
    currentAngle = end

    return `${row.color} ${start}deg ${end}deg`
  })

  return {
    background: `conic-gradient(${slices.join(', ')})`,
  }
}

function buildBarWidth(share) {
  return `${Math.max(0, Math.min(Number(share ?? 0) * 100, 100))}%`
}

function formatDate(value) {
  if (!value) return 'Not set'

  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return String(value)

  return date.toLocaleString()
}

function formatLedgerStatus(value) {
  if (!value) return 'Unknown'

  if (value === 'archived_by_wipe') {
    return 'Archived by cycle'
  }

  return String(value)
    .replaceAll('_', ' ')
    .replace(/\b\w/g, character => character.toUpperCase())
}

function comparisonDeltaClass(value) {
  const amount = Number(value ?? 0)

  if (amount > 0) {
    return 'text-emerald-100'
  }

  if (amount < 0) {
    return 'text-rose-100'
  }

  return 'text-text-secondary'
}

function comparisonDeltaLabel(value) {
  const amount = Number(value ?? 0)

  if (amount > 0) {
    return 'Ahead of last cycle'
  }

  if (amount < 0) {
    return 'Behind last cycle'
  }

  return 'Flat against last cycle'
}

function formatCycleRange(cycle) {
  if (!cycle) {
    return 'Cycle timing not set'
  }

  const started = cycle.started_at ? formatDate(cycle.started_at) : 'Unknown start'
  const ended = cycle.ended_at ? formatDate(cycle.ended_at) : 'Still live'

  return `${started} to ${ended}`
}

function tabClass(key) {
  return activeTab.value === key
    ? 'hz-ledger-tab-active'
    : 'hz-ledger-tab-inactive'
}

function openTransferHelpDialog() {
  transferHelpDialogOpen.value = true
}

function closeTransferHelpDialog() {
  transferHelpDialogOpen.value = false
}
</script>

<template>
  <HorizonContainer class="py-8 md:py-10">
    <HorizonConfirmDialog
      ref="confirmDialog"
      :title="pendingConfirmation?.title ?? 'Confirm Action'"
      :message="pendingConfirmation?.message ?? ''"
      :confirm-label="pendingConfirmation?.confirmLabel ?? 'Confirm'"
      :variant="pendingConfirmation?.variant ?? 'danger'"
      @confirm="handleConfirmDialogConfirm"
    />
    <HorizonModal
      v-if="transferHelpDialogOpen"
      close-label="Close transfer help"
      max-width-class="max-w-lg"
      @close="closeTransferHelpDialog"
    >
      <template #header>
        <h2 class="text-xl font-black text-horizon-white">How Transfers Work</h2>
      </template>
      <div class="space-y-3 text-sm text-text-secondary">
        <p v-for="note in transferHelpNotes" :key="note">{{ note }}</p>
      </div>
    </HorizonModal>

    <div class="hz-ledger-page mx-auto max-w-7xl space-y-4">
      <section class="hz-surface-welcome relative rounded-md border border-white/[0.075] p-4 md:p-5">
        <div class="pointer-events-none absolute inset-0 opacity-40">
          <div class="absolute left-8 top-0 h-px w-48 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
          <div class="absolute bottom-0 right-10 h-px w-64 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
        </div>

        <div class="relative flex flex-wrap items-center justify-between gap-4">
          <div class="flex min-w-0 items-center gap-3">
              <div class="flex size-11 shrink-0 items-center justify-center overflow-hidden rounded-md border border-white/10 bg-white/[0.042] md:size-14">
                <img
                  v-if="isSquadronLedger && squadronEmblemSrc"
                  :src="squadronEmblemSrc"
                  :alt="squadronEmblemAlt"
                  class="h-full w-full object-cover"
                />
                <img
                  v-else-if="isOrganizationLedger"
                  :src="organizationTreasuryLogoSrc"
                  alt="Horizon Treasury symbol"
                  class="size-9 object-contain md:size-11"
                />
                <img
                  v-else-if="currentUserAvatar"
                  :src="currentUserAvatar"
                  alt=""
                  class="h-full w-full object-cover"
                />
                <span v-else class="text-xl font-black uppercase text-horizon-white md:text-2xl">
                  {{ String(currentUserDisplayName).slice(0, 1) }}
                </span>
              </div>

              <div class="min-w-0">
                <h1 class="hz-page-title break-words">{{ ledgerTitle }}</h1>
                <a
                v-if="isSquadronLedger && squadron"
                :href="squadron.slug ? route('squadrons.show', { squadron: squadron.slug }) : `/portal/squadrons/${squadron.id}`"
                class="mt-1 inline-block rounded-md text-xs font-semibold text-text-secondary hover:text-horizon-white"
                >Back to Squadron</a>
              </div>
          </div>

          <div class="flex flex-wrap gap-2">
            <HorizonBadge :variant="isHistoryView ? 'warning' : 'info'">{{ cycleViewName }}</HorizonBadge>
            <HorizonBadge v-if="!canEditLedger || isHistoryView" variant="muted">Read Only</HorizonBadge>
            <HorizonBadge v-if="loadedWipeFilter !== 'all' && (selectedWipe?.star_citizen_version || currentWipe?.star_citizen_version)" variant="muted">
              {{ selectedWipe?.star_citizen_version || currentWipe?.star_citizen_version }}
            </HorizonBadge>
          </div>
        </div>

        <p v-if="isHistoryView" class="relative mt-3 text-sm text-text-secondary">
          {{ wipeBanner ?? 'Viewing ledger history across all cycles.' }}
          <template v-if="canEditLedger"> Switch to the current cycle to make changes.</template>
        </p>
      </section>

      <section class="hz-ledger-tabbar relative z-30 rounded-md p-3 md:p-4">
        <div class="flex flex-wrap items-end justify-between gap-3">
          <nav aria-label="Ledger views" class="flex min-w-0 flex-wrap gap-1">
            <HorizonButton
              v-for="tab in tabs"
              :key="tab.key"
              type="button"
              variant="ghost"
              size="sm"
              :aria-pressed="activeTab === tab.key"
              class="inline-flex items-center gap-1.5"
              :class="tabClass(tab.key)"
              @click="activeTab = tab.key"
            >
              <span>{{ tab.label }}</span>
              <span
                v-if="tab.key === 'transfers' && transferTabBadge"
                class="grid h-5 min-w-5 place-items-center rounded-md bg-red-500 px-1.5 text-[10px] font-black leading-none text-white"
              >
                {{ transferTabBadge }}
              </span>
            </HorizonButton>
          </nav>

          <div class="w-full sm:w-60">
            <HorizonSelect
              v-model="wipeFilter"
              label="Cycle Filter"
              size="sm"
              :disabled="cycleLoading"
              :options="wipeFilterOptions"
            />
            <p v-if="cycleLoading" class="mt-1 text-xs text-text-muted" role="status">Loading cycle...</p>
          </div>
        </div>
      </section>

      <section class="hz-ledger-shell min-w-0 overflow-visible rounded-md p-3 sm:p-4">
        <div class="min-w-0 space-y-4">
      <Teleport to="body">
      <HorizonDrawer v-if="waitingEditor" close-label="Close ledger editor drawer" @close="waitingEditor?.()">
        <template #header>
          <h3 class="text-xl font-black text-horizon-white">Ledger Editor</h3>
        </template>
        <p v-if="editorReferencesLoading" class="text-sm text-text-secondary" role="status">
          Loading catalog and price suggestions...
        </p>
        <HorizonButton v-else type="button" @click="loadEditorReferences">
          Retry loading catalog
        </HorizonButton>
      </HorizonDrawer>
      </Teleport>

      <section v-if="activeTab === 'overview'" aria-label="Ledger Overview" class="grid gap-4 2xl:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)]">
        <section class="hz-ledger-panel rounded-md p-4 2xl:col-span-2">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 class="hz-title-lg">Funds at a Glance</h2>
            <span class="text-xs text-text-muted">{{ overviewScopeLabel }}</span>
          </div>
          <dl class="mt-3 grid gap-3 sm:grid-cols-2 min-[1180px]:grid-cols-4">
            <div class="hz-ledger-panel-soft min-w-0 rounded-md border-[color:var(--horizon-sunset-blue)]/30 p-3">
              <dt class="text-xs font-semibold text-text-secondary">Estimated Net Balance</dt>
              <dd class="mt-1 break-words text-xl font-black tabular-nums text-horizon-white">{{ formatMoney(ledger.overview?.cards?.estimated_balance) }}</dd>
            </div>
            <div class="hz-ledger-panel-soft min-w-0 rounded-md p-3">
              <dt class="text-xs font-semibold text-text-secondary">Income</dt>
              <dd class="hz-ledger-value-positive mt-1 break-words text-xl font-black tabular-nums">{{ formatMoney(ledger.overview?.cards?.income) }}</dd>
            </div>
            <div class="hz-ledger-panel-soft min-w-0 rounded-md p-3">
              <dt class="text-xs font-semibold text-text-secondary">Expenses</dt>
              <dd class="hz-ledger-value-negative mt-1 break-words text-xl font-black tabular-nums">{{ formatMoney(ledger.overview?.cards?.expenses) }}</dd>
            </div>
            <div class="hz-ledger-panel-soft min-w-0 rounded-md p-3">
              <dt class="text-xs font-semibold text-text-secondary">Trade Profit</dt>
              <dd class="mt-1 break-words text-xl font-black tabular-nums text-horizon-white">{{ formatMoney(ledger.overview?.cards?.trade_profit) }}</dd>
            </div>
          </dl>
          <div v-if="canEditCurrentView || pendingTransferCount" class="mt-3 flex flex-wrap items-center gap-2">
            <HorizonButton v-if="canEditCurrentView" size="sm" type="button" @click="activeTab = 'transactions'; openTransactionDrawer()">New Transaction</HorizonButton>
            <HorizonButton v-if="pendingTransferCount" size="sm" variant="ghost" type="button" @click="activeTab = 'transfers'">
              {{ pendingTransferCount }} Pending Transfer<span v-if="pendingTransferCount !== 1">s</span>
            </HorizonButton>
          </div>
        </section>

        <div class="flex min-w-0 flex-col gap-4">
          <section class="hz-ledger-panel min-w-0 rounded-md p-4">
            <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
              <h2 class="hz-title-lg">Tracked Assets</h2>
              <div class="flex flex-wrap gap-1">
                <HorizonButton size="xs" variant="ghost" type="button" @click="activeTab = 'inventory'">View Inventory</HorizonButton>
                <HorizonButton size="xs" variant="ghost" type="button" @click="activeTab = 'ships'">View Ships</HorizonButton>
              </div>
            </div>
            <div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
            <div class="hz-ledger-panel rounded-md p-4">
              <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Inventory Value</div>
              <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.inventory_value) }}</div>
              <div v-if="ledger.overview?.cards?.inventory_estimate_count" class="mt-1 text-xs text-text-secondary">
                {{ formatCount(ledger.overview?.cards?.inventory_estimate_count) }} UEX estimate<span v-if="ledger.overview?.cards?.inventory_estimate_count !== 1">s</span>
              </div>
            </div>

            <div class="hz-ledger-panel rounded-md p-4">
              <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Ships Owned</div>
              <div class="mt-2 text-xl font-black text-horizon-white">{{ ledger.overview?.cards?.ships_owned ?? 0 }}</div>
              <div v-if="ledger.overview?.cards?.ship_estimate_count" class="mt-1 text-xs text-text-secondary">
                {{ formatCount(ledger.overview?.cards?.ship_estimate_count) }} UEX price match<span v-if="ledger.overview?.cards?.ship_estimate_count !== 1">es</span>
              </div>
            </div>

            <div class="hz-ledger-panel rounded-md p-4">
              <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Top Commodity</div>
              <div class="mt-2 text-xl font-black text-horizon-white">
                {{ ledger.overview?.topCommodityTrades?.[0]?.label ?? 'No trade runs yet' }}
              </div>
              <div v-if="ledger.overview?.topCommodityTrades?.[0]" class="mt-1 text-xs text-text-secondary">
                Profit {{ formatMoney(ledger.overview?.topCommodityTrades?.[0]?.value) }}
              </div>
            </div>
            </div>
          </section>

          <section class="hz-ledger-panel min-w-0 rounded-md p-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <h2 class="hz-title-lg">Recent Transactions</h2>
              <HorizonButton size="xs" variant="ghost" type="button" @click="activeTab = 'transactions'">View Transactions</HorizonButton>
            </div>
            <p v-if="!ledger.overview?.recentTransactions?.length" class="mt-3 text-sm text-text-secondary">No transactions in this cycle view.</p>
            <div v-else class="mt-2 divide-y divide-white/[0.08]">
              <article
                v-for="transaction in ledger.overview?.recentTransactions ?? []"
                :key="`overview-transaction-${transaction.id}`"
                class="py-2.5"
              >
                <div class="flex flex-wrap items-center justify-between gap-3">
                  <div>
                    <div class="text-sm font-black text-horizon-white">{{ transaction.description }}</div>
                    <div class="mt-1 text-xs uppercase tracking-[0.14em] text-text-muted">
                      {{ transaction.type }}<span v-if="transaction.source_type"> • {{ transaction.source_type }}</span>
                    </div>
                    <div v-if="transaction.is_operation_settlement || transaction.operation_title" class="mt-2 flex flex-wrap items-center gap-2">
                      <span
                        v-if="transaction.is_operation_settlement"
                        class="rounded-md border border-emerald-300/20 bg-emerald-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-emerald-100"
                      >
                        Operation
                      </span>
                      <span
                        v-if="transaction.operation_title"
                        class="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary"
                      >
                        {{ transaction.operation_title }}
                      </span>
                    </div>
                    <div v-if="transaction.notes" class="mt-3 whitespace-pre-line text-sm text-text-secondary">
                      {{ transaction.notes }}
                    </div>
                  </div>

                  <div class="text-right">
                    <div class="text-sm font-black text-horizon-white">{{ formatMoney(transaction.amount) }}</div>
                    <div class="mt-1 text-xs text-text-muted">{{ formatDate(transaction.transaction_date) }}</div>
                  </div>
                </div>
              </article>
            </div>
          </section>

          <div class="grid min-w-0 gap-4 xl:grid-cols-2">
            <div class="hz-ledger-panel rounded-md p-5">
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Recent Activity</div>
              <p v-if="!ledger.overview?.recentActivity?.length" class="mt-3 text-sm text-text-secondary">No recent activity.</p>
              <div v-else class="mt-4 space-y-3">
                <div
                  v-for="activity in ledger.overview?.recentActivity ?? []"
                  :key="activity.id"
                  class="hz-ledger-panel-soft rounded-md px-4 py-3"
                >
                  <div class="text-sm font-black text-horizon-white">
                    {{ activity.title }}
                  </div>
                  <div v-if="activity.detail" class="mt-1 text-xs tracking-[0.04em] text-text-secondary">
                    {{ activity.detail }}
                  </div>
                  <div class="mt-1 text-xs text-text-muted">
                    {{ formatDate(activity.created_at) }}
                  </div>
                </div>
              </div>
            </div>

            <div class="hz-ledger-panel rounded-md p-5">
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Recent Trades</div>
              <p v-if="!ledger.overview?.recentTrades?.length" class="mt-3 text-sm text-text-secondary">No trades in this cycle view.</p>
              <div v-else class="mt-4 space-y-3">
                <div
                  v-for="trade in ledger.overview?.recentTrades ?? []"
                  :key="trade.id"
                  class="hz-ledger-panel-soft rounded-md px-4 py-3"
                >
                  <div class="text-sm font-black text-horizon-white">{{ trade.commodity || 'Unknown commodity' }}</div>
                  <div class="mt-1 text-xs uppercase tracking-[0.14em] text-text-muted">
                    {{ formatLedgerQuantity(trade.quantity) }} {{ trade.unit_type }} • Profit {{ formatMoney(trade.profit) }}
                  </div>
                  <div v-if="trade.notes" class="mt-3 whitespace-pre-line text-sm text-text-secondary">
                    {{ trade.notes }}
                  </div>
                </div>
              </div>
            </div>
          </div>
          <HorizonDisclosure class="hz-ledger-panel rounded-md p-2">
            <template #label>Detailed Breakdown</template>
            <div class="grid gap-3 p-2 sm:grid-cols-2 xl:grid-cols-3">
              <div class="hz-ledger-panel-soft rounded-md p-4">
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Realized Profit</div>
                <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.net_profit) }}</div>
              </div>

              <div class="hz-ledger-panel-soft rounded-md p-4">
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Trade Spend</div>
                <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.trade_spend) }}</div>
              </div>

              <div class="hz-ledger-panel-soft rounded-md p-4">
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Commodity Value</div>
                <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.commodity_inventory_value) }}</div>
              </div>

              <div class="hz-ledger-panel-soft rounded-md p-4">
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Gear And Components</div>
                <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.gear_inventory_value) }}</div>
              </div>

              <div class="hz-ledger-panel-soft rounded-md p-4">
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">Fleet Value</div>
                <div class="mt-2 text-xl font-black text-horizon-white">{{ formatMoney(ledger.overview?.cards?.fleet_value) }}</div>
              </div>
            </div>
          </HorizonDisclosure>

          <HorizonDisclosure
            v-if="cycleComparison"
            class="hz-ledger-panel rounded-md p-2"
          >
            <template #label>Cycle Comparison</template>
            <div class="flex flex-col gap-2 p-2 sm:flex-row sm:items-end sm:justify-between">
              <div>
                <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Cycle Comparison</div>
                <div class="mt-1 text-lg font-black text-horizon-white">
                  {{ cycleComparison.focus.name }} vs {{ cycleComparison.baseline.name }}
                </div>
                <div class="mt-1 text-sm text-text-secondary">
                  See how this cycle is stacking up against the one right before it.
                </div>
              </div>

              <div class="text-xs text-text-muted">
                {{ formatCycleRange(cycleComparison.focus) }}
              </div>
            </div>

            <div class="grid gap-3 p-2 sm:grid-cols-2">
              <div
                v-for="metric in cycleComparison.metrics ?? []"
                :key="metric.key"
                class="hz-ledger-panel-soft rounded-md p-4"
              >
                <div class="text-xs font-bold uppercase tracking-[0.16em] text-text-muted">{{ metric.label }}</div>
                <div class="mt-2 text-lg font-black text-horizon-white">{{ formatMoney(metric.focus_value) }}</div>
                <div class="mt-1 text-xs text-text-secondary">
                  Last cycle: {{ formatMoney(metric.baseline_value) }}
                </div>
                <div class="mt-3 text-sm font-black" :class="comparisonDeltaClass(metric.delta)">
                  {{ formatSignedMoney(metric.delta) }}
                </div>
                <div class="mt-1 text-[11px] uppercase tracking-[0.14em]" :class="comparisonDeltaClass(metric.delta)">
                  {{ comparisonDeltaLabel(metric.delta) }}
                </div>
              </div>
            </div>
          </HorizonDisclosure>


        </div>

        <aside class="min-w-0 space-y-4">
          <HorizonDisclosure v-if="cycleSummaries.length" class="hz-ledger-panel rounded-md p-2">
            <template #label>Cycle Snapshots</template>
            <div class="p-2">
            <div class="flex items-center justify-between gap-3">
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Cycle Snapshots</div>
              <div class="text-[11px] uppercase tracking-[0.14em] text-text-muted">
                {{ formatCount(cycleSummaries.length) }} total
              </div>
            </div>

            <div class="mt-4 space-y-3">
              <div
                v-for="cycle in cycleSummaries"
                :key="`overview-cycle-${cycle.id}`"
                class="rounded-md border px-4 py-3"
                :class="cycle.is_current
                  ? 'hz-ledger-panel-soft border-emerald-300/25 bg-emerald-300/8'
                  : 'hz-ledger-panel-soft'"
              >
                <div class="flex items-start justify-between gap-3">
                  <div>
                    <div class="text-sm font-black text-horizon-white">{{ cycle.name }}</div>
                    <div class="mt-1 text-[11px] uppercase tracking-[0.14em] text-text-muted">
                      {{ cycle.star_citizen_version || 'Version pending' }} • {{ cycle.wipe_type }}
                    </div>
                  </div>

                  <span
                    class="rounded-md border px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em]"
                    :class="cycle.is_current
                      ? 'border-emerald-300/25 bg-emerald-300/10 text-emerald-100'
                      : 'hz-ledger-panel-soft text-text-secondary'"
                  >
                    {{ cycle.is_current ? 'Current' : 'Archived' }}
                  </span>
                </div>

                <div class="mt-2 text-xs text-text-secondary">
                  {{ formatCycleRange(cycle) }}
                </div>

                <div class="mt-3 grid grid-cols-2 gap-3 text-xs">
                  <div>
                    <div class="uppercase tracking-[0.14em] text-text-muted">Net</div>
                    <div class="mt-1 font-black text-horizon-white">{{ formatMoney(cycle.cards?.net_profit) }}</div>
                  </div>
                  <div>
                    <div class="uppercase tracking-[0.14em] text-text-muted">Trade Profit</div>
                    <div class="mt-1 font-black text-horizon-white">{{ formatMoney(cycle.cards?.trade_profit) }}</div>
                  </div>
                  <div>
                    <div class="uppercase tracking-[0.14em] text-text-muted">Inventory</div>
                    <div class="mt-1 font-black text-horizon-white">{{ formatMoney(cycle.cards?.inventory_value) }}</div>
                  </div>
                  <div>
                    <div class="uppercase tracking-[0.14em] text-text-muted">Fleet</div>
                    <div class="mt-1 font-black text-horizon-white">{{ formatMoney(cycle.cards?.fleet_value) }}</div>
                  </div>
                </div>

                <div class="mt-3 flex flex-wrap gap-2 text-[11px] uppercase tracking-[0.14em] text-text-muted">
                  <span>{{ formatCount(cycle.cards?.transaction_count) }} entries</span>
                  <span>{{ formatCount(cycle.cards?.trade_count) }} trades</span>
                  <span>{{ formatCount(cycle.cards?.inventory_count) }} items</span>
                  <span>{{ formatCount(cycle.cards?.ship_count) }} ships</span>
                </div>
              </div>
            </div>
            </div>
          </HorizonDisclosure>

          <div v-if="ledger.overview?.topCommodityTrades?.length" class="hz-ledger-panel rounded-md p-4">
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Top Commodities This View</div>
            <div class="mt-4 space-y-3">
              <div
                v-for="row in ledger.overview?.topCommodityTrades ?? []"
                :key="`overview-top-commodity-${row.label}`"
                class="hz-ledger-panel-soft rounded-md px-4 py-3"
              >
                <div class="flex items-center justify-between gap-3">
                  <div class="text-sm font-black text-horizon-white">{{ row.label }}</div>
                  <div class="text-sm font-black text-horizon-white">{{ formatMoney(row.value) }}</div>
                </div>
              </div>
            </div>
          </div>
        </aside>
      </section>

      <section v-else-if="activeTab === 'transactions'" class="space-y-4">
        <Teleport to="body">
        <HorizonDrawer v-if="canEditCurrentView && transactionDrawerOpen" close-label="Close transaction editor drawer" @close="closeTransactionDrawer">
          <template #header>
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">{{ transactionModeLabel }}</div>
            <h3 class="mt-1 text-xl font-black text-horizon-white">Income, Expense, Or Adjustment</h3>
            <p class="mt-2 text-sm text-text-secondary">
              {{ editingTransactionId ? 'Update this ledger entry and keep the original cycle context intact.' : 'Log payouts, refuel bills, repairs, or manual balance adjustments.' }}
            </p>
          </template>

          <form class="space-y-4" @submit.prevent="submitTransaction">
            <HorizonSelect
              v-model="transactionForm.wipe_cycle_id"
              :options="formCycleOptions"
              label="Cycle"
              placeholder="Select cycle"
            />

            <HorizonInput
              v-model="transactionForm.type"
              type="select"
              :options="transactionTypeOptions"
            />

            <HorizonInput v-model="transactionForm.amount" type="number" step="1" class="hz-input" placeholder="Amount" />
            <HorizonInput
              v-model="transactionForm.source_type"
              type="text"
              aria-label="Source type"
              placeholder="Source type, like mining or refuel"
            />
            <HorizonSelect
              v-if="transactionSourceSuggestions.length"
              :options="transactionSourceSuggestions.map(source => ({ value: source, label: source }))"
              :model-value="transactionForm.source_type"
              aria-label="Recent source types"
              placeholder="Choose a recent source"
              @update:model-value="transactionForm.source_type = $event"
            />
            <HorizonInput v-model="transactionForm.description" type="text" class="hz-input" placeholder="Description" />
            <HorizonDateTimePicker
              v-model="transactionForm.transaction_date"
              label="Transaction date"
              clearable
              show-now
            />

            <HorizonInput
              v-model="transactionForm.related_uex_type"
              type="select"
              :options="transactionRelatedTypeOptions"
            />

            <div v-if="missingEditorReferences.length" class="text-sm text-text-secondary">
              <p v-if="editorReferencesLoading" role="status">Loading related references...</p>
              <HorizonButton v-else type="button" @click="loadEditorReferences">Retry loading related references</HorizonButton>
            </div>
            <HorizonSelect
              v-else-if="transactionForm.related_uex_type"
              v-model="transactionForm.related_uex_id"
              :options="transactionRelatedSelectOptions"
              label="Related Reference"
              placeholder="Select related reference"
              searchable
              search-placeholder="Search related references"
            />

            <HorizonInput v-model="transactionForm.notes" type="textarea" class="hz-input min-h-28 resize-y" placeholder="Notes" />

            <div class="flex flex-wrap justify-end gap-2">
              <HorizonButton
                v-if="editingTransactionId"
                type="button"
                variant="secondary"
                :disabled="transactionForm.processing"
                @click="closeTransactionDrawer"
              >
                Cancel Edit
              </HorizonButton>

              <HorizonButton type="submit" :disabled="transactionForm.processing">
                {{ editingTransactionId ? 'Update Transaction' : 'Save Transaction' }}
              </HorizonButton>
            </div>
          </form>
        </HorizonDrawer>
        </Teleport>

        <aside v-if="!canEditCurrentView" class="hz-ledger-panel rounded-md p-4 sm:p-5">
          <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Read Only</div>
          <h3 class="mt-1 text-xl font-black text-horizon-white">{{ readOnlySectionContent('Transaction', 'transactions').heading }}</h3>
          <p class="mt-2 text-sm text-text-secondary">
            {{ readOnlySectionContent('Transaction', 'transactions').body }}
          </p>
        </aside>

        <div class="hz-ledger-panel overflow-visible rounded-md p-4 sm:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 ref="ledgerListHeading" tabindex="-1" class="hz-title-lg scroll-mt-20">Transaction Log</h2>
            </div>
            <HorizonButton v-if="canEditCurrentView" type="button" size="sm" @click="openTransactionDrawer">
              New Transaction
            </HorizonButton>
          </div>
          <div class="mt-3 grid items-end gap-2 md:grid-cols-[minmax(0,1fr)_auto]">
            <HorizonInput v-model="transactionSearch" type="search" aria-label="Search transactions" placeholder="Search transactions or operations" />
            <div class="flex flex-wrap items-center gap-2">
              <HorizonSelect v-model="transactionTypeFilter" :options="[{ label: 'All Types', value: '' }, ...transactionTypeOptions]" aria-label="Transaction type filter" size="sm" class="min-w-28" />
              <div class="flex flex-wrap gap-1">
                <HorizonButton
                  v-for="option in operationEntryFilterOptions"
                  :key="`transaction-filter-${option.value}`"
                  type="button"
                  size="xs"
                  :variant="transactionEntryFilter === option.value ? 'primary' : 'ghost'"
                  :aria-pressed="transactionEntryFilter === option.value"
                  @click="transactionEntryFilter = option.value"
                >
                  {{ option.label }}
                </HorizonButton>
              </div>
            </div>
          </div>
          <p class="mt-2 text-xs text-text-secondary" role="status">{{ transactionResultsLabel }}</p>
          <div v-if="filteredTransactions.length" class="mt-3 divide-y divide-white/[0.08] border-t border-white/[0.08]">
            <article
              v-for="transaction in paginatedLedgerRecords('transactions')"
              :key="transaction.id"
              class="grid gap-2 py-3 sm:grid-cols-[minmax(0,1fr)_auto]"
              :class="{ 'bg-white/[0.035]': editingTransactionId === transaction.id }"
            >
                <div class="min-w-0">
                  <h3 class="break-words text-sm font-bold text-horizon-white">{{ transaction.description }}</h3>
                  <div class="mt-1 text-xs uppercase tracking-[0.14em] text-text-muted">
                    {{ transaction.type }}<span v-if="transaction.source_type"> • {{ transaction.source_type }}</span>
                  </div>
                  <div v-if="transaction.is_operation_settlement || transaction.operation_title" class="mt-2 flex flex-wrap items-center gap-2">
                    <span
                      v-if="transaction.is_operation_settlement"
                      class="rounded-md border border-emerald-300/20 bg-emerald-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-emerald-100"
                    >
                      Operation
                    </span>
                    <span
                      v-if="transaction.operation_title"
                      class="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary"
                    >
                      {{ transaction.operation_title }}
                    </span>
                  </div>
                  <div v-if="transaction.related_reference" class="mt-2 text-sm text-text-secondary">
                    <span v-if="transaction.related_reference">{{ transaction.related_reference }}</span>
                  </div>
                  <div v-if="transaction.notes" class="mt-1 whitespace-pre-line break-words text-xs text-text-secondary">
                    {{ transaction.notes }}
                  </div>
                </div>

                <div class="sm:text-right">
                  <div class="text-base font-black tabular-nums" :class="moneyTone(transactionDisplayAmount(transaction))">{{ formatSignedMoney(transactionDisplayAmount(transaction)) }}</div>
                  <div class="mt-1 text-xs text-text-muted">{{ formatDate(transaction.transaction_date) }}</div>
                </div>
              <div v-if="canEditCurrentView" class="flex flex-wrap gap-1 sm:col-span-2 sm:justify-end">
                <HorizonButton v-if="!transaction.is_transfer" type="button" size="sm" variant="ghost" @click="startTransactionEdit(transaction)">
                  Edit
                </HorizonButton>
                <HorizonButton v-if="!transaction.is_transfer" type="button" size="sm" variant="ghost" @click="duplicateTransaction(transaction)">
                  Duplicate
                </HorizonButton>
                <div
                  v-if="transaction.is_transfer"
                  class="rounded-md border border-amber-300/20 bg-amber-300/10 px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-amber-100"
                >
                  Locked transfer record
                </div>
                <HorizonButton
                  v-if="!transaction.is_transfer"
                  type="button"
                  size="sm"
                  variant="ghostDanger"
                  @click="deleteLedgerRecord(transactionDestroyHref(transaction.id), 'Delete this transaction?', resetTransactionForm)"
                >
                  Delete
                </HorizonButton>
              </div>
            </article>
          </div>

        </div>
      </section>

      <section v-else-if="activeTab === 'transfers'" class="space-y-4">
        <header class="hz-ledger-panel flex flex-wrap items-center justify-between gap-3 rounded-md p-4">
          <div>
            <h2 class="hz-title-lg">Transfers</h2>
            <p class="mt-1 text-sm text-text-secondary">
              {{ pendingTransferCount ? `${pendingTransferCount} pending · ${transferApprovalCount} ready for your review` : 'No pending transfers.' }}
            </p>
          </div>
          <div class="flex flex-wrap gap-2">
            <HorizonButton v-if="canTransferFunds" type="button" size="sm" @click="openFundTransferDrawer">New Fund Transfer</HorizonButton>
            <HorizonButton v-if="canTransferInventory" type="button" size="sm" :variant="canTransferFunds ? 'ghost' : 'primary'" @click="openInventoryTransferDrawer">New Inventory Move</HorizonButton>
            <HorizonButton type="button" size="sm" variant="ghost" aria-haspopup="dialog" @click="openTransferHelpDialog">How Transfers Work</HorizonButton>
          </div>
        </header>
        <div class="relative z-10 flex flex-col gap-4">
          <div v-if="pendingFundTransfers.length" class="hz-ledger-panel rounded-md p-4 sm:p-5">
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Pending Fund Requests</div>
            <div class="mt-4 space-y-3">
              <article
                v-for="transfer in pendingFundTransfers"
                :key="`pending-fund-${transfer.id}`"
                class="hz-ledger-panel-soft rounded-md p-4"
              >
                <div class="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                  <div>
                    <div class="text-base font-black text-horizon-white">
                      {{ transfer.direction === 'incoming' ? 'Incoming transfer request' : 'Outgoing transfer request' }}
                    </div>
                    <div class="mt-1 text-xs uppercase tracking-[0.14em] text-text-muted">
                      {{ transfer.from_label }} to {{ transfer.to_label }}
                    </div>
                    <div v-if="transfer.description" class="mt-2 text-sm text-text-secondary">
                      {{ transfer.description }}
                    </div>
                    <div v-if="transfer.notes" class="mt-3 whitespace-pre-line text-sm text-text-secondary">
                      {{ transfer.notes }}
                    </div>
                  </div>

                  <div class="text-right">
                    <div class="text-base font-black text-horizon-white">{{ formatMoney(transfer.amount) }}</div>
                    <div class="mt-1 text-xs text-text-muted">{{ formatDate(transfer.created_at) }}</div>
                  </div>
                </div>

                <div class="mt-4 flex flex-wrap items-center justify-between gap-2">
                  <div class="text-xs text-text-muted">
                    Requested by {{ transfer.requested_by_name }}
                  </div>

                  <div class="flex flex-wrap gap-2">
                    <span
                      v-if="!transfer.can_approve"
                      class="rounded-md border border-white/10 bg-white/[0.04] px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary"
                    >
                      Waiting on approval
                    </span>
                    <template v-else>
                      <HorizonButton type="button" size="sm" variant="success" @click="approveFundTransfer(transfer)">
                        Approve
                      </HorizonButton>
                      <HorizonButton type="button" size="sm" variant="danger" @click="rejectFundTransfer(transfer)">
                        Reject
                      </HorizonButton>
                    </template>
                  </div>
                </div>
              </article>
            </div>
          </div>

          <div v-if="pendingInventoryTransfers.length" class="hz-ledger-panel rounded-md p-4 sm:p-5">
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Pending Inventory Requests</div>
            <div class="mt-4 space-y-3">
              <article
                v-for="transfer in pendingInventoryTransfers"
                :key="`pending-inventory-${transfer.id}`"
                class="hz-ledger-panel-soft rounded-md p-4"
              >
                <div class="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
                  <div>
                    <div class="text-base font-black text-horizon-white">
                      {{ transfer.item_label || 'Inventory move' }}
                    </div>
                    <div class="mt-1 text-xs uppercase tracking-[0.14em] text-text-muted">
                      {{ transfer.from_label }} to {{ transfer.to_label }}
                    </div>
                    <div class="mt-2 text-sm text-text-secondary">
                      {{ formatLedgerQuantity(transfer.quantity) }} units pending
                    </div>
                    <div v-if="transfer.notes" class="mt-3 whitespace-pre-line text-sm text-text-secondary">
                      {{ transfer.notes }}
                    </div>
                  </div>

                  <div class="text-right">
                    <div class="text-base font-black text-horizon-white">{{ formatLedgerQuantity(transfer.quantity) }}</div>
                    <div class="mt-1 text-xs text-text-muted">{{ formatDate(transfer.created_at) }}</div>
                  </div>
                </div>

                <div class="mt-4 flex flex-wrap items-center justify-between gap-2">
                  <div class="text-xs text-text-muted">
                    Requested by {{ transfer.requested_by_name }}
                  </div>

                  <div class="flex flex-wrap gap-2">
                    <span
                      v-if="!transfer.can_approve"
                      class="rounded-md border border-white/10 bg-white/[0.04] px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary"
                    >
                      Waiting on approval
                    </span>
                    <template v-else>
                      <HorizonButton type="button" size="sm" variant="success" @click="approveInventoryTransfer(transfer)">
                        Approve
                      </HorizonButton>
                      <HorizonButton type="button" size="sm" variant="danger" @click="rejectInventoryTransfer(transfer)">
                        Reject
                      </HorizonButton>
                    </template>
                  </div>
                </div>
              </article>
            </div>
          </div>

          <div v-if="recentFundTransfers.length" class="order-3 hz-ledger-panel rounded-md p-4 sm:p-5">
            <button
              type="button"
              class="flex w-full items-start justify-between gap-4 text-left"
              :aria-expanded="isTransferPanelOpen('recent')"
              @click="toggleTransferPanel('recent')"
            >
              <div>
                <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Transfer History</div>
                <h3 class="mt-1 text-xl font-black text-horizon-white">Recent Fund Transfers</h3>
                <p class="mt-2 text-sm text-text-secondary">
                  Review the latest completed and reversed money moves without leaving the transfer tab.
                </p>
                <div class="mt-3 text-xs uppercase tracking-[0.14em] text-text-muted">
                  {{ recentFundTransferResultsLabel }}
                </div>
              </div>

              <div class="hz-ledger-panel-soft mt-1 rounded-md px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary">
                {{ isTransferPanelOpen('recent') ? 'Close' : 'Open' }}
              </div>
            </button>

            <div v-if="isTransferPanelOpen('recent')" class="mt-4 overflow-hidden rounded-md border border-white/10">
              <article
                v-for="transfer in paginatedRecentFundTransfers"
                :key="`recent-fund-${transfer.id}`"
                class="border-b border-white/10 px-4 py-3 last:border-b-0"
              >
                <div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <div class="truncate text-sm font-black text-horizon-white">
                        {{ transfer.description || 'Completed transfer' }}
                      </div>
                      <span class="rounded-md border border-white/10 bg-white/[0.04] px-2 py-0.5 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary">
                        {{ transfer.status === 'reversed' ? 'Reversed' : 'Completed' }}
                      </span>
                    </div>
                    <div class="mt-1 text-xs text-text-muted">
                      {{ transfer.from_label }} to {{ transfer.to_label }} • {{ formatDate(transfer.completed_at || transfer.created_at) }}
                    </div>
                    <div v-if="transfer.notes" class="mt-2 line-clamp-2 text-sm text-text-secondary">
                      {{ transfer.notes }}
                    </div>
                  </div>

                  <div class="flex flex-wrap items-center justify-between gap-3 lg:justify-end">
                    <div class="text-sm font-black text-horizon-white">{{ formatMoney(transfer.amount) }}</div>
                    <HorizonButton
                      v-if="transfer.can_reverse"
                      type="button"
                      size="sm"
                      variant="danger"
                      @click="reverseFundTransfer(transfer)"
                    >
                      Reverse
                    </HorizonButton>
                  </div>
                </div>
              </article>

              <div v-if="recentFundTransferPageCount > 1" class="flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-4 py-3">
                <div class="text-xs uppercase tracking-[0.14em] text-text-muted">
                  Page {{ fundTransferHistoryPage }} of {{ recentFundTransferPageCount }}
                </div>
                <div class="flex flex-wrap gap-2">
                  <HorizonButton
                    type="button"
                    size="sm"
                    variant="ghost"
                    :disabled="fundTransferHistoryPage === 1"
                    @click="fundTransferHistoryPage = Math.max(1, fundTransferHistoryPage - 1)"
                  >
                    Previous
                  </HorizonButton>
                  <HorizonButton
                    type="button"
                    size="sm"
                    variant="ghost"
                    :disabled="fundTransferHistoryPage === recentFundTransferPageCount"
                    @click="fundTransferHistoryPage = Math.min(recentFundTransferPageCount, fundTransferHistoryPage + 1)"
                  >
                    Next
                  </HorizonButton>
                </div>
              </div>
            </div>
          </div>

          <div v-if="recentInventoryTransfers.length" class="order-4 hz-ledger-panel rounded-md p-4 sm:p-5">
            <button
              type="button"
              class="flex w-full items-start justify-between gap-4 text-left"
              :aria-expanded="isTransferPanelOpen('recentInventory')"
              @click="toggleTransferPanel('recentInventory')"
            >
              <div>
                <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Transfer History</div>
                <h3 class="mt-1 text-xl font-black text-horizon-white">Recent Item Transfers</h3>
                <p class="mt-2 text-sm text-text-secondary">
                  Review the latest completed and reversed inventory moves without leaving the transfer tab.
                </p>
                <div class="mt-3 text-xs uppercase tracking-[0.14em] text-text-muted">
                  {{ recentInventoryTransferResultsLabel }}
                </div>
              </div>

              <div class="hz-ledger-panel-soft mt-1 rounded-md px-3 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary">
                {{ isTransferPanelOpen('recentInventory') ? 'Close' : 'Open' }}
              </div>
            </button>

            <div v-if="isTransferPanelOpen('recentInventory')" class="mt-4 overflow-hidden rounded-md border border-white/10">
              <article
                v-for="transfer in paginatedRecentInventoryTransfers"
                :key="`recent-inventory-${transfer.id}`"
                class="border-b border-white/10 px-4 py-3 last:border-b-0"
              >
                <div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <div class="truncate text-sm font-black text-horizon-white">
                        {{ transfer.item_label || transfer.description || 'Completed item transfer' }}
                      </div>
                      <span class="rounded-md border border-white/10 bg-white/[0.04] px-2 py-0.5 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary">
                        {{ transfer.status === 'reversed' ? 'Reversed' : 'Completed' }}
                      </span>
                    </div>
                    <div class="mt-1 text-xs text-text-muted">
                      {{ transfer.from_label }} to {{ transfer.to_label }} • {{ formatDate(transfer.completed_at || transfer.created_at) }}
                    </div>
                    <div v-if="transfer.notes" class="mt-2 line-clamp-2 text-sm text-text-secondary">
                      {{ transfer.notes }}
                    </div>
                  </div>

                  <div class="text-sm font-black text-horizon-white">
                    {{ formatLedgerQuantity(transfer.quantity) }}
                  </div>
                </div>
              </article>

              <div v-if="recentInventoryTransferPageCount > 1" class="flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-4 py-3">
                <div class="text-xs uppercase tracking-[0.14em] text-text-muted">
                  Page {{ inventoryTransferHistoryPage }} of {{ recentInventoryTransferPageCount }}
                </div>
                <div class="flex flex-wrap gap-2">
                  <HorizonButton
                    type="button"
                    size="sm"
                    variant="ghost"
                    :disabled="inventoryTransferHistoryPage === 1"
                    @click="inventoryTransferHistoryPage = Math.max(1, inventoryTransferHistoryPage - 1)"
                  >
                    Previous
                  </HorizonButton>
                  <HorizonButton
                    type="button"
                    size="sm"
                    variant="ghost"
                    :disabled="inventoryTransferHistoryPage === recentInventoryTransferPageCount"
                    @click="inventoryTransferHistoryPage = Math.min(recentInventoryTransferPageCount, inventoryTransferHistoryPage + 1)"
                  >
                    Next
                  </HorizonButton>
                </div>
              </div>
            </div>
          </div>

          <Teleport to="body">
          <HorizonDrawer v-if="canTransferFunds && fundTransferDrawerOpen" close-label="Close fund transfer drawer" @close="closeFundTransferDrawer">
            <template #header>
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Move Funds</div>
              <h3 class="mt-1 text-xl font-black text-horizon-white">Funds Transfer</h3>
              <p class="mt-2 text-sm text-text-secondary">
                Send funds out of {{ ledger.account?.name }} as an approval request. Horizon writes the matching in and out records after the destination approves it.
              </p>
            </template>

            <form class="space-y-4" @submit.prevent="submitTransfer">
              <HorizonSelect
                v-model="transferForm.wipe_cycle_id"
                :options="formCycleOptions"
                label="Cycle"
                placeholder="Select cycle"
              />

              <HorizonSelect
                v-model="selectedTransferTargetKey"
                :options="transferTargetOptions"
                label="Send To"
                placeholder="Choose destination ledger"
                searchable
                search-placeholder="Search people, squadrons, or treasury"
              />

              <div
                v-if="selectedTransferTarget?.description"
                class="hz-ledger-panel-soft rounded-md px-3 py-2 text-xs text-text-secondary"
              >
                {{ selectedTransferTarget.description }}
              </div>

              <HorizonInput v-model="transferForm.amount" type="number" step="1" min="1" class="hz-input" placeholder="Amount" />
              <HorizonInput v-model="transferForm.description" type="text" class="hz-input" placeholder="Reason for this transfer" />
              <HorizonDateTimePicker
                v-model="transferForm.transaction_date"
                label="Transfer date"
                clearable
                show-now
              />
              <HorizonInput v-model="transferForm.notes" type="textarea" class="hz-input min-h-24 resize-y" placeholder="Notes" />

              <div class="flex flex-wrap justify-end gap-2">
                <HorizonButton
                  type="button"
                  variant="secondary"
                  :disabled="transferForm.processing"
                  @click="resetTransferForm"
                >
                  Reset Transfer
                </HorizonButton>

                <HorizonButton type="submit" :disabled="transferForm.processing">
                  Send Funds
                </HorizonButton>
              </div>
            </form>
          </HorizonDrawer>

          <HorizonDrawer v-if="canTransferInventory && inventoryTransferDrawerOpen" close-label="Close inventory transfer drawer" @close="closeInventoryTransferDrawer">
            <template #header>
              <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Move Inventory</div>
              <h3 class="mt-1 text-xl font-black text-horizon-white">Inventory Transfer</h3>
              <p class="mt-2 text-sm text-text-secondary">
                Move tracked cargo, components, or gear into another ledger as an approval request while keeping the original cycle history attached to the item.
              </p>
            </template>

            <form class="space-y-4" @submit.prevent="submitInventoryTransfer">
              <HorizonSelect
                v-model="inventoryTransferForm.inventory_item_id"
                :options="transferInventoryItemOptions"
                label="Inventory Record"
                placeholder="Choose inventory to move"
                searchable
                search-placeholder="Search tracked inventory"
              />

              <HorizonSelect
                v-model="selectedInventoryTransferTargetKey"
                :options="transferTargetOptions"
                label="Send To"
                placeholder="Choose destination ledger"
                searchable
                search-placeholder="Search people, squadrons, or treasury"
              />

              <div
                v-if="selectedInventoryTransferTarget?.description"
                class="hz-ledger-panel-soft rounded-md px-3 py-2 text-xs text-text-secondary"
              >
                {{ selectedInventoryTransferTarget.description }}
              </div>

              <div class="grid gap-3 sm:grid-cols-2">
                <HorizonInput v-model="inventoryTransferForm.quantity" type="number" step="1" min="1" class="hz-input" placeholder="Quantity to move" />
                <div class="hz-ledger-panel-soft rounded-md px-3 py-3 text-sm text-text-secondary">
                  <div class="text-[10px] font-bold uppercase tracking-[0.16em] text-text-muted">Available</div>
                  <div class="mt-1 font-black text-horizon-white">
                    {{ selectedInventoryTransferItem ? `${formatLedgerQuantity(selectedInventoryTransferItem.quantity)} ${selectedInventoryTransferItem.unit_label}` : 'Choose an item' }}
                  </div>
                </div>
              </div>

              <HorizonInput v-model="inventoryTransferForm.notes" type="textarea" class="hz-input min-h-24 resize-y" placeholder="Notes" />

              <div class="flex flex-wrap justify-end gap-2">
                <HorizonButton
                  type="button"
                  variant="secondary"
                  :disabled="inventoryTransferForm.processing"
                  @click="resetInventoryTransferForm"
                >
                  Reset Inventory Move
                </HorizonButton>

                <HorizonButton type="submit" :disabled="inventoryTransferForm.processing">
                  Move Inventory
                </HorizonButton>
              </div>
            </form>
          </HorizonDrawer>
          </Teleport>

          <div v-if="!canTransferFunds && !canTransferInventory" class="order-2 hz-ledger-panel rounded-md p-4 sm:p-5">
            <h3 class="text-base font-bold text-horizon-white">{{ isHistoryView ? 'Archived Cycle View' : !canEditLedger ? 'Read-Only Access' : 'No Available Destinations' }}</h3>
            <p class="mt-2 text-sm text-text-secondary">
              {{ isHistoryView
                ? 'Transfers are locked while you are viewing archived cycle history. Switch back to the current cycle to move funds or inventory.'
                : !canEditLedger ? 'Only ledger managers can start transfers from this account.' : 'No eligible destinations are available for this ledger right now.' }}
            </p>
          </div>
        </div>

      </section>

      <section v-else-if="activeTab === 'trades'" class="space-y-4">
        <Teleport to="body">
        <HorizonDrawer v-if="canEditCurrentView && tradeDrawerOpen && !waitingEditor" close-label="Close trade editor drawer" @close="closeTradeDrawer">
          <template #header>
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">{{ tradeModeLabel }}</div>
            <h3 class="mt-1 text-xl font-black text-horizon-white">Commodity Run</h3>
            <p class="mt-2 text-sm text-text-secondary">
              {{ editingTradeId ? 'Adjust the route, prices, or ship assignment for this run.' : 'Record buy and sell legs so Horizon can keep your cargo profit clean.' }}
            </p>
          </template>

          <form class="space-y-4" @submit.prevent="submitTrade">
            <HorizonSelect
              v-model="tradeForm.wipe_cycle_id"
              :options="formCycleOptions"
              label="Cycle"
              placeholder="Select cycle"
            />

            <HorizonSelect
              v-model="tradeForm.commodity_uex_id"
              :options="commoditySelectOptions"
              label="Commodity"
              placeholder="Select commodity"
              searchable
              search-placeholder="Search commodities"
            />

            <div
              v-if="selectedTradePricing"
              class="hz-ledger-panel-soft rounded-md px-3 py-2 text-xs text-text-secondary"
            >
              <div v-if="selectedTradePricing.buy_price_per_unit !== null">
                Best known buy: {{ formatMoney(selectedTradePricing.buy_price_per_unit) }} per unit
                <span v-if="selectedTradePricing.buy_terminal_name"> at {{ selectedTradePricing.buy_terminal_name }}</span>
              </div>
              <div v-if="selectedTradePricing.sell_price_per_unit !== null" class="mt-1">
                Best known sell: {{ formatMoney(selectedTradePricing.sell_price_per_unit) }} per unit
                <span v-if="selectedTradePricing.sell_terminal_name"> at {{ selectedTradePricing.sell_terminal_name }}</span>
              </div>
            </div>

            <div
              v-if="tradeRouteAssist"
              class="rounded-md border border-emerald-300/15 bg-emerald-300/5 px-3 py-2 text-xs text-emerald-50"
            >
              <div v-if="tradeRouteAssist.marginPerUnit !== null">
                Rough margin: {{ formatMoney(tradeRouteAssist.marginPerUnit) }} per {{ tradeForm.unit_type || 'unit' }}
              </div>
              <div v-if="tradeRouteAssist.estimatedProfit !== null" class="mt-1">
                Estimated run profit: {{ formatMoney(tradeRouteAssist.estimatedProfit) }} for {{ tradeRouteAssist.quantity }} {{ tradeForm.unit_type || 'unit' }}
              </div>
              <div
                v-if="tradeRouteAssist.buyTerminalName || tradeRouteAssist.sellTerminalName"
                class="mt-1 text-text-secondary"
              >
                Buy
                <span class="text-horizon-white">{{ tradeRouteAssist.buyTerminalName || 'wherever you find the best price' }}</span>
                and sell
                <span class="text-horizon-white">{{ tradeRouteAssist.sellTerminalName || 'wherever you find the best price' }}</span>.
              </div>
            </div>

            <div class="grid gap-3 sm:grid-cols-2">
              <HorizonInput v-model="tradeForm.quantity" type="number" step="1" min="1" class="hz-input" placeholder="Quantity" />
              <HorizonInput v-model="tradeForm.unit_type" type="text" class="hz-input" placeholder="Unit type, like SCU" />
              <HorizonInput v-model="tradeForm.buy_price_per_unit" type="number" step="1" min="0" class="hz-input" placeholder="Buy price per unit" />
              <HorizonInput v-model="tradeForm.sell_price_per_unit" type="number" step="1" min="0" class="hz-input" placeholder="Sell price per unit" />
            </div>
            <HorizonInput v-model="tradeForm.cargo_capacity_used" type="number" step="1" min="0" class="hz-input" placeholder="Cargo capacity used, optional" />
            <HorizonDateTimePicker
              v-model="tradeForm.trade_date"
              label="Trade date"
              clearable
              show-now
            />

            <HorizonInput v-model="tradeForm.notes" type="textarea" class="hz-input min-h-28 resize-y" placeholder="Notes" />

            <div class="flex flex-wrap justify-end gap-2">
              <HorizonButton
                v-if="editingTradeId"
                type="button"
                variant="secondary"
                :disabled="tradeForm.processing"
                @click="closeTradeDrawer"
              >
                Cancel Edit
              </HorizonButton>

              <HorizonButton type="submit" :disabled="tradeForm.processing">
                {{ editingTradeId ? 'Update Trade' : 'Log Trade' }}
              </HorizonButton>
            </div>
          </form>
        </HorizonDrawer>
        </Teleport>

        <aside v-if="!canEditCurrentView" class="hz-ledger-panel rounded-md p-4 sm:p-5">
          <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Read Only</div>
          <h3 class="mt-1 text-xl font-black text-horizon-white">{{ readOnlySectionContent('Trade', 'trade runs').heading }}</h3>
          <p class="mt-2 text-sm text-text-secondary">
            {{ readOnlySectionContent('Trade', 'trade runs').body }}
          </p>
        </aside>

        <div class="hz-ledger-panel overflow-visible rounded-md p-4 sm:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 ref="ledgerListHeading" tabindex="-1" class="hz-title-lg scroll-mt-20">Trade Runs</h2>
            </div>
            <HorizonButton v-if="canEditCurrentView" type="button" size="sm" @click="openTradeDrawer">
              New Trade
            </HorizonButton>
          </div>
          <div class="mt-3 grid items-end gap-2 sm:grid-cols-[minmax(0,1fr)_11rem]">
            <HorizonInput v-model="tradeSearch" type="search" aria-label="Search trades" placeholder="Search commodities, terminals, or ships" />
            <HorizonSelect v-model="tradeResultFilter" :options="tradeResultOptions" aria-label="Trade result filter" size="sm" />
          </div>
          <p class="mt-2 text-xs text-text-secondary" role="status">{{ ledgerPageRange('trades', 'trade runs') }}</p>
          <div v-if="filteredTrades.length" class="mt-3 divide-y divide-white/[0.08] border-t border-white/[0.08]">
            <article
              v-for="trade in paginatedLedgerRecords('trades')"
              :key="trade.id"
              class="grid gap-2 py-3 sm:grid-cols-[minmax(0,1fr)_auto]"
              :class="{ 'bg-white/[0.035]': editingTradeId === trade.id }"
            >
              <div class="min-w-0">
                <h3 class="break-words text-sm font-bold text-horizon-white">{{ trade.commodity || 'Unknown commodity' }}</h3>
                <p v-if="trade.buy_terminal || trade.sell_terminal" class="mt-1 break-words text-xs text-text-secondary">
                  {{ trade.buy_terminal || 'Buy terminal not set' }} &rarr; {{ trade.sell_terminal || 'Sell terminal not set' }}
                </p>
                <p class="mt-1 text-xs text-text-muted">{{ formatLedgerQuantity(trade.quantity) }} {{ trade.unit_type }}<span v-if="trade.ship_asset"> &middot; {{ trade.ship_asset }}</span></p>
                <p v-if="trade.notes" class="mt-1 whitespace-pre-line break-words text-xs text-text-secondary">{{ trade.notes }}</p>
              </div>
              <div class="sm:text-right">
                <div class="text-base font-black tabular-nums" :class="moneyTone(trade.profit)">{{ formatSignedMoney(trade.profit) }}</div>
                <p class="mt-1 text-xs text-text-secondary">Cost {{ formatMoney(trade.total_cost) }} &middot; Revenue {{ formatMoney(trade.total_revenue) }}</p>
                <p class="mt-1 text-xs text-text-muted">{{ formatDate(trade.trade_date) }}</p>
              </div>

              <div v-if="canEditCurrentView" class="flex flex-wrap gap-1 sm:col-span-2 sm:justify-end">
                <HorizonButton type="button" size="sm" variant="ghost" @click="startTradeEdit(trade)">
                  Edit
                </HorizonButton>
                <HorizonButton type="button" size="sm" variant="ghost" @click="duplicateTrade(trade)">
                  Duplicate
                </HorizonButton>
                <HorizonButton
                  type="button"
                  size="sm"
                  variant="ghostDanger"
                  @click="deleteLedgerRecord(tradeDestroyHref(trade.id), 'Delete this trade run?', resetTradeForm)"
                >
                  Delete
                </HorizonButton>
              </div>
            </article>
          </div>
          <p v-else class="mt-4 rounded-md border border-dashed border-white/10 p-4 text-sm text-text-secondary">
            {{ trades.length ? 'No trade runs match these filters.' : 'No trade runs in this cycle view.' }}
          </p>
        </div>
      </section>

      <section v-else-if="activeTab === 'inventory'" class="space-y-4">
        <Teleport to="body">
        <HorizonDrawer v-if="canEditCurrentView && inventoryDrawerOpen && !waitingEditor" close-label="Close inventory editor drawer" @close="closeInventoryDrawer">
          <template #header>
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">{{ inventoryModeLabel }}</div>
            <h3 class="mt-1 text-xl font-black text-horizon-white">Tracked Items</h3>
            <p class="mt-2 text-sm text-text-secondary">
              {{ editingInventoryItemId ? 'Refine the item source, quantity, value, or assigned ship.' : 'Track weapons, components, commodities, and custom stash records against a cycle.' }}
            </p>
          </template>

          <form class="space-y-4" @submit.prevent="submitInventory">
            <HorizonSelect
              v-model="inventoryForm.wipe_cycle_id"
              :options="formCycleOptions"
              label="Cycle"
              placeholder="Select cycle"
            />

            <HorizonInput
              v-model="inventoryForm.source_type"
              type="select"
              :options="inventorySourceTypeOptions"
            />

            <HorizonSelect
              v-if="inventoryForm.source_type !== 'custom'"
              v-model="inventoryForm.uex_reference_id"
              :options="inventoryReferenceSelectOptions"
              label="Cached UEX Reference"
              placeholder="Select cached UEX reference"
              searchable
              search-placeholder="Search cached references"
            />

            <div
              v-if="selectedInventorySuggestion"
              class="hz-ledger-panel-soft rounded-md px-3 py-2 text-xs text-text-secondary"
            >
              <div v-if="selectedInventorySuggestion.unit_purchase_price !== null">
                Suggested buy value: {{ formatMoney(selectedInventorySuggestion.unit_purchase_price) }} per {{ selectedInventorySuggestion.unit_label || 'unit' }}
                <span v-if="selectedInventorySuggestion.purchase_terminal_name"> at {{ selectedInventorySuggestion.purchase_terminal_name }}</span>
              </div>
              <div v-if="selectedInventorySuggestion.unit_estimated_value !== null" class="mt-1">
                Suggested estimate: {{ formatMoney(selectedInventorySuggestion.unit_estimated_value) }} per {{ selectedInventorySuggestion.unit_label || 'unit' }}
                <span v-if="selectedInventorySuggestion.estimated_terminal_name"> from {{ selectedInventorySuggestion.estimated_terminal_name }}</span>
              </div>
            </div>

            <HorizonInput v-if="inventoryForm.source_type === 'custom'" v-model="inventoryForm.custom_name" type="text" class="hz-input" placeholder="Custom item name" />
            <div class="grid gap-3 sm:grid-cols-2">
              <HorizonInput v-model="inventoryForm.category" type="text" class="hz-input" placeholder="Category" />
              <HorizonInput v-model="inventoryForm.quantity" type="number" step="1" min="1" class="hz-input" placeholder="Quantity" />
              <HorizonInput v-model="inventoryForm.unit_label" type="text" class="hz-input" placeholder="Unit label, like SCU or units" />
              <HorizonInput v-model="inventoryForm.location_name" type="text" class="hz-input" placeholder="Free-text location" />
            </div>
            <div class="grid gap-3 sm:grid-cols-2">
              <HorizonInput v-model="inventoryForm.purchase_price" type="number" step="1" min="0" class="hz-input" placeholder="Purchase price, optional" />
              <HorizonInput v-model="inventoryForm.estimated_value" type="number" step="1" min="0" class="hz-input" placeholder="Estimated value, optional" />
            </div>
            <HorizonDateTimePicker
              v-model="inventoryForm.acquired_at"
              label="Acquired at"
              clearable
              show-now
            />
            <HorizonInput v-model="inventoryForm.notes" type="textarea" class="hz-input min-h-28 resize-y" placeholder="Notes" />

            <div class="flex flex-wrap justify-end gap-2">
              <HorizonButton
                v-if="editingInventoryItemId"
                type="button"
                variant="secondary"
                :disabled="inventoryForm.processing"
                @click="closeInventoryDrawer"
              >
                Cancel Edit
              </HorizonButton>

              <HorizonButton type="submit" :disabled="inventoryForm.processing">
                {{ editingInventoryItemId ? 'Update Inventory' : 'Save Inventory' }}
              </HorizonButton>
            </div>
          </form>
        </HorizonDrawer>
        </Teleport>

        <aside v-if="!canEditCurrentView" class="hz-ledger-panel rounded-md p-4 sm:p-5">
          <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Read Only</div>
          <h3 class="mt-1 text-xl font-black text-horizon-white">{{ readOnlySectionContent('Inventory', 'inventory records').heading }}</h3>
          <p class="mt-2 text-sm text-text-secondary">
            {{ readOnlySectionContent('Inventory', 'inventory records').body }}
          </p>
        </aside>

        <div class="hz-ledger-panel overflow-visible rounded-md p-4 sm:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 ref="ledgerListHeading" tabindex="-1" class="hz-title-lg scroll-mt-20">Inventory Records</h2>
            </div>
            <HorizonButton v-if="canEditCurrentView" type="button" size="sm" @click="openInventoryDrawer">
              New Inventory
            </HorizonButton>
          </div>
          <div class="mt-3 grid items-end gap-2 md:grid-cols-[minmax(0,1fr)_auto]">
            <HorizonInput v-model="inventorySearch" type="search" aria-label="Search inventory" placeholder="Search items, categories, or locations" />
            <div class="flex flex-wrap items-center gap-2">
              <HorizonSelect v-model="inventorySourceFilter" :options="[{ label: 'All Sources', value: '' }, ...inventorySourceTypeOptions]" aria-label="Inventory source filter" size="sm" class="min-w-28" />
              <div class="flex flex-wrap gap-1">
                <HorizonButton
                  v-for="option in operationEntryFilterOptions"
                  :key="`inventory-filter-${option.value}`"
                  type="button"
                  size="xs"
                  :variant="inventoryEntryFilter === option.value ? 'primary' : 'ghost'"
                  :aria-pressed="inventoryEntryFilter === option.value"
                  @click="inventoryEntryFilter = option.value"
                >
                  {{ option.label }}
                </HorizonButton>
              </div>
            </div>
          </div>
          <p class="mt-2 text-xs text-text-secondary" role="status">{{ inventoryResultsLabel }}</p>

          <div v-if="filteredInventoryItems.length" class="mt-3 divide-y divide-white/[0.08] border-t border-white/[0.08]">
            <article
              v-for="item in paginatedLedgerRecords('inventory')"
              :key="item.id"
              class="grid gap-2 py-3 sm:grid-cols-[minmax(0,1fr)_auto]"
              :class="{ 'bg-white/[0.035]': editingInventoryItemId === item.id }"
            >
                <div class="min-w-0">
                  <h3 class="break-words text-sm font-bold text-horizon-white">{{ item.reference_label || 'Custom entry' }}</h3>
                  <div class="mt-1 break-words text-xs text-text-muted">
                    {{ formatLedgerStatus(item.source_type) }}<span v-if="item.category"> &middot; {{ item.category }}</span><span v-if="item.location_name"> &middot; {{ item.location_name }}</span>
                  </div>
                  <div v-if="item.is_operation_settlement || item.operation_title" class="mt-2 flex flex-wrap items-center gap-2">
                    <span
                      v-if="item.is_operation_settlement"
                      class="rounded-md border border-emerald-300/20 bg-emerald-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-emerald-100"
                    >
                      Operation Loot
                    </span>
                    <span
                      v-if="item.operation_title"
                      class="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-text-secondary"
                    >
                      {{ item.operation_title }}
                    </span>
                  </div>
                  <div v-if="item.notes" class="mt-1 whitespace-pre-line break-words text-xs text-text-secondary">
                    {{ item.notes }}
                  </div>
                </div>

                <div class="sm:text-right">
                  <div class="text-sm font-black tabular-nums text-horizon-white">{{ formatLedgerQuantity(item.quantity) }} {{ item.unit_label || 'units' }}</div>
                  <div class="mt-1 text-xs text-text-muted">{{ item.estimated_value !== null ? formatMoney(item.estimated_value) : 'No estimate' }} &middot; {{ formatLedgerStatus(item.status) }}</div>
                  <div v-if="item.provenance_locked" class="mt-2">
                    <span class="rounded-md border border-amber-300/20 bg-amber-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-amber-100">
                      {{ item.is_operation_settlement ? 'Operation receipt' : 'Transfer locked' }}
                    </span>
                  </div>
                  <div v-if="item.estimated_value_source === 'uex_estimate'" class="mt-2">
                    <span class="rounded-md border border-sky-300/20 bg-sky-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-sky-100">
                      UEX estimate
                    </span>
                  </div>
                </div>
              <div v-if="canEditCurrentView" class="flex flex-wrap gap-1 sm:col-span-2 sm:justify-end">
                <HorizonButton v-if="!item.provenance_locked" type="button" size="sm" variant="ghost" @click="startInventoryEdit(item)">
                  Edit
                </HorizonButton>
                <HorizonButton type="button" size="sm" variant="ghost" @click="duplicateInventoryItem(item)">
                  Duplicate
                </HorizonButton>
                <HorizonButton
                  v-if="!item.provenance_locked"
                  type="button"
                  size="sm"
                  variant="ghostDanger"
                  @click="deleteLedgerRecord(inventoryDestroyHref(item.id), 'Delete this inventory record?', resetInventoryForm)"
                >
                  Delete
                </HorizonButton>
              </div>
            </article>
          </div>

        </div>
      </section>

      <section v-else-if="activeTab === 'ships'" class="space-y-4">
        <Teleport to="body">
        <HorizonDrawer v-if="canEditCurrentView && shipDrawerOpen && !waitingEditor" close-label="Close ship editor drawer" @close="closeShipDrawer">
          <template #header>
            <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">{{ shipModeLabel }}</div>
            <h3 class="mt-1 text-xl font-black text-horizon-white">Tracked Ships</h3>
            <p class="mt-2 text-sm text-text-secondary">
              {{ editingShipId ? 'Update the hull, status, or hangar notes for this asset.' : 'Keep a cycle-aware list of owned, pledged, loaned, or rented ships.' }}
            </p>
          </template>

          <form class="space-y-4" @submit.prevent="submitShip">
            <HorizonSelect
              v-model="shipForm.wipe_cycle_id"
              :options="formCycleOptions"
              label="Cycle"
              placeholder="Select cycle"
            />

            <HorizonSelect
              v-model="shipForm.vehicle_uex_id"
              :options="shipSelectOptions"
              label="Ship"
              placeholder="Select ship"
              searchable
              search-placeholder="Search ships"
            />

            <div
              v-if="selectedShipReference?.image_url"
              class="hz-ledger-panel-soft overflow-hidden rounded-md border border-white/[0.08]"
            >
              <img
                :src="selectedShipReference.image_url"
                :alt="selectedShipReference.name"
                class="h-48 w-full object-cover"
                loading="lazy"
                referrerpolicy="no-referrer"
              />
              <div class="flex items-center justify-between gap-3 px-3 py-2 text-xs text-text-secondary">
                <div class="flex min-w-0 items-center gap-3">
                  <span class="truncate font-semibold text-horizon-white">{{ selectedShipReference.name }}</span>
                  <span v-if="selectedShipReference.type" class="shrink-0">{{ selectedShipReference.type }}</span>
                </div>
                <a
                  :href="selectedShipReference.image_url"
                  target="_blank"
                  rel="noreferrer"
                  class="shrink-0 text-sky-200 underline decoration-sky-300/40 underline-offset-2 transition hover:text-sky-100"
                >
                  Open image
                </a>
              </div>
            </div>

            <div
              v-if="selectedShipPricing"
              class="hz-ledger-panel-soft rounded-md px-3 py-2 text-xs text-text-secondary"
            >
              <div v-if="selectedShipPricing.purchase_price !== null">
                Best known purchase price: {{ formatMoney(selectedShipPricing.purchase_price) }}
                <span v-if="selectedShipPricing.purchase_terminal_name"> at {{ selectedShipPricing.purchase_terminal_name }}</span>
              </div>
              <div v-if="selectedShipPricing.rental_price !== null" class="mt-1">
                Known rental price: {{ formatMoney(selectedShipPricing.rental_price) }}
                <span v-if="selectedShipPricing.rental_terminal_name"> at {{ selectedShipPricing.rental_terminal_name }}</span>
              </div>
            </div>

            <HorizonInput v-model="shipForm.custom_name" type="text" class="hz-input" placeholder="Custom ship name, optional" />
            <div class="grid gap-3 sm:grid-cols-2">
              <HorizonInput v-model="shipForm.purchase_price" type="number" step="1" min="0" class="hz-input" placeholder="aUEC price" />
              <HorizonInput v-model="shipForm.current_location" type="text" class="hz-input" placeholder="Current location" />
            </div>

            <HorizonInput
              v-model="shipForm.status"
              type="select"
              :options="shipStatusOptions"
            />

            <HorizonDateTimePicker
              v-model="shipForm.acquired_at"
              label="Acquired at"
              clearable
              show-now
            />
            <HorizonInput v-model="shipForm.notes" type="textarea" class="hz-input min-h-28 resize-y" placeholder="Notes" />

            <div class="flex flex-wrap justify-end gap-2">
              <HorizonButton
                v-if="editingShipId"
                type="button"
                variant="secondary"
                :disabled="shipForm.processing"
                @click="closeShipDrawer"
              >
                Cancel Edit
              </HorizonButton>

              <HorizonButton type="submit" :disabled="shipForm.processing">
                {{ editingShipId ? 'Update Ship' : 'Save Ship' }}
              </HorizonButton>
            </div>
          </form>
        </HorizonDrawer>
        </Teleport>

        <aside v-if="!canEditCurrentView" class="hz-ledger-panel rounded-md p-4 sm:p-5">
          <div class="text-xs font-bold uppercase tracking-[0.18em] text-text-muted">Read Only</div>
          <h3 class="mt-1 text-xl font-black text-horizon-white">{{ readOnlySectionContent('Fleet', 'ship assets').heading }}</h3>
          <p class="mt-2 text-sm text-text-secondary">
            {{ readOnlySectionContent('Fleet', 'ship assets').body }}
          </p>
        </aside>

        <div class="hz-ledger-panel overflow-visible rounded-md p-4 sm:p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <h2 ref="ledgerListHeading" tabindex="-1" class="hz-title-lg scroll-mt-20">Ship Assets</h2>
            <HorizonButton v-if="canEditCurrentView" type="button" size="sm" @click="openShipDrawer">
              New Ship
            </HorizonButton>
          </div>
          <div class="mt-3 grid items-end gap-2 sm:grid-cols-[minmax(0,1fr)_11rem]">
            <HorizonInput v-model="shipSearch" type="search" aria-label="Search ships" placeholder="Search ships, serials, or locations" />
            <HorizonSelect v-model="shipStatusFilter" :options="fleetStatusOptions" aria-label="Ship status filter" size="sm" />
          </div>
          <p class="mt-2 text-xs text-text-secondary" role="status">{{ ledgerPageRange('ships', 'ships') }}</p>
          <div v-if="filteredShips.length" class="mt-3 grid gap-3 lg:grid-cols-2">
            <article
              v-for="ship in paginatedLedgerRecords('ships')"
              :key="ship.id"
              class="hz-ledger-panel-soft rounded-md p-4"
              :class="editingShipId === ship.id
                ? 'border-[color:var(--horizon-sunset-blue)]/40'
                : 'border-white/[0.055]'"
            >
              <img
                v-if="shipImageUrlForVehicle(ship.vehicle_uex_id)"
                :src="shipImageUrlForVehicle(ship.vehicle_uex_id)"
                :alt="ship.ship_name"
                class="mb-3 h-40 w-full rounded-md object-cover"
                loading="lazy"
                referrerpolicy="no-referrer"
              />
              <div v-if="shipImageUrlForVehicle(ship.vehicle_uex_id)" class="mb-3">
                <a
                  :href="shipImageUrlForVehicle(ship.vehicle_uex_id)"
                  target="_blank"
                  rel="noreferrer"
                  class="text-xs font-semibold text-sky-200 underline decoration-sky-300/40 underline-offset-2 transition hover:text-sky-100"
                >
                  Open image
                </a>
              </div>
              <div class="flex flex-wrap items-start justify-between gap-2">
                <h3 class="min-w-0 break-words text-base font-black text-horizon-white">{{ ship.ship_name }}</h3>
                <HorizonBadge :variant="ship.status === 'owned' ? 'success' : 'muted'">{{ formatLedgerStatus(ship.status) }}</HorizonBadge>
              </div>
              <div class="mt-1 break-words text-sm text-text-secondary">
                {{ ship.current_location || 'Location not set' }}<span v-if="ship.serial_or_label"> &middot; {{ ship.serial_or_label }}</span>
              </div>
              <div v-if="ship.notes" class="mt-3 whitespace-pre-line text-sm text-text-secondary">
                {{ ship.notes }}
              </div>
              <div class="mt-2 text-sm text-horizon-white">
                {{ ship.purchase_price !== null ? formatMoney(ship.purchase_price) : 'No purchase value recorded' }}
              </div>
              <div v-if="ship.purchase_price_source === 'uex_estimate'" class="mt-2">
                <span class="rounded-md border border-sky-300/20 bg-sky-300/10 px-2 py-1 text-[10px] font-bold uppercase tracking-[0.16em] text-sky-100">
                  UEX estimate
                </span>
              </div>

              <div v-if="canEditCurrentView" class="mt-3 flex flex-wrap gap-1 sm:justify-end">
                <HorizonButton type="button" size="sm" variant="ghost" @click="startShipEdit(ship)">
                  Edit
                </HorizonButton>
                <HorizonButton type="button" size="sm" variant="ghost" @click="duplicateShip(ship)">
                  Duplicate
                </HorizonButton>
                <HorizonButton
                  type="button"
                  size="sm"
                  variant="ghostDanger"
                  @click="deleteLedgerRecord(shipDestroyHref(ship.id), 'Delete this ship asset? Linked records will keep their history but lose the ship link.', resetShipForm)"
                >
                  Delete
                </HorizonButton>
              </div>
            </article>
          </div>
          <p v-else class="mt-4 rounded-md border border-dashed border-white/10 p-4 text-sm text-text-secondary">
            {{ ships.length ? 'No ships match these filters.' : 'No ships in this cycle view.' }}
          </p>
        </div>
      </section>

      <section v-else-if="activeTab === 'reports'" class="grid gap-4 xl:grid-cols-2">
        <div class="hz-ledger-panel min-w-0 rounded-md p-4 xl:col-span-2">
          <div class="flex flex-col gap-3 lg:flex-row lg:items-end lg:justify-between">
            <div>
              <h2 class="hz-title-lg">Ledger Reports</h2>
            </div>
            <div class="text-sm text-text-secondary">{{ cycleViewName }}</div>
          </div>

          <dl class="mt-3 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            <div
              v-for="card in reportSummaryCards"
              :key="card.label"
              class="hz-ledger-panel-soft min-w-0 rounded-md p-3"
            >
              <dt class="text-xs font-semibold text-text-secondary">{{ card.label }}</dt>
              <dd class="mt-1 break-words text-xl font-black tabular-nums text-horizon-white">{{ card.value }}</dd>
              <dd class="mt-1 break-words text-xs text-text-secondary">{{ card.detail }}</dd>
            </div>
          </dl>
        </div>

        <div class="hz-ledger-panel min-w-0 rounded-md p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h3 class="text-base font-bold text-horizon-white">Profit / Loss By Cycle</h3>
            <div class="rounded-md border border-white/10 px-3 py-1 text-xs font-bold uppercase tracking-[0.14em] text-text-secondary">
              {{ profitLossReportRows.length }} cycles
            </div>
          </div>

          <div v-if="profitLossReportRows.length" class="mt-3 divide-y divide-white/[0.08]">
              <div
                v-for="(row, index) in profitLossReportRows"
                :key="index"
                class="py-2.5"
              >
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="min-w-0 break-words text-sm font-bold text-horizon-white">{{ row.label }}</div>
                  <div class="text-sm font-semibold tabular-nums" :class="moneyTone(row.value)">
                    {{ formatSignedMoney(row.value) }}
                  </div>
                </div>
                <div class="mt-2 grid h-2 grid-cols-2 divide-x divide-white/30 overflow-hidden rounded-md bg-white/6" aria-hidden="true">
                  <div class="flex justify-end">
                    <div v-if="row.value < 0" class="rounded-md bg-rose-400/80" :style="{ width: buildBarWidth(-row.value / maxCycleResult) }" />
                  </div>
                  <div>
                    <div v-if="row.value > 0" class="h-full rounded-md bg-emerald-400/80" :style="{ width: buildBarWidth(row.value / maxCycleResult) }" />
                  </div>
                </div>
              </div>
          </div>

          <div v-else class="mt-5 hz-ledger-panel-soft rounded-md px-4 py-8 text-sm text-text-secondary">
            No cycle profit history is available for this ledger view yet.
          </div>
        </div>

        <div class="hz-ledger-panel min-w-0 rounded-md p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h3 class="text-base font-bold text-horizon-white">Income By Source</h3>
            <div class="rounded-md border border-white/10 px-3 py-1 text-xs font-bold uppercase tracking-[0.14em] text-text-secondary">
              {{ formatMoney(sumReportValues(incomeSourceReportRows)) }}
            </div>
          </div>

          <div v-if="incomeSourceReportRows.length" class="mt-3 grid gap-3">
            <div class="flex items-center justify-center">
              <div class="relative flex h-44 w-44 items-center justify-center rounded-md border border-white/8 p-3">
                <div class="absolute inset-3 rounded-md" :style="buildDonutStyle(incomeSourceReportRows)" />
                <div class="absolute inset-[2.35rem] rounded-md bg-[#07111f]/95 ring-1 ring-white/5" />
                <div class="relative text-center">
                  <div class="text-[11px] font-bold uppercase tracking-[0.18em] text-text-muted">Income</div>
                  <div class="mt-2 text-2xl font-black text-horizon-white">{{ formatCompactMoney(sumReportValues(incomeSourceReportRows)) }}</div>
                  <div class="text-xs text-text-secondary">aUEC tracked</div>
                </div>
              </div>
            </div>

            <div class="space-y-3">
              <div
                v-for="row in incomeSourceReportRows"
                :key="`income-${row.label}`"
                class="hz-ledger-panel-soft rounded-md px-4 py-3"
              >
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="size-3 shrink-0 rounded-md" :style="{ backgroundColor: row.color }" />
                    <div class="break-words text-sm font-bold text-horizon-white">{{ row.label }}</div>
                  </div>
                  <div class="text-sm text-text-secondary">{{ formatMoney(row.value) }}</div>
                </div>
                <div class="mt-2 h-2 overflow-hidden rounded-md bg-white/6">
                  <div class="h-full rounded-md" :style="{ width: buildBarWidth(row.share), backgroundColor: row.color }" />
                </div>
                <div class="mt-2 text-[11px] font-bold uppercase tracking-[0.14em] text-text-muted">
                  {{ Math.round(row.share * 100) }}% of tracked income
                </div>
              </div>
            </div>
          </div>

          <div v-else class="mt-5 hz-ledger-panel-soft rounded-md px-4 py-8 text-sm text-text-secondary">
            No income-source breakdown exists for this view yet.
          </div>
        </div>

        <div class="hz-ledger-panel min-w-0 rounded-md p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h3 class="text-base font-bold text-horizon-white">Trade Profit By Commodity</h3>
            <div class="rounded-md border border-white/10 px-3 py-1 text-xs font-bold uppercase tracking-[0.14em] text-text-secondary">
              {{ formatSignedMoney(sumReportValues(tradeCommodityReportRows)) }}
            </div>
          </div>

          <div v-if="tradeCommodityReportRows.length" class="mt-5 space-y-3">
            <div
              v-for="row in tradeCommodityReportRows"
              :key="`commodity-${row.label}`"
              class="hz-ledger-panel-soft rounded-md px-4 py-4"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="min-w-0 break-words text-sm font-bold text-horizon-white">{{ row.label }}</div>
                <div class="text-sm font-semibold tabular-nums" :class="moneyTone(row.value)">{{ formatSignedMoney(row.value) }}</div>
              </div>
              <div class="mt-2 grid h-2 grid-cols-2 divide-x divide-white/30 overflow-hidden rounded-md bg-white/6" aria-hidden="true">
                <div class="flex justify-end">
                  <div v-if="row.value < 0" class="rounded-md bg-rose-400/80" :style="{ width: buildBarWidth(-row.value / maxCommodityResult) }" />
                </div>
                <div>
                  <div v-if="row.value > 0" class="h-full rounded-md bg-emerald-400/80" :style="{ width: buildBarWidth(row.value / maxCommodityResult) }" />
                </div>
              </div>
            </div>
          </div>

          <div v-else class="mt-5 hz-ledger-panel-soft rounded-md px-4 py-8 text-sm text-text-secondary">
            No trade-profit breakout is available for this view yet.
          </div>
        </div>

        <div class="hz-ledger-panel min-w-0 rounded-md p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h3 class="text-base font-bold text-horizon-white">Inventory Value By Category</h3>
            <div class="rounded-md border border-white/10 px-3 py-1 text-xs font-bold uppercase tracking-[0.14em] text-text-secondary">
              {{ formatMoney(sumReportValues(inventoryCategoryReportRows)) }}
            </div>
          </div>

          <div v-if="inventoryCategoryReportRows.length" class="mt-3 grid gap-3">
            <div class="flex items-center justify-center">
              <div class="relative flex h-44 w-44 items-center justify-center rounded-md border border-white/8 p-3">
                <div class="absolute inset-3 rounded-md" :style="buildDonutStyle(inventoryCategoryReportRows)" />
                <div class="absolute inset-[2.35rem] rounded-md bg-[#07111f]/95 ring-1 ring-white/5" />
                <div class="relative text-center">
                  <div class="text-[11px] font-bold uppercase tracking-[0.18em] text-text-muted">Inventory</div>
                  <div class="mt-2 text-2xl font-black text-horizon-white">{{ formatCompactMoney(sumReportValues(inventoryCategoryReportRows)) }}</div>
                  <div class="text-xs text-text-secondary">aUEC value</div>
                </div>
              </div>
            </div>

            <div class="space-y-3">
              <div
                v-for="row in inventoryCategoryReportRows"
                :key="`inventory-${row.label}`"
                class="hz-ledger-panel-soft rounded-md px-4 py-3"
              >
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="size-3 shrink-0 rounded-md" :style="{ backgroundColor: row.color }" />
                    <div class="break-words text-sm font-bold text-horizon-white">{{ row.label }}</div>
                  </div>
                  <div class="text-sm text-text-secondary">{{ formatMoney(row.value) }}</div>
                </div>
                <div class="mt-2 h-2 overflow-hidden rounded-md bg-white/6">
                  <div class="h-full rounded-md" :style="{ width: buildBarWidth(row.share), backgroundColor: row.color }" />
                </div>
                <div class="mt-2 text-[11px] font-bold uppercase tracking-[0.14em] text-text-muted">
                  {{ Math.round(row.share * 100) }}% of valued inventory
                </div>
              </div>
            </div>
          </div>

          <div v-else class="mt-5 hz-ledger-panel-soft rounded-md px-4 py-8 text-sm text-text-secondary">
            No inventory valuation breakdown is available for this view yet.
          </div>
        </div>
      </section>

      <nav v-if="activeLedgerPageCount > 1" aria-label="Ledger pagination" class="hz-ledger-panel flex flex-wrap items-center justify-between gap-2 rounded-md px-4 py-2">
        <p class="text-sm tabular-nums text-text-secondary">Page {{ activeLedgerPage }} of {{ activeLedgerPageCount }}</p>
        <div class="flex flex-wrap gap-2">
          <HorizonButton type="button" size="sm" variant="ghost" :disabled="activeLedgerPage === 1" @click="changeLedgerPage(-1)">
            Previous
          </HorizonButton>
          <HorizonButton type="button" size="sm" variant="ghost" :disabled="activeLedgerPage === activeLedgerPageCount" @click="changeLedgerPage(1)">
            Next
          </HorizonButton>
        </div>
      </nav>

        </div>
      </section>
    </div>
  </HorizonContainer>
</template>
