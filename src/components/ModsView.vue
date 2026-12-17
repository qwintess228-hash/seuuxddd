<script setup lang="ts">
import { ref } from "vue";
import { Search, Download } from "lucide-vue-next";
import { api } from "../api";
const props = defineProps<{ profileId: string }>();
const query = ref(""); const results = ref<any[]>([]); const msg = ref("");
async function search() {
  try { results.value = await api.searchMods(query.value, "1.21.4", "fabric"); }
  catch (e: any) { msg.value = String(e); }
}
async function install(project: any) {
  const version = project.versions?.[0];
  if (!version) return;
  try { await api.installMod(project.project_id, version.id, props.profileId); msg.value = "Установлен " + project.title; }
  catch (e: any) { msg.value = String(e); }
}
</script>

<template>
  <div class="space-y-4">
    <div class="glass bento p-4 flex gap-3">
      <input v-model="query" @keyup.enter="search" class="flex-1 h-11 px-4 rounded-xl bg-black/20 border border-edge/60 outline-none" placeholder="Поиск модов на Modrinth..." />
      <button @click="search" class="h-11 px-5 rounded-xl bg-accent flex items-center gap-2"><Search class="w-4 h-4" />Найти</button>
    </div>
    <p v-if="msg" class="text-sm text-muted">{{ msg }}</p>
    <div class="grid grid-cols-2 gap-4">
      <article v-for="m in results" :key="m.project_id" class="glass bento p-5">
        <div class="flex gap-4">
          <img v-if="m.icon_url" :src="m.icon_url" class="w-14 h-14 rounded-xl" />
          <div class="min-w-0"><h3 class="font-semibold truncate">{{ m.title }}</h3><p class="text-sm text-muted line-clamp-2">{{ m.description }}</p></div>
        </div>
        <button @click="install(m)" class="mt-4 h-9 px-4 rounded-xl bg-white/10 hover:bg-white/15 flex items-center gap-2 text-sm"><Download class="w-4 h-4" />Установить</button>
      </article>
    </div>
  </div>
</template>