<template>
  <CloseIcon class="close-button" @click="router.push('/')"/>
  <main class="center-v">
    <p>{{ task.id ? 'Изменение' : 'Добавление' }} задачи</p>
    <form class="center-h" @submit.prevent="submit">
      <TextInput v-model="task.name" placeholder="Название" :cols="32"/>
      <TextInput v-model="task.description" placeholder="Описание" :text-area="true" 
        :cols="48" :rows="5" :font-size="12"/>
      <div class="priority-list">
        <component :is="p" v-for="(p, i) in priorities" 
          :style="{'color': priorityToColor(i)}" 
          :class="['priority', {'selected': task.priority === i}]"
          @click="task.priority = i"/>
      </div>
      <div class="buttons">
        <TextButton v-if="task.id"
          type="button" @click="deleteTask"
          label="Удалить"
          color="#890000" hover-color="#970000"
        />
        <TextButton :disabled="task.name.length === 0"
          :label="task.id ? 'Изменить' : 'Добавить'"
          color="#008000" hover-color="#009700"
        />
      </div>
      <div v-if="task.id" class="timestamps">
        <div><PlusIcon class="icon"/><p>{{ timeStampToLocal(task.created_at, false) }}</p></div>
        <div v-if="task.created_at !== task.updated_at">
          <EditIcon class="icon"/><p>{{ timeStampToLocal(task.updated_at, false) }}</p>
        </div>
      </div>
    </form>
  </main>
</template>

<script setup lang="ts">
import TextButton from '@comp/TextButton.vue';
import TextInput from '@comp/TextInput.vue';
import CloseIcon from '@icon/close.svg?component';
import PlusIcon from '@icon/plus.svg?component';
import EditIcon from '@icon/edit.svg?component';
import P0Icon from '@icon/task/p-0.svg?component';
import P1Icon from '@icon/task/p-1.svg?component';
import P2Icon from '@icon/task/p-2.svg?component';
import P3Icon from '@icon/task/p-3.svg?component';
import P4Icon from '@icon/task/p-4.svg?component';
import { priorityToColor, Task } from '@script/task';
import { timeStampToLocal } from '@script/timestamp';
import { router } from '@/router';

import { invoke } from '@tauri-apps/api/core';
import { onBeforeMount, ref } from 'vue'; 
import type { Ref } from 'vue';

const priorities = [P0Icon, P1Icon, P2Icon, P3Icon, P4Icon] as const;

const task: Ref<Task> = ref({
  id: '',
  completed: false,
  name: '',
  description: '',
  priority: 0,
  created_at: '',
  updated_at: ''
})

onBeforeMount(() => {
  const ls_task = localStorage.getItem('task');
  if (ls_task) {
    const json_task = JSON.parse(ls_task);
    if (json_task) {
      task.value = json_task;
    }
  }
});
async function deleteTask() {
  await invoke('delete_task', {
    id: task.value.id
  })
    .then(() => router.push('/'))
    .catch((err) => console.error(err))
}
async function submit() {
  if (task.value.id) {
    await invoke('edit_task', {
      id: task.value.id,
      name: task.value.name, 
      description: task.value.description,
      priority: task.value.priority
    })
      .then(() => router.push('/'))
      .catch((err) => console.error(err))
  } else {
    await invoke('create_task', {
      name: task.value.name, 
      description: task.value.description,
      priority: task.value.priority
    })
      .then(() => router.push('/'))
      .catch((err) => console.error(err))
  }
}
</script>

<style scoped>
.close-button{
  cursor: pointer;
  position: absolute;
  top: 16px;
  left: 16px;

  width: 16px;
  height: 16px;
}
html.dark .close-button{
  color: white;
}

p{ user-select: none; }

form{
  margin: auto;
  display: grid;
  gap: 8px;
}

.priority-list{
  margin: 12px auto;
  display: flex;
}
.priority-list .priority{
  padding: 8px;
  cursor: pointer;
  width: 42px;
  height: 42px;
}
.priority-list .priority :deep(path){
  color: rgba(128, 128, 128, 0.5);
}
.priority-list .priority.selected :deep(path){
  color: currentColor;
}

.buttons{
  display: flex;
  gap: 8px;
}

.timestamps{
  margin-top: 8px;
  display: flex;
  flex-direction: column;
}
.timestamps div{
  display: flex;
  gap: 8px;
  opacity: 0.4;
}
.timestamps div .icon{
  width: 16px;
}
.timestamps div p{
  margin: 0;
  font-size: 14px;
}
</style>