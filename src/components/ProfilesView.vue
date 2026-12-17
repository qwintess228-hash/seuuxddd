<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { Plus, Trash2, Check, Loader2, Box, Layers, Hammer, Zap } from "lucide-vue-next";
import { api } from "../api";
import type { Profile } from "../types";

const props = defineProps<{ profiles: Profile[]; activeId: string }>();
const emit = defineEmits<{ select: [string]; refresh: [] }>();

const name = ref("");
const version = ref("1.21.4");
const loader = ref("vanilla");
const loaderVersion = ref("");
const available = ref<{ version: string; stable: boolean }[]>([]);
const loadingVersions = ref(false);
const installing = ref(false);
const message = ref("");

const loaders = [
  { id: "vanilla", name: "Vanilla", icon: Box },
  { id: "fabric", name: "Fabric", icon: Layers },
  { id: "quilt", name: "Quilt", icon: Zap },
  { id: "forge", name: "Forge", icon: Hammer },
  { id: "neoforge", name: "NeoForge", icon: Loader2 },
];

async function fetchLoaderVersions() {
  loaderVersion.value = "";
  available.value = [];
  if (loader.value === "vanilla") return;
  loadingVersions.value = true; message.value = "";
  try {
    available.value = await api.loaderVersions(version.value, loader.value);
    if (available.value.length) loaderVersion.value = available.value[0].version;
    else message.value = `Для ${version.value} нет версий ${loader.value}`;
  } catch (e: any) { message.value = String(e); }
  finally { loadingVersions.value = false; }
}
watch([version, loader], fetchLoaderVersions);
onMounted(fetchLoaderVersions);

async function create() {
  if (!name.value.trim()) return;
  message.value = "";
  const profile: Profile = {
    id: crypto.randomUUID(), name: name.value, game_version: version.value, loader: loader.value,
    loader_version: loader.value === "vanilla" ? null : loaderVersion.value,
    installed_version_id: null, java_path: null, memory_mb: 4096,
    jvm_args: "-XX:+UseG1GC -XX:+ParallelRefProcEnabled", created_at: new Date().toISOString(),
    background: null, accent: null
  };
  try {
    const created = await api.createProfile(profile);
    if (loader.value !== "vanilla") {
      installing.value = true;
      message.value = `Установка ${loader.value} ${loaderVersion.value}...`;
      await api.installLoader(created.id, version.value, loader.value, loaderVersion.value);
      message.value = `${loader.value} установлен`;
    }
    name.value = "";
    emit("refresh");
  } catch (e: any) { message.value = String(e); }
  finally { installing.value = false; }
}
async function remove(id: string) { await api.deleteProfile(id); emit("refresh"); }
</script>

<template>
  <div class="space-y-4">
    <div class="glass bento p-5 space-y-5">
      <div class="flex gap-3 items-end">
        <label class="flex-1 text-sm">Название<input v-model="name" class="input" placeholder="Моя сборка" /></label>
        <label class="text-sm">Версия Minecraft<input v-model="version" class="input w-36" /></label>
        <label class="text-sm">Версия загрузчика
          <select v-model="loaderVersion" class="input w-52" :disabled="loader === 'vanilla' || loadingVersions">
            <option v-if="loader === 'vanilla'" value="">Vanilla</option>
            <option v-for="v in available" :key="v.version" :value="v.version">{{ v.version }}{{ v.stable ? ' · stable' : '' }}</option>
          </select>
        </label>
        <button @click="create" :disabled="installing || (loader !== 'vanilla' && !loaderVersion)" class="h-10 px-4 rounded-xl bg-accent flex items-center gap-2 disabled:opacity-50">
          <Loader2 v-if="installing" class="w-4 h-4 animate-spin" /><Plus v-else class="w-4 h-4" />{{ installing ? 'Установка...' : 'Создать' }}
        </button>
      </div>
      <div class="grid grid-cols-5 gap-2">
        <button v-for="l in loaders" :key="l.id" @click="loader = l.id" class="loader-card" :class="{ active: loader === l.id }">
          <component :is="l.icon" class="w-5 h-5" /><span>{{ l.name }}</span>
        </button>
      </div>
      <p v-if="message" class="text-sm text-muted">{{ message }}</p>
    </div>

    <div class="grid grid-cols-2 gap-4">
      <article v-for="p in profiles" :key="p.id" class="glass bento p-5 spring cursor-pointer" :class="{ 'ring-2 ring-accent': p.id === activeId }" @click="emit('select', p.id)">
        <div class="flex justify-between items-start">
          <div><h3 class="text-lg font-semibold">{{ p.name }}</h3><p class="text-sm text-muted">{{ p.game_version }} · {{ p.loader }}<span v-if="p.loader_version"> {{ p.loader_version }}</span></p></div>
          <Check v-if="p.id === activeId" class="w-5 h-5 text-accent" />
        </div>
        <div class="flex justify-between items-center mt-6">
          <span class="text-xs" :class="p.installed_version_id || p.loader === 'vanilla' ? 'text-green-400' : 'text-amber-400'">
            {{ p.installed_version_id ? 'Готово: ' + p.installed_version_id : (p.loader === 'vanilla' ? 'Vanilla' : 'Требуется установка') }}
          </span>
          <button @click.stop="remove(p.id)" class="p-2 rounded-lg hover:bg-red-500/20 text-red-400"><Trash2 class="w-4 h-4" /></button>
        </div>
      </article>
    </div>
  </div>
</template>

<style scoped>
.input { @apply mt-1 w-full h-10 px-3 rounded-xl bg-black/20 border border-edge/60 outline-none focus:border-accent; }
.loader-card { @apply h-16 rounded-2xl bg-white/5 border border-edge/40 flex flex-col items-center justify-center gap-1 text-xs text-muted hover:text-ink hover:bg-white/10 transition; }
.loader-card.active { @apply border-accent/60 bg-accent/15 text-ink ring-1 ring-accent/40; }
</style>
