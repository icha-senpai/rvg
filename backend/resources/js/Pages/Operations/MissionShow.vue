<script setup>
import { computed, ref } from 'vue'
import { router, usePage } from '@inertiajs/vue3'
import { route } from 'ziggy-js'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import AfterActionReportSection from '@/Components/AfterActionReportSection.vue'
import OperationSettlementSection from '@/Components/OperationSettlementSection.vue'
import MissionShowPanel from './Components/MissionShowPanel.vue'
import OperationActivityReward from './Components/OperationActivityReward.vue'
import { isDirectorLike } from '@/auth'

const props = defineProps({
  operation: Object,
  participants: Array,
  participantsBySlot: Object,
  unassignedParticipants: Array,
  currentParticipant: Object,
  activityReward: Object,
  verifiedMembers: {
    type: Array,
    default: () => [],
  },
  operationSettlementLootOptions: {
    type: Object,
    default: () => ({
      commodities: [],
      items: [],
      components: [],
    }),
  },
})

const page = usePage()
const operation = computed(() => props.operation ?? {})
const user = computed(() => page.props.auth?.user ?? page.props.authUser ?? null)

const canManageOperation = computed(() => {
  if (!user.value) return false
  if (isDirectorLike(user.value)) return true

  const squadronId = operation.value.squadron?.id

  if (!squadronId) {
    const creatorId = operation.value.creator?.id ?? operation.value.created_by ?? null

    return !!creatorId && Number(creatorId) === Number(user.value?.id)
  }

  const membership = user.value?.squadrons?.find((squadron) => Number(squadron?.id) === Number(squadronId))

  if (!membership) return false

  const membershipStatus = membership.pivot?.membership_status
  if (membershipStatus && membershipStatus !== 'active') return false

  const role = membership.pivot?.role

  return role === 'leader' || role === 'lieutenant'
})
const attendanceDraftMembersByOperationId = ref({})

function editOperation(record) {
  router.get(route('operations.index'), { edit: record.id })
}

const canRunOperation = computed(() => operation.value.permissions?.can_run ?? canManageOperation.value)
const canStartOperation = computed(() => canRunOperation.value && operation.value.status === 'published')
const canCompleteOperation = computed(() => canRunOperation.value && operation.value.status === 'in_progress')
const canCancelOperation = computed(() => {
  return canRunOperation.value && ['published', 'in_progress'].includes(operation.value.status ?? '')
})
const startConfirmMessage = computed(() => {
  return operation.value.title
    ? `You are about to mark "${operation.value.title}" as In Progress.`
    : 'You are about to start this operation.'
})

const transitionProcessing = ref(false)
const startConfirmDialog = ref(null)
const cancelConfirmDialog = ref(null)
const completeDialogOpen = ref(false)

function askStartOperation() {
  if (!canStartOperation.value || transitionProcessing.value) return

  startConfirmDialog.value?.show()
}

