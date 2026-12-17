<script setup lang="ts">
import { Minus, Square, X, Sparkles } from "lucide-vue-next";
import { getCurrentWindow } from "@tauri-apps/api/window";
const win = getCurrentWindow();
</script>

<template>
  <header data-tauri-drag-region class="h-11 flex items-center px-4 shrink-0 glass border-x-0 border-t-0 rounded-none">
    <div class="flex items-center gap-2 font-semibold tracking-wide">
      <Sparkles class="w-5 h-5 text-accent" /><span>seuuxd launcher</span>
    </div>
    <div class="flex-1" />
    <div class="flex items-center gap-1">
      <button class="title-btn" @click="win.minimize()"><Minus class="w-4 h-4" /></button>
      <button class="title-btn" @click="win.toggleMaximize()"><Square class="w-3.5 h-3.5" /></button>
      <button class="title-btn hover:!bg-red-500/80" @click="win.close()"><X class="w-4 h-4" /></button>
    </div>
  </header>
</template>

<style scoped>
.title-btn { @apply w-9 h-8 grid place-items-center rounded-lg hover:bg-white/10 transition-colors; }
</style>