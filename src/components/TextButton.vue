<template>
  <button :type="type" :disabled="disabled">{{ label }}</button>
</template>

<script setup lang="ts">
import { PropType } from 'vue';

type TypeButton = "submit" | "button" | "reset";

defineProps({
  type: String as PropType<TypeButton>,
  disabled: Boolean,

  label: {
    type: String,
    required: true
  },
  color: String,
  hoverColor: String
})
</script>

<style scoped>
button{
  user-select: none;
  cursor: pointer;
  padding: 8px 12px;
  border: none;
  border-radius: 8px;
  background-color: v-bind(color);
  transition: 0.2s all ease-in-out;
}
button:disabled{ 
  cursor: default;
  background-color: #646464;
}
button:not(:disabled):hover{
  background-color: v-bind(hoverColor);
}
</style>