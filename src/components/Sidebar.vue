<script setup lang="ts">
import { Home, Layers, Package, Terminal, Settings, Feather, UserRound } from "lucide-vue-next";
defineProps<{ modelValue: string }>();
const emit = defineEmits<{ "update:modelValue": [string] }>();
const items = [
  { id: "home", label: "Главная", icon: Home },
  { id: "profiles", label: "Сборки", icon: Layers },
  { id: "accounts", label: "Аккаунты", icon: UserRound },
  { id: "mods", label: "Моды", icon: Package },
  { id: "console", label: "Консоль", icon: Terminal },
  { id: "settings", label: "Настройки", icon: Settings },
];
</script>

<template>
  <aside class="w-[76px] shrink-0 flex flex-col items-center gap-2 py-3 glass bento">
    <div class="w-11 h-11 rounded-2xl bg-accent/20 grid place-items-center mb-3"><Feather class="w-6 h-6 text-accent" /></div>
    <button v-for="item in items" :key="item.id" :title="item.label" class="nav-btn" :class="{ active: modelValue === item.id }" @click="emit('update:modelValue', item.id)">
      <component :is="item.icon" class="w-5 h-5" />
    </button>
  </aside>
</template>

<style scoped>
.nav-btn { @apply w-12 h-12 rounded-2xl grid place-items-center text-muted hover:text-ink hover:bg-white/10 transition-all; }
.nav-btn.active { @apply text-ink bg-accent/20 ring-1 ring-accent/40; }
</style>