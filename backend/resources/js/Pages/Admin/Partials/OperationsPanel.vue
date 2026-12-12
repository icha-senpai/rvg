<script setup>
import { computed, ref, watch } from 'vue'
import { Link, router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

import AfterActionReportSection from '@/Components/AfterActionReportSection.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import OperationSettlementSection from '@/Components/OperationSettlementSection.vue'

const props = defineProps({
  operations: {
    type: Array,
    default: () => [],
  },
  canceledOperations: {
    type: Array,
    default: () => [],
  },
  verifiedMembers: {
    type: Array,
    default: () => [],
  },
  operationSettlementLootOptions: {
    type: Object,
    default: null,
  },
})

const search = ref('')
const openOperationId = ref(null)
const activeOperationsSection = ref('aar')
const attendanceDraftMembersByOperationId = ref({})
const lootOptionsLoading = ref(false)

function needsLootOptions(operation) {
  const settlement = operation?.operation_settlement

  return props.operationSettlementLootOptions === null
    && !!settlement?.permissions?.can_manage
    && !settlement.is_finalized
}

function loadLootOptions() {
  if (lootOptionsLoading.value) return

  lootOptionsLoading.value = true
  router.reload({
    only: ['operationSettlementLootOptions'],
    showProgress: false,
    onFinish: () => { lootOptionsLoading.value = false },
  })
}

watch(
  () => needsLootOptions(props.operations.find(operation => operation.id === openOperationId.value)),
  (needed) => { if (needed) loadLootOptions() },
)

const currentSection = computed(() => {
  if (activeOperationsSection.value === 'cancellations') {
    return {
      description: 'Review recently canceled operations and the recorded reason for each cancellation.',
      emptyTitle: 'No Canceled Operations',
      emptyDescription: 'Canceled operations with a recorded reason will show up here for admin review.',
      searchPlaceholder: 'Search by operation, creator, squadron, reason, or ID...',
    }
  }

  return {
    description: 'Review written reports, final attendance, and settlements for completed operations.',
    emptyTitle: 'No Completed Operations',
    emptyDescription: 'Finished operations with a success or failed outcome will show up here for AAR maintenance.',
    searchPlaceholder: 'Search by operation, creator, squadron, outcome, or ID...',
  }
})

const filteredOperations = computed(() => {
  const needle = search.value.trim().toLowerCase()

  if (!needle) {
    return props.operations ?? []
  }

  return (props.operations ?? []).filter((operation) => {
    const haystack = [
      operation?.title,
      operation?.description,
      operation?.completion_outcome,
      operation?.creator?.rsi_handle,
      operation?.creator?.discord_name,
      operation?.squadron?.name,
      String(operation?.id ?? ''),
    ]
      .filter(Boolean)
      .join(' ')
      .toLowerCase()

    return haystack.includes(needle)
  })
})

const filteredCanceledOperations = computed(() => {
  const needle = search.value.trim().toLowerCase()

  if (!needle) {
    return props.canceledOperations ?? []
  }

  return (props.canceledOperations ?? []).filter((operation) => {
    const haystack = [
      operation?.title,
      operation?.description,
      operation?.cancellation_reason,
      operation?.creator?.rsi_handle,
      operation?.creator?.discord_name,
      operation?.squadron?.name,
      String(operation?.id ?? ''),
    ]
      .filter(Boolean)
      .join(' ')
      .toLowerCase()

    return haystack.includes(needle)
  })
})

function formatOutcome(value) {
  if (!value) return 'Completed'
  return value === 'failed' ? 'Failed' : 'Success'
}

function formatDate(value) {
  if (!value) return 'No date set'

  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return String(value)

  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).format(date)
}

function creatorName(operation) {
  return operation?.creator?.rsi_handle
    ?? operation?.creator?.discord_name
    ?? operation?.creator?.name
    ?? 'Unknown'
}

function toggleOperation(operationId) {
  openOperationId.value = Number(openOperationId.value) === Number(operationId)
    ? null
    : Number(operationId)
}

