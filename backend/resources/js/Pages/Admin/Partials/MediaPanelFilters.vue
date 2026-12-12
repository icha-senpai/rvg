<template>
  <section class="hz-surface-welcome relative z-30 overflow-visible rounded-md border border-white/[0.055] p-5 ">
    <form role="search" aria-label="Search media" class="grid gap-3 lg:grid-cols-[minmax(0,1fr)_14rem_auto] lg:items-end" @submit.prevent="$emit('search')">
      <div>
        <HorizonInput
          :model-value="search"
          type="search"
          label="Find Media"
          aria-label="Find media"
          placeholder="Search filename or alt text..."
          @update:model-value="$emit('update:search', $event)"
        />
      </div>

      <div class="relative z-[9999]">
        <HorizonSelect
          :model-value="collection"
          :options="collectionOptions"
          label="Collection"
          class="w-full"
          @update:model-value="$emit('update:collection', $event)"
        />
      </div>

      <div class="flex flex-wrap gap-2">
        <HorizonButton
          variant="primary"
          size="sm"
          type="submit"
        >
          Search
        </HorizonButton>

        <HorizonButton
          variant="ghost"
          size="sm"
          type="button"
          @click="$emit('clear')"
        >
          Clear
        </HorizonButton>
      </div>
    </form>
  </section>
</template>

<script setup>
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

defineProps({
  search: { type: String, required: true },
  collection: { type: String, default: null },
  collectionOptions: { type: Array, required: true },
})

defineEmits(['update:search', 'update:collection', 'search', 'clear'])

</script>





