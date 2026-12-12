<template>
  <div class="hz-stack-sm">
    <label v-if="label && type !== 'select'" class="hz-section-label">
      {{ label }}
    </label>

    <HorizonSelect
      v-if="type === 'select'"
      v-model="model"
      v-bind="$attrs"
      :label="label"
      :options="options"
      :placeholder="placeholder"
    />

    <textarea
      v-else-if="type === 'textarea'"
      v-model="model"
      v-bind="$attrs"
      :placeholder="placeholder"
      class="hz-textarea hz-input"
    ></textarea>

    <input
      v-else
      v-model="model"
      v-bind="$attrs"
      :type="type"
      :placeholder="placeholder"
      class="hz-input"
    />
  </div>
</template>

<script setup>
import HorizonSelect from '@/Components/HorizonSelect.vue'

defineOptions({
  inheritAttrs: false,
})

const model = defineModel()

defineProps({
  label: String,
  placeholder: String,
  type: { type: String, default: 'text' },
  options: {
    type: Array,
    default: () => [],
  },
})
</script>







