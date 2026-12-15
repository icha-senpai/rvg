<template>
  <div class="hz-stack-sm">
    <label v-if="label && type !== 'select'" :for="$attrs.id ?? inputId" class="hz-section-label">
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
      :id="$attrs.id ?? inputId"
      :placeholder="placeholder"
      class="hz-textarea hz-input"
    ></textarea>

    <input
      v-else
      v-model="model"
      v-bind="$attrs"
      :id="$attrs.id ?? inputId"
      :type="type"
      :placeholder="placeholder"
      class="hz-input"
    />
  </div>
</template>

<script setup>
import { useId } from 'vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

defineOptions({
  inheritAttrs: false,
})

const model = defineModel()
const inputId = `horizon-input-${useId()}`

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






