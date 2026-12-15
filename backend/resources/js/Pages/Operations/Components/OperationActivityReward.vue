<script setup>
import { ref } from 'vue'
import { useForm } from '@inertiajs/vue3'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

const props = defineProps({ reward: { type: Object, required: true } })
const action = ref('')
const form = useForm({ action: '', amount: null })
const labels = { propose: 'Propose Reward', approve: 'Approve Reward', pay: 'Pay Confirmed Attendees' }

function open(value) {
  form.clearErrors()
  form.action = value
  form.amount = value === 'propose' ? props.reward.amount ?? props.reward.tiers[0] : props.reward.amount
  action.value = value
}

function submit() {
  form.post(props.reward.url, { preserveScroll: true, onSuccess: () => { action.value = '' } })
}
</script>

<template>
  <section v-if="reward.amount || reward.can_propose" aria-label="Operation Activity Token reward"
    class="hz-surface-welcome flex flex-wrap items-center justify-between gap-3 rounded-md border border-white/[0.08] p-4">
    <div>
      <h2 class="text-sm font-bold text-horizon-white">Activity Token Reward</h2>
      <p class="mt-1 text-sm text-text-secondary">
        <template v-if="reward.approved">{{ reward.amount }} Tokens per confirmed attendee{{ reward.paid ? ' - Paid' : '' }}</template>
        <template v-else-if="reward.amount">{{ reward.amount }} Tokens proposed &middot; Awaiting approval</template>
        <template v-else>No reward planned for this operation.</template>
      </p>
    </div>
    <div class="flex flex-wrap gap-2">
      <HorizonButton v-if="reward.can_propose" size="sm" variant="secondary" @click="open('propose')">Propose Reward</HorizonButton>
      <HorizonButton v-if="reward.can_approve" size="sm" @click="open('approve')">Approve Reward</HorizonButton>
      <HorizonButton v-if="reward.can_pay" size="sm" @click="open('pay')">Pay Confirmed Attendees</HorizonButton>
    </div>
  </section>
  <HorizonDrawer v-if="action" close-label="Close Activity Token reward form" @close="action = ''">
    <template #header><h2 class="hz-title-lg">{{ labels[action] }}</h2></template>
    <form id="operation-reward-form" class="space-y-3" @submit.prevent="submit">
      <HorizonSelect v-if="action === 'propose'" v-model="form.amount" label="Tokens per Confirmed Attendee"
        :options="reward.tiers.map(amount => ({ value: amount, label: `${amount} Tokens` }))" />
      <p v-else-if="action === 'approve'" class="text-sm text-text-secondary">Approve {{ reward.amount }} Tokens per confirmed attendee. Members can see the reward before the operation starts.</p>
      <p v-else class="text-sm text-text-secondary">Check the saved After Action Report before paying. This pays {{ reward.amount }} Tokens once to each listed attendee, not to everyone who signed up.</p>
      <p v-if="form.errors.reward" role="alert" class="text-sm text-red-300">{{ form.errors.reward }}</p>
    </form>
    <template #footer>
      <HorizonButton type="submit" form="operation-reward-form" :disabled="form.processing">{{ labels[action] }}</HorizonButton>
    </template>
  </HorizonDrawer>
</template>