function confirmStartOperation({ close, finish }) {
  if (!canStartOperation.value) {
    finish()
    return
  }

  transitionProcessing.value = true

  router.post(route('operations.start', operation.value.id), {}, {
    preserveScroll: true,
    onSuccess: () => {
      close()
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to start operation.' })
      finish()
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

function askCancelOperation() {
  if (!canCancelOperation.value || transitionProcessing.value) return

  cancelConfirmDialog.value?.show()
}

function confirmCancelOperation({ close, finish, text }) {
  if (!canCancelOperation.value) {
    finish()
    return
  }

  transitionProcessing.value = true

  router.post(route('operations.cancel', operation.value.id), {
    reason: text,
  }, {
    preserveScroll: true,
    onSuccess: () => {
      close()
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to cancel operation.' })
      finish()
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

function openCompleteDialog() {
  if (!canCompleteOperation.value || transitionProcessing.value) return

  completeDialogOpen.value = true
}

function closeCompleteDialog() {
  if (transitionProcessing.value) return

  completeDialogOpen.value = false
}

function submitCompleteOperation(outcome) {
  if (!canCompleteOperation.value || !outcome || transitionProcessing.value) return

  transitionProcessing.value = true
  const afterActionUrl = `${route('operations.show', operation.value.id)}#after-action-report`

  router.post(route('operations.complete', operation.value.id), {
    outcome,
  }, {
    preserveScroll: true,
    onSuccess: () => {
      completeDialogOpen.value = false
      router.visit(afterActionUrl)
    },
    onError: () => {
      window.hzNotifyError?.({ message: 'Failed to complete operation.' })
    },
    onFinish: () => {
      transitionProcessing.value = false
    },
  })
}

function updateAttendanceDraftMembers(operationId, members = []) {
  const id = Number(operationId)
  if (!Number.isFinite(id)) return

  attendanceDraftMembersByOperationId.value = {
    ...attendanceDraftMembersByOperationId.value,
    [id]: members,
  }
}

function attendanceDraftMembers(operationRecord) {
  const id = Number(operationRecord?.id)

  if (!Number.isFinite(id)) {
    return []
  }

  return attendanceDraftMembersByOperationId.value[id] ?? operationRecord?.after_action_attendance ?? []
}
</script>

<template>
  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8 xl:!px-10">
    <div class="mx-auto max-w-7xl space-y-6">
      <MissionShowPanel
        :key="operation.id"
        standalone
        :operation="operation"
        :participants="participants"
        :participants-by-slot="participantsBySlot"
        :unassigned-participants="unassignedParticipants"
        :current-participant="currentParticipant"
        :can-manage-operation="canManageOperation"
        :transition-processing="transitionProcessing"
        @edit-operation="editOperation"
        @start-operation="askStartOperation"
        @complete-operation="openCompleteDialog"
        @cancel-operation="askCancelOperation"
      />

      <OperationActivityReward v-if="activityReward" :reward="activityReward" />

      <section
        v-if="props.operation?.status === 'completed'"
        id="after-action-report"
        class="mt-8 space-y-4"
      >
        <AfterActionReportSection
          :operation="props.operation"
          :verified-members="verifiedMembers"
          :can-manage="!!props.operation?.permissions?.can_manage_aar"
          :reload-only="['operation', 'participants', 'participantsBySlot', 'unassignedParticipants', 'currentParticipant']"
          @attendance-draft-change="updateAttendanceDraftMembers(props.operation.id, $event)"
        />

        <OperationSettlementSection
          :operation="props.operation"
          :shared-loot-options="operationSettlementLootOptions"
          :attendance-draft-members="attendanceDraftMembers(props.operation)"
          :reload-only="['operation', 'participants', 'participantsBySlot', 'unassignedParticipants', 'currentParticipant']"
        />
      </section>
    </div>
  </HorizonContainer>

  <HorizonConfirmDialog
    ref="startConfirmDialog"
    title="Start Operation"
    confirm-label="Start Operation"
    cancel-label="Back"
    variant="success"
    :message="startConfirmMessage"
    :close-on-confirm="false"
    @confirm="confirmStartOperation"
  />

  <HorizonConfirmDialog
    ref="cancelConfirmDialog"
    title="Cancel Operation"
    confirm-label="Cancel Operation"
    cancel-label="Back"
    variant="danger"
    message="This action cannot be undone."
    :close-on-confirm="false"
    :requires-text-input="true"
    text-input-label="Cancellation reason:"
    text-input-placeholder="Enter reason..."
    @confirm="confirmCancelOperation"
  />

  <div
    v-if="completeDialogOpen"
    class="hz-overlay flex items-center justify-center p-4"
    @click.self="closeCompleteDialog"
  >
    <div class="w-full max-w-xl rounded-md border border-white/[0.08] bg-[color:var(--horizon-void-900)] p-6 shadow-[0_24px_90px_rgb(0_0_0/0.45)]">
      <div class="text-xs font-bold uppercase tracking-[0.22em] text-text-muted">
        Complete Operation
      </div>

      <div class="mt-3 text-2xl font-black text-horizon-white">
        How should "{{ operation.title }}" be closed?
      </div>

      <p class="mt-3 text-sm text-text-secondary">
        Pick the outcome for this operation. The after action report tools will become available once it is completed.
      </p>

      <div class="mt-6 flex flex-col gap-3 sm:flex-row sm:justify-end">
        <HorizonButton
          variant="ghost"
          :disabled="transitionProcessing"
          @click="closeCompleteDialog"
        >
          Back
        </HorizonButton>

        <HorizonButton
          variant="danger"
          :disabled="transitionProcessing"
          @click="submitCompleteOperation('failed')"
        >
          {{ transitionProcessing ? 'Saving…' : 'Finish as Failed' }}
        </HorizonButton>

        <HorizonButton
          variant="primary"
          :disabled="transitionProcessing"
          @click="submitCompleteOperation('success')"
        >
          {{ transitionProcessing ? 'Saving…' : 'Finish as Success' }}
        </HorizonButton>
      </div>
    </div>
  </div>

</template>
