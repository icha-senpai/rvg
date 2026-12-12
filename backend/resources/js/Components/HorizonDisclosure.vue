<script setup>
import { ref, useId } from 'vue'
import HorizonButton from '@/Components/HorizonButton.vue'

const open = ref(false)
const panelId = useId()
</script>

<template>
  <div>
    <HorizonButton
      type="button"
      variant="ghost"
      size="sm"
      class="w-full justify-between gap-3 text-left"
      :aria-expanded="open"
      :aria-controls="panelId"
      @click="open = !open"
    >
      <span class="min-w-0"><slot name="label" /></span>
      <svg
        aria-hidden="true"
        viewBox="0 0 16 16"
        fill="none"
        class="size-4 shrink-0 transition-transform motion-reduce:transition-none"
        :class="{ 'rotate-180': open }"
      >
        <path d="m4 6 4 4 4-4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </HorizonButton>
    <div v-show="open" :id="panelId"><slot /></div>
  </div>
</template>
