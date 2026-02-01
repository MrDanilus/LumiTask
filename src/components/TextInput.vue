<template>
  <div class="container" :class="{'sublabel': props.sublabel}">
    <h1 v-if="props.label">{{ props.label }}</h1>
    <h2 v-if="props.sublabel">{{ props.sublabel }}</h2>
    <input v-if="!textArea" :placeholder="props.placeholder"
      v-model="value" :disabled="disabled"
      :type="type" :required="required" :autofocus="autofocus"
      :minlength="minlen" :maxlength="maxlen" :size="cols"
      :inputmode="inputmode" :pattern="pattern"
      :class="{ 'center': props.centerPlaceholder }"
    />
    <textarea v-else :disabled="disabled"
      :placeholder="props.placeholder" v-model="value"
      :required="required" :autofocus="autofocus"
      :minlength="minlen" :maxlength="maxlen" 
      :cols="cols" :rows="rows"
      :class="{ 'center': props.centerPlaceholder }"
    />
  </div>
</template>

<script lang="ts" setup>
import { computed, PropType } from 'vue';

type InputMode = "text" | "email" | "search" | "tel" | "url" | "none" | "numeric" | "decimal" | undefined;

const emit = defineEmits(['update:modelValue']);
const props = defineProps({
  disabled: Boolean,

  label: String,
  sublabel: String,
  placeholder: String,
  centerPlaceholder: Boolean,
  textArea: Boolean,
  modelValue: String,

  rows: Number,
  cols: Number,
  fontSize: {
    type: Number,
    default: 16
  },

  type: String,
  required: Boolean,
  autofocus: Boolean,
  minlen: Number,
  maxlen: Number,
  inputmode: {
    type: String as PropType<InputMode>
  },
  pattern: String
});

const value = computed({
  get: () => props.modelValue,
  set: (val: string) => emit('update:modelValue', val)
});
</script>

<style scoped>
.container{
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.container.sublabel{
  display: flex;
  flex-direction: column;
  gap: 2px !important;
}

.container h1{
  margin: 0;

  font-size: 16px;
  font-weight: 600;
}

.container h2{
  margin: 0;

  font-size: 12px;
  font-weight: 600;
  color: #808080;
}
html.dark .container h2{
  color: white;
}

.container input, .container textarea{
  padding: 10px;
  border: none;
  border-radius: 12px;

  font-size: calc(v-bind(fontSize) * 1px);
}
html.dark .container input, html.dark .container textarea{
  background-color: rgb(44, 44, 44);
}
.container input:focus, .container textarea:focus{
  outline: none;
}
</style>