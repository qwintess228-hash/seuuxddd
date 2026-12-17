<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { AlertTriangle } from "lucide-vue-next";
import { api } from "../api";
const props = defineProps<{ profileId: string }>();
const lines = ref<string[]>([]); const diagnosis = ref<string[]>([]);
let unlisten: (() => void) | undefined;
onMounted(async () => {
  unlisten = await listen<string>("game-log", (e) => {
    lines.value.push(e.payload);
    if (lines.value.length > 1000) lines.value.shift();
  });
});
onUnmounted(() => unlisten?.());
async function analyze() { diagnosis.value = await api.analyzeCrash(props.profileId); }
</script>

<template>
  <div class="h-full flex flex-col gap-4">
    <div class="glass bento p-4 flex justify-between items-center">
      <h2 class="font-semibold">Живая консоль</h2>
      <button @click="analyze" class="h-9 px-4 rounded-xl bg-amber-500/20 text-amber-300 flex items-center gap-2"><AlertTriangle class="w-4 h-4" />Анализ краша</button>
    </div>
    <div v-if="diagnosis.length" class="glass bento p-4 text-sm space-y-2"><p v-for="d in diagnosis" :key="d" class="text-amber-300">{{ d }}</p></div>
    <pre class="flex-1 glass bento p-4 overflow-auto text-xs font-mono whitespace-pre-wrap text-green-300/90">{{ lines.join('\n') || 'Ожидание запуска игры...' }}</pre>
  </div>
</template>