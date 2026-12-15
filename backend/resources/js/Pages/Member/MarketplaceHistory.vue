<script setup>
import { computed } from 'vue'
import { Head, Link } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'

const props = defineProps({ kind: String, row: Object })
const number = value => Number(value ?? 0).toLocaleString()
const stamp = value => value ? new Date(value.replace(' ', 'T') + 'Z').toLocaleString() : 'Not yet'
const tab = computed(() => ({ trade: 'open', order: 'shop', 'turn-in': 'contracts' }[props.kind]))
const heading = computed(() => props.row.item ?? props.row.title)
const facts = computed(() => {
  const row = props.row
  const common = [['Recorded', stamp(row.created_at)], ['Last updated', stamp(row.updated_at)]]
  if (props.kind === 'trade') return [
    ['Listing', row.kind === 'sale' ? 'For Sale' : 'Wanted'],
    ['Quantity', number(row.quantity)],
    ['Total', `${number(row.quantity * row.unit_price)} aUEC`],
    ['Posted by', row.owner_name || 'Former member'],
    ['Trading with', row.partner_name || 'No reservation'],
    ['Listing owner confirmed', stamp(row.owner_confirmed_at)],
    ['Trading partner confirmed', stamp(row.partner_confirmed_at)],
    ...common,
  ]
  if (props.kind === 'order') return [
    ['Ordered by', row.member_name], ['Quantity', number(row.quantity)],
    ['Activity Tokens', number(row.quantity * row.unit_price)],
    ['Token status', { reserved: 'Held until delivery', paused: 'Held while the order is paused', fulfilled: 'Spent', cancelled: 'Returned' }[row.status]],
    ...common,
  ]
  return [
    ['Submitted by', row.member_name],
    ['Contribution', row.requirement],
    ['Submitted quantity', number(row.quantity)], ['Accepted quantity', number(row.quantity_accepted)],
    ...(row.status === 'accepted' ? [
      ['Tokens awarded', number(row.token_rate * (row.mode === 'whole' ? 1 : row.quantity_accepted))],
      ...(row.reward_item ? [
        ['Item reward', `${number(row.item_rate * (row.mode === 'whole' ? 1 : row.quantity_accepted))} x ${row.reward_item}`],
        ['Reward handed over', stamp(row.reward_delivered_at)],
      ] : []),
    ] : []), ...common,
  ]
})
</script>

<template>
  <Head :title="`${heading} - Marketplace`" />
  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8">
    <div class="mx-auto max-w-4xl space-y-4">
      <Link :href="`/portal/marketplace?tab=${tab}&view=mine`" class="hz-btn hz-btn-sm hz-btn-ghost">Back to Marketplace</Link>
      <section class="hz-surface-welcome space-y-5 rounded-md border border-white/[0.08] p-4 sm:p-6">
        <div class="flex flex-wrap items-center gap-3">
          <h1 class="hz-page-title wrap-anywhere">{{ heading }}</h1>
          <HorizonBadge variant="muted" class="capitalize">{{ row.status }}</HorizonBadge>
        </div>
        <dl class="grid gap-4 sm:grid-cols-2">
          <div v-for="[label, value] in facts" :key="label" class="min-w-0">
            <dt class="text-xs font-bold uppercase tracking-wide text-text-secondary">{{ label }}</dt>
            <dd class="mt-1 wrap-anywhere text-sm text-text-primary">{{ value }}</dd>
          </div>
        </dl>
        <div v-if="row.notes" class="border-t border-white/[0.08] pt-3">
          <h2 class="text-sm font-bold text-horizon-white">Handoff Notes</h2>
          <p class="mt-1 whitespace-pre-wrap wrap-anywhere text-sm text-text-secondary">{{ row.notes }}</p>
        </div>
      </section>
    </div>
  </HorizonContainer>
</template>
