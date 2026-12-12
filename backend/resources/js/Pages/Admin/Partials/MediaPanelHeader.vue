<template>
  <section class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055] p-5 ">
    <div class="pointer-events-none absolute inset-0 opacity-40">
      <div class="absolute left-8 top-0 h-px w-48 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
      <div class="absolute bottom-0 right-10 h-px w-64 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
    </div>

    <div class="relative flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 class="text-xl font-black text-horizon-white">
          Media Library
        </h2>

        <p class="mt-1 text-sm tabular-nums text-text-secondary">{{ totalCount }} {{ totalCount === 1 ? 'file' : 'files' }} &middot; {{ humanTotalSize }}</p>
        <p class="mt-1 text-xs text-text-secondary">Consider R2 storage near 8 GB.</p>
      </div>

      <HorizonButton
        variant="primary"
        size="sm"
        @click="$emit('upload')"
      >
        Upload Media
      </HorizonButton>
    </div>
  </section>
</template>

<script setup>
import HorizonButton from '@/Components/HorizonButton.vue'

defineProps({
  totalCount: { type: Number, required: true },
  humanTotalSize: { type: String, required: true },
})

defineEmits(['upload'])
</script>






