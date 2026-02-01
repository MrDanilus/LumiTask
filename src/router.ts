import { createMemoryHistory, createRouter } from 'vue-router'

import ListView from './views/List.vue'
import ManageTaskView from './views/ManageTask.vue'

const routes = [
  { path: '/', component: ListView },
  { path: '/task-manage', component: ManageTaskView }
]

export const router = createRouter({
  history: createMemoryHistory(),
  routes,
})