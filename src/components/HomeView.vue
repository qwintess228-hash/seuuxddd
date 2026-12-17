<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Play, FolderOpen, Cpu, MemoryStick, ShieldCheck, Boxes } from "lucide-vue-next";
import { api } from "../api";
import SkinViewer from "./SkinViewer.vue";
import type { Profile } from "../types";

const props = defineProps<{ profileId: string; profiles: Profile[]; activeAccountId?: string }>();
const accounts = ref<any[]>([]);
const activeAccount = computed(() => accounts.value.find(a => a.id === props.activeAccountId) || accounts.value[0]);
const skinUrl = computed(() => {
  const p = activeAccount.value?.skin_path;
  return p ? convertFileSrc(p) : "https://minotar.net/skin/Steve.png";
});
const playerName = computed(() => activeAccount.value?.username || "Steve");
onMounted(async () => { accounts.value = await api.listAccounts(); });
const launching = ref(false); const error = ref("");
const profile = computed(() => props.profiles.find(p => p.id === props.profileId));

async function launch() {
  if (!profile.value) return;
  launching.value = true; error.value = "";
  try { await api.launch(profile.value.id); }
  catch (e: any) { error.value = String(e); }
  finally { launching.value = false; }
}
</script>

<template>
  <div class="grid grid-cols-12 gap-4 h-full">
    <section class="col-span-8 glass bento p-7 relative overflow-hidden min-h-[330px]">
      <div class="absolute -right-24 -top-24 w-80 h-80 rounded-full bg-accent/25 blur-3xl" />
      <p class="text-muted text-sm mb-2">Активная сборка</p>
      <h1 class="text-4xl font-bold tracking-tight">{{ profile?.name || "Создайте первую сборку" }}</h1>
      <p class="text-muted mt-2">{{ profile?.game_version }} · {{ profile?.loader || "Vanilla" }}</p>
      <div class="flex gap-3 mt-8">
        <button :disabled="!profile || launching" @click="launch" class="h-12 px-7 rounded-2xl bg-accent text-white font-semibold flex items-center gap-2 disabled:opacity-50 spring">
          <Play class="w-5 h-5" /> {{ launching ? "Запуск..." : "Играть" }}
        </button>
        <button v-if="profile" @click="api.openFolder(profile.id)" class="h-12 px-5 rounded-2xl bg-white/10 hover:bg-white/15 flex items-center gap-2 transition"><FolderOpen class="w-5 h-5" /> Папка</button>
      </div>
      <p v-if="error" class="mt-4 text-sm text-red-400">{{ error }}</p>
    </section>
    <section class="col-span-4 glass bento p-2 relative min-h-[360px]">
      <SkinViewer :skin-url="skinUrl" animation="idle" />
      <div class="absolute bottom-2 right-4 text-right pointer-events-none">
        <p class="font-semibold">{{ playerName }}</p><p class="text-[10px] text-muted">HD Skin · Local skin ready</p>
      </div>
    </section>
    <section class="col-span-4 glass bento p-5"><Cpu class="w-5 h-5 text-accent mb-3" /><p class="text-sm text-muted">Процессор</p><p class="font-semibold">Автоопределение</p></section>
    <section class="col-span-4 glass bento p-5"><MemoryStick class="w-5 h-5 text-accent mb-3" /><p class="text-sm text-muted">Память</p><p class="font-semibold">{{ profile?.memory_mb || 4096 }} MB</p></section>
    <section class="col-span-4 glass bento p-5"><ShieldCheck class="w-5 h-5 text-accent mb-3" /><p class="text-sm text-muted">Целостность</p><p class="font-semibold">SHA-1 проверка</p></section>
    <section class="col-span-12 glass bento p-5 flex items-center gap-4"><Boxes class="w-6 h-6 text-accent" /><div><p class="font-semibold">Smart Crash Doctor</p><p class="text-sm text-muted">Автоматический разбор вылетов и конфликтов модов</p></div></section>
  </div>
</template>