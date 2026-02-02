<template>
  <main>
    <div class="header">
      <input class="search" v-model="searchQuery"
        size="36" placeholder="Поиск">
      <PlusIcon class="task-new" @click="newTask"/>
    </div>
    <div v-if="!pending">
      <div class="no-tasks" v-if="!tasks.length">
        <p>Добавьте свою первую задачу</p>
        <TextButton @click="newTask" label="Создать задачу"
          color="#008000" hover-color="#009700"
        />
      </div>
      <div v-else class="tasks">
        <div v-if="!searchQuery" v-for="task in tasks">
          <div v-if="'Err' in task">
            <p class="error">
              Не удалось получить задачу<br>Ошибка: 
              <span>`{{ task.Err }}`</span>
            </p>
          </div>
          <div v-else :class="['task', {'completed': task.Ok.completed}]">
            <div class="priority center-vh" 
              @click="toggleTask(task.Ok.id, !task.Ok.completed)">
              <div :style="{'--color': priorityToColor(task.Ok.priority)}" >
                <CheckIcon class="icon"/>
              </div>
            </div>
            <div class="text">
              <p class="name">{{ task.Ok.name }}</p>
              <p class="description">{{ task.Ok.description }}</p>
            </div>
            <EditIcon class="task-edit" @click="editTask(task.Ok)"/>
          </div>
        </div>
        <div v-else v-for="task in results">
          <div :class="['task', {'completed': task.completed}]">
            <div class="priority center-vh" 
              @click="toggleTask(task.id, !task.completed)">
              <div :style="{'--color': priorityToColor(task.priority)}" >
                <CheckIcon class="icon"/>
              </div>
            </div>
            <div class="text">
              <p class="name">{{ task.name }}</p>
              <p class="description">{{ task.description }}</p>
            </div>
            <EditIcon class="task-edit" @click="editTask(task)"/>
          </div>
        </div>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
type Result<T, String> = 
  | { Ok: T } 
  | { Err: String };

import PlusIcon from '@icon/plus.svg?component';
import CheckIcon from '@icon/check.svg?component';
import EditIcon from '@icon/edit.svg?component';
import TextButton from '@/components/TextButton.vue';
import { priorityToColor, Task } from '@script/task';
import { router } from '@/router';

import { invoke } from '@tauri-apps/api/core';
import { onBeforeMount, ref, shallowRef } from 'vue';
import { Index } from 'flexsearch';
import { useFlexSearch } from '@noction/vue-use-flexsearch';

const pending = ref(true);
const tasks = ref<Result<Task, string>[]>([]);
const tasksUnwraped = ref<Task[]>([]);
onBeforeMount(async () => {
  await invoke<Result<Task, string>[]>('list_task')
    .then((res) => { 
      tasks.value = res;
      res.forEach((t) => {
        if ('Ok' in t) {tasksUnwraped.value.push(t.Ok)}
      });

      sortTasks();
      initSearch();

      pending.value = false;
    })
    .catch((err) => console.error(err));
})
function sortTasks() {
  tasks.value = tasks.value
    .map((item, index) => ({ item, index }))
    .sort((a, b) => {
      if ('Err' in a.item || 'Err' in b.item) {
        return a.index - b.index; 
      }
      if (a.item.Ok.completed !== b.item.Ok.completed) {
        return a.item.Ok.completed ? 1 : -1;
      }
      return b.item.Ok.priority - a.item.Ok.priority; 
    })
    .map(obj => obj.item);
}

const searchQuery = ref('');
const index = shallowRef(new Index({ preset: 'match' }));
const { results } = useFlexSearch(searchQuery, index, tasksUnwraped)
function initSearch() {
  tasks.value.forEach(task => {
    if ('Ok' in task) {index.value.add(task.Ok.id, task.Ok.name)}
  })
}

function newTask() {
  localStorage.removeItem('task');
  router.push('/task-manage');
}
async function toggleTask(id: string, completed: boolean) {
  await invoke('toggle_task', {id: id, completed: completed})
    .then(() => {
      tasks.value.filter((t) => {
        if ('Ok' in t && t.Ok.id === id){
          t.Ok.completed = completed
        }
      });
      sortTasks();
    })
    .catch((err) => console.error(err));
}
function editTask(task: Task) {
  localStorage.setItem('task', JSON.stringify(task));
  router.push('/task-manage');
}
</script>

<style scoped>
main{
  padding: 16px;
}

.header{
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 8px;
}
.header .task-new{
  cursor: pointer;
  height: 16px;
  width: 16px;
  color: #00BB00 !important;
}

.search{
  padding: 8px;
  border-radius: 12px;
  border: 1px solid transparent;
}
.search:focus{
  border: 1px solid white;
  outline: none;
}
html.dark .search{
  background-color: rgb(44, 44, 44);
}

.error{ color: red; }
.error span{ font-style: italic; }

.tasks{
  margin-top: 16px;

  display: flex;
  flex-direction: column;
  gap: 4px;
}

.task{
  border-radius: 100px;

  display: grid;
  grid-template-columns: auto 1fr auto;
  justify-content: left;
  
  align-items: center;
}
.task:hover{ background-color: var(--dark-l-c); }
.task:has(> .priority:hover){
  /* prevent if priority mark hovering */
  background-color: transparent;
}

.task .priority{
  user-select: none;

  padding: 12px;
  width: 56px;
  height: 56px;
}
.task .priority div{
  width: 100%;
  height: 100%;

  border: 2px solid var(--color);
  border-radius: 100%;
}
.task.completed .priority div{
  border-color: color-mix(in srgb, var(--color), transparent 60%);
}
.task .priority .icon{
  padding: 2px;

  height: 100%;
  opacity: 0;
  color: #00BB00;
}
.task .priority .icon:hover{ opacity: 0.2; }
.task.completed .priority .icon{ opacity: 1; }

.task .text{ 
  /* prevent text overflow from screen*/
  min-width: 0;
  padding-right: 8px;
}
.task:hover .text{ padding-right: 0; }
.task:has(> .priority:hover) .text{ padding-right: 8px; }
.task .text p{
  margin: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.task .name{ font-size: 18px; }
.task.completed .name{
  text-decoration: line-through;
  color: #696969;
}
.task .description{
  font-size: 12px;
  line-height: 1rem;
  color: #696969;
}

.task .task-edit{
  margin: 12px;

  cursor: pointer;
  height: 24px;
  width: 24px;

  display: none;
}
html.dark .task .task-edit{ color: white; }
.task:hover .task-edit{ display: block; }
.task:has(> .priority:hover) .task-edit{
  /* prevent if priority mark hovering */
  display: none;
}

.no-tasks{
  margin: auto;

  display: flex;
  flex-direction: column;
  align-items: center;
}
.no-tasks p{ font-size: 18px; }
</style>