function updateAttendanceDraftMembers(operationId, members = []) {
  const id = Number(operationId)
  if (!Number.isFinite(id)) return

  attendanceDraftMembersByOperationId.value = {
    ...attendanceDraftMembersByOperationId.value,
    [id]: members,
  }
}

function attendanceDraftMembers(operation) {
  const id = Number(operation?.id)

  if (!Number.isFinite(id)) {
    return []
  }

  return attendanceDraftMembersByOperationId.value[id] ?? operation?.after_action_attendance ?? []
}

function selectOperationsSection(section) {
  activeOperationsSection.value = section

  if (section !== 'aar') {
    openOperationId.value = null
  }
}
</script>

<template>
  <div class="space-y-5">
    <section class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.08] p-4 sm:p-5">
      <h2 class="text-xl font-black text-horizon-white">Operation Records</h2>
      <div role="group" aria-label="Operation record types" class="flex flex-wrap gap-2">
        <HorizonButton
          type="button"
          size="sm"
          :variant="activeOperationsSection === 'aar' ? 'secondary' : 'ghost'"
          :aria-pressed="activeOperationsSection === 'aar'"
          @click="selectOperationsSection('aar')"
        >
          After Action Reports <span class="text-xs text-text-secondary">{{ operations.length }}</span>
        </HorizonButton>

        <HorizonButton
          type="button"
          size="sm"
          :variant="activeOperationsSection === 'cancellations' ? 'secondary' : 'ghost'"
          :aria-pressed="activeOperationsSection === 'cancellations'"
          @click="selectOperationsSection('cancellations')"
        >
          Cancellations <span class="text-xs text-text-secondary">{{ canceledOperations.length }}</span>
        </HorizonButton>
      </div>
      <p class="text-sm text-text-secondary">{{ currentSection.description }}</p>
      <HorizonInput v-model="search" type="search" aria-label="Find operation records" :placeholder="currentSection.searchPlaceholder" />
    </section>

    <template v-if="activeOperationsSection === 'aar'">
      <div
        v-if="!filteredOperations.length"
        class="rounded-md border border-dashed border-white/15 bg-white/[0.02] p-8 text-center"
      >
        <div class="text-sm font-bold uppercase tracking-[0.2em] text-text-muted">
          {{ currentSection.emptyTitle }}
        </div>

        <p class="mx-auto mt-2 max-w-xl text-sm text-text-secondary">
          {{ currentSection.emptyDescription }}
        </p>
      </div>

      <article
        v-for="operation in filteredOperations"
        :key="`${operation.id}-${operation.after_action_report_updated_at ?? 'na'}`"
        class="hz-surface-welcome rounded-md border border-white/[0.055] p-4 md:p-5"
      >
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="min-w-0">
            <h3 class="break-words text-lg font-black text-horizon-white">{{ operation.title }}</h3>
            <div class="mt-1 flex flex-wrap gap-x-2 gap-y-1 text-xs text-text-secondary">
              <span>#{{ operation.id }} &middot; {{ formatOutcome(operation.completion_outcome) }}</span>
              <span>{{ operation.squadron?.name ?? 'Global Operation' }}</span>
              <span>By {{ creatorName(operation) }}</span>
              <span>Completed {{ formatDate(operation.ends_at ?? operation.starts_at) }}</span>
            </div>
          </div>
          <div class="flex flex-wrap gap-2">
            <HorizonButton
              type="button"
              variant="secondary"
              size="sm"
              :aria-expanded="Number(openOperationId) === Number(operation.id)"
              :aria-controls="`admin-operation-${operation.id}`"
              @click="toggleOperation(operation.id)"
            >
              {{ Number(openOperationId) === Number(operation.id) ? 'Close AAR' : 'Open AAR' }}
            </HorizonButton>
            <Link :href="route('operations.show', operation.id)" class="hz-btn hz-btn-sm hz-btn-ghost rounded-md">Open Operation</Link>
          </div>
        </div>

        <div :id="`admin-operation-${operation.id}`" :hidden="Number(openOperationId) !== Number(operation.id)" class="mt-4 space-y-4 border-t border-white/[0.08] pt-4">
          <template v-if="Number(openOperationId) === Number(operation.id)">
          <AfterActionReportSection
            :operation="operation"
            :verified-members="verifiedMembers"
            :can-manage="!!operation?.permissions?.can_manage_aar"
            :reload-only="['operations']"
            :compact="true"
            @attendance-draft-change="updateAttendanceDraftMembers(operation.id, $event)"
          />

          <div v-if="needsLootOptions(operation)" class="rounded-xl border border-white/10 p-4 text-sm text-text-secondary">
            <p v-if="lootOptionsLoading" role="status">Loading settlement catalog...</p>
            <button v-else type="button" class="font-semibold text-horizon-white underline" @click="loadLootOptions">
              Retry loading settlement catalog
            </button>
          </div>
          <OperationSettlementSection
            v-else
            :operation="operation"
            :shared-loot-options="operationSettlementLootOptions"
            :attendance-draft-members="attendanceDraftMembers(operation)"
            :reload-only="['operations']"
            :compact="true"
          />
          </template>
        </div>
      </article>
    </template>

    <template v-else>
      <div
        v-if="!filteredCanceledOperations.length"
        class="rounded-md border border-dashed border-white/15 bg-white/[0.02] p-8 text-center"
      >
        <div class="text-sm font-bold uppercase tracking-[0.2em] text-text-muted">
          {{ currentSection.emptyTitle }}
        </div>

        <p class="mx-auto mt-2 max-w-xl text-sm text-text-secondary">
          {{ currentSection.emptyDescription }}
        </p>
      </div>

      <article
        v-for="operation in filteredCanceledOperations"
        :key="`canceled-${operation.id}`"
        class="rounded-md border border-red-300/15 bg-red-300/5 p-4 md:p-5"
      >
        <div class="flex flex-col gap-4 border-b border-red-300/15 pb-4 md:flex-row md:items-start md:justify-between">
          <div>
            <div class="flex flex-wrap items-center gap-2 text-xs font-bold uppercase tracking-[0.18em] text-red-200/75">
              <span>#{{ operation.id }}</span>
              <span class="text-red-200/45">•</span>
              <span>Canceled</span>
            </div>

            <h4 class="mt-2 text-2xl font-black text-horizon-white">
              {{ operation.title }}
            </h4>
          </div>

          <div class="grid gap-3 sm:grid-cols-2 md:min-w-[24rem]">
            <div class="rounded-md border border-white/[0.055] bg-white/[0.024] px-4 py-3">
              <div class="text-xs uppercase tracking-[0.14em] text-text-muted">Creator</div>
              <div class="mt-1 text-sm font-semibold text-horizon-white">{{ creatorName(operation) }}</div>
            </div>

            <div class="rounded-md border border-white/[0.055] bg-white/[0.024] px-4 py-3">
              <div class="text-xs uppercase tracking-[0.14em] text-text-muted">Canceled</div>
              <div class="mt-1 text-sm font-semibold text-horizon-white">{{ formatDate(operation.ends_at ?? operation.starts_at) }}</div>
            </div>
          </div>
        </div>

        <div class="mt-4 flex flex-wrap gap-2">
          <span class="rounded-md border border-white/[0.055] bg-white/[0.024] px-3 py-1 text-xs font-semibold text-text-secondary">
            {{ operation.squadron?.name ?? 'Global Operation' }}
          </span>

          <Link
            :href="route('operations.show', operation.id)"
            class="rounded-md border border-[color:var(--horizon-sunset-blue)]/35 bg-white/[0.042] px-3 py-1 text-xs font-bold text-horizon-white transition hover:bg-[color:var(--horizon-sunset-blue)]/15"
          >
            Open Operation
          </Link>
        </div>

        <div class="mt-4 rounded-md border border-red-300/15 bg-black/10 p-4">
          <div class="text-xs font-bold uppercase tracking-[0.16em] text-red-200/75">
            Cancellation Reason
          </div>

          <div class="mt-2 whitespace-pre-line text-sm leading-7 text-text-secondary">
            {{ operation.cancellation_reason }}
          </div>
        </div>
      </article>
    </template>
  </div>
</template>
