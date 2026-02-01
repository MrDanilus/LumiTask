<template>
  <RouterView/>
</template>

<script lang="ts" setup>
import { invoke } from '@tauri-apps/api/core';
import { onBeforeMount } from 'vue';
import { isDarkMode } from '@script/darkMode';

onBeforeMount(async () => {
  isDarkMode() ? document.documentElement.classList.add('dark') : '';
  
  await invoke('initialize_db')
    .catch((err) => console.error(err));
})
</script>

<style>
@font-face{
  font-family: "Nunito";
  src: url("@/assets/Nunito.ttf") format("truetype");
  font-weight: 500;
}
@font-face{
  font-family: "Nunito";
  src: url("@/assets/Nunito-Italic.ttf") format("truetype");
  font-weight: 500;
  font-style: italic;
}

*{
  box-sizing: border-box;
  font-family: Nunito, sans-serif;
}
html.dark *:not(svg path){
  /* exclude svg paths */
  color: white
}
:root{
  /* Vars */
  --primary-c: #ffd700;
  --light-c: #f6f6f6;
  --dark-c: #0f0f0f;
  --dark-l-c: #181818;

  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: var(--dark-c);
  background-color: var(--light-c);

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}
:root.dark{
  color: var(--light-c);
  background-color: var(--dark-c);
}

body{
  margin: 0;
}
main{
  height: 100vh;
}

/* Global Classes */
.center-v{
  display: flex;
  flex-direction: column;
  align-items: center;
}
.center-h{
  display: flex;
  flex-direction: column;
  justify-items: center;
}
.center-vh{
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-items: center;
}
</style>