<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { User, Plus, Trash2, RefreshCw, Check, Shield, X, ExternalLink, Image } from "lucide-vue-next";
import { open } from "@tauri-apps/plugin-dialog";
import { open as openUrl } from "@tauri-apps/plugin-shell";
import { convertFileSrc } from "@tauri-apps/api/core";
import { api } from "../api";
import SkinViewer from "./SkinViewer.vue";
import type { Account } from "../types";

const props = defineProps<{ activeId?: string }>();
const emit = defineEmits<{ active: [string] }>();
const accounts = ref<Account[]>([]);
const selectedId = ref("");
const busy = ref("");
const error = ref("");
const mode = ref<"list" | "offline" | "elyby">("list");
const offlineName = ref("");
const elyServer = ref("https://authlib.ely.by");
const elyUser = ref("");
const elyPass = ref("");

const msOpen = ref(false);
const msInfo = ref<any>(null);
const msPolling = ref(false);
let pollTimer: number | undefined;
let stopPolling = false;

const active = computed(() => accounts.value.find(a => a.id === props.activeId));
const selected = computed(() => accounts.value.find(a => a.id === selectedId.value) || active.value || accounts.value[0]);
const skinUrl = computed(() => {
  const p = selected.value?.skin_path;
  if (!p) return "https://minotar.net/skin/Steve.png";
  return /^(https?:|blob:|data:)/.test(p) ? p : convertFileSrc(p);
});

async function load() {
  accounts.value = await api.listAccounts();
  if (!selectedId.value && accounts.value[0]) selectedId.value = accounts.value[0].id;
}
onMounted(load);
onBeforeUnmount(() => { stopPolling = true; if (pollTimer) clearTimeout(pollTimer); });

async function startMicrosoft() {
  error.value = ""; busy.value = "microsoft";
  try {
    msInfo.value = await api.beginMicrosoftLogin();
    msOpen.value = true; msPolling.value = true; stopPolling = false;
    schedulePoll();
  } catch (e: any) { error.value = String(e); }
  finally { busy.value = ""; }
}
function schedulePoll() {
  if (stopPolling || !msInfo.value) return;
  pollTimer = window.setTimeout(pollOnce, Math.max(3, msInfo.value.interval || 5) * 1000);
}
async function pollOnce() {
  if (stopPolling) return;
  try {
    const account = await api.pollMicrosoftLogin(msInfo.value.device_code);
    if (account) {
      msPolling.value = false; msOpen.value = false; msInfo.value = null;
      await load(); selectedId.value = account.id; emit("active", account.id);
      return;
    }
    schedulePoll();
  } catch (e: any) {
    msPolling.value = false; error.value = String(e);
  }
}
async function openMsLink() {
  if (msInfo.value) await openUrl(msInfo.value.verification_uri);
}
function closeMicrosoft() { stopPolling = true; msOpen.value = false; msPolling.value = false; if (pollTimer) clearTimeout(pollTimer); }

async function addOffline() {
  if (!offlineName.value.trim()) return;
  busy.value = "offline"; error.value = "";
  try {
    const account = await api.addOfflineAccount(offlineName.value.trim());
    await load(); selectedId.value = account.id; mode.value = "list"; offlineName.value = "";
  } catch (e: any) { error.value = String(e); } finally { busy.value = ""; }
}

async function loginEly() {
  if (!elyUser.value || !elyPass.value) return;
  busy.value = "ely"; error.value = "";
  try {
    const account = await api.loginYggdrasil(elyServer.value, elyUser.value, elyPass.value);
    await load(); selectedId.value = account.id; mode.value = "list"; elyPass.value = "";
    emit("active", account.id);
  } catch (e: any) { error.value = String(e); } finally { busy.value = ""; }
}

async function chooseSkin() {
  const account = selected.value;
  if (!account) return;
  const path = await open({ multiple: false, filters: [{ name: "Minecraft Skin", extensions: ["png"] }] });
  if (typeof path !== "string") return;
  try { await api.updateAccountSkin(account.id, path); await load(); }
  catch (e: any) { error.value = String(e); }
}

async function chooseActive(account: Account) {
  await api.setActiveAccount(account.id); selectedId.value = account.id; emit("active", account.id);
}
async function remove(account: Account) {
  await api.removeAccount(account.id); await load();
}
</script>

<template>
  <div class="grid grid-cols-12 gap-4 h-full">
    <section class="col-span-7 glass bento p-5 space-y-4">
      <div class="flex items-center justify-between">
        <h2 class="text-xl font-semibold">Аккаунты</h2>
        <div class="flex gap-2">
          <button class="action-btn" @click="mode = 'offline'"><User class="w-4 h-4" />Оффлайн</button>
          <button class="action-btn" @click="mode = 'elyby'"><Shield class="w-4 h-4" />Ely.by</button>
          <button class="action-btn accent" :disabled="busy === 'microsoft'" @click="startMicrosoft"><Plus class="w-4 h-4" />Microsoft</button>
        </div>
      </div>

      <div v-if="mode === 'offline'" class="glass bento p-4 flex gap-3 items-end">
        <label class="flex-1 text-sm">Никнейм<input v-model="offlineName" class="input" placeholder="Steve" /></label>
        <button class="h-10 px-4 rounded-xl bg-accent flex items-center gap-2" @click="addOffline"><Plus class="w-4 h-4" />Добавить</button>
        <button class="h-10 px-3 rounded-xl bg-white/10" @click="mode = 'list'"><X class="w-4 h-4" /></button>
      </div>

      <div v-if="mode === 'elyby'" class="glass bento p-4 space-y-3">
        <label class="block text-sm">API сервер<input v-model="elyServer" class="input" placeholder="https://authlib.ely.by" /></label>
        <div class="flex gap-3">
          <label class="flex-1 text-sm">Логин / Email<input v-model="elyUser" class="input" /></label>
          <label class="flex-1 text-sm">Пароль<input v-model="elyPass" type="password" class="input" /></label>
          <button class="h-10 px-4 rounded-xl bg-accent self-end" @click="loginEly">Войти</button>
          <button class="h-10 px-3 rounded-xl bg-white/10 self-end" @click="mode = 'list'"><X class="w-4 h-4" /></button>
        </div>
      </div>

      <p v-if="error" class="text-sm text-red-400">{{ error }}</p>

      <div class="space-y-2">
        <article v-for="a in accounts" :key="a.id" class="account-row" :class="{ active: a.id === activeId }" @click="selectedId = a.id">
          <div class="w-10 h-10 rounded-xl bg-accent/20 grid place-items-center"><User class="w-5 h-5 text-accent" /></div>
          <div class="flex-1 min-w-0">
            <p class="font-semibold truncate">{{ a.username }}</p>
            <p class="text-xs text-muted">{{ a.kind === 'microsoft' ? 'Microsoft' : a.kind === 'yggdrasil' ? (a.server_url || 'Yggdrasil') : 'Оффлайн' }}</p>
          </div>
          <Check v-if="a.id === activeId" class="w-5 h-5 text-accent" />
          <button v-if="a.kind === 'microsoft'" class="icon-btn" title="Обновить токен" @click.stop="api.refreshAccount(a.id).then(load)"><RefreshCw class="w-4 h-4" /></button>
          <button class="icon-btn" title="Выбрать" @click.stop="chooseActive(a)"><Check class="w-4 h-4" /></button>
          <button class="icon-btn danger" title="Удалить" @click.stop="remove(a)"><Trash2 class="w-4 h-4" /></button>
        </article>
        <p v-if="!accounts.length" class="text-sm text-muted p-4">Нет аккаунтов. Добавьте Microsoft, Ely.by или оффлайн-профиль.</p>
      </div>
    </section>

    <section class="col-span-5 glass bento p-3 relative min-h-[420px]">
      <SkinViewer v-if="selected" :skin-url="skinUrl" animation="idle" />
      <div v-if="selected" class="absolute left-5 bottom-5 right-5 flex items-center justify-between">
        <div><p class="font-semibold">{{ selected.username }}</p><p class="text-xs text-muted">{{ selected.kind }}</p></div>
        <button v-if="selected.kind === 'offline'" class="h-9 px-3 rounded-xl bg-white/10 flex items-center gap-2 text-sm" @click="chooseSkin"><Image class="w-4 h-4" />Скин</button>
      </div>
    </section>

    <div v-if="msOpen && msInfo" class="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm grid place-items-center p-6">
      <div class="glass bento max-w-lg w-full p-7 space-y-5 relative">
        <button class="absolute right-4 top-4 icon-btn" @click="closeMicrosoft"><X class="w-5 h-5" /></button>
        <h3 class="text-2xl font-bold">Вход через Microsoft</h3>
        <p class="text-sm text-muted">Откройте страницу, введите код и подтвердите вход. Окно обновится автоматически.</p>
        <button @click="openMsLink" class="w-full flex items-center justify-center gap-2 h-11 rounded-xl bg-white/10 hover:bg-white/15"><ExternalLink class="w-4 h-4" />{{ msInfo.verification_uri }}</button>
        <div class="text-center py-3 rounded-2xl bg-accent/15 border border-accent/30">
          <p class="text-xs text-muted mb-1">Код устройства</p>
          <p class="text-4xl font-mono font-bold tracking-[0.2em]">{{ msInfo.user_code }}</p>
        </div>
        <div class="flex items-center gap-3 text-sm text-muted"><RefreshCw class="w-4 h-4 animate-spin" v-if="msPolling" /><span>{{ msPolling ? 'Ожидание подтверждения...' : 'Остановлено' }}</span></div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.input { @apply mt-1 w-full h-10 px-3 rounded-xl bg-black/20 border border-edge/60 outline-none focus:border-accent; }
.action-btn { @apply h-9 px-3 rounded-xl bg-white/10 hover:bg-white/15 flex items-center gap-2 text-sm; }
.action-btn.accent { @apply bg-accent text-white; }
.account-row { @apply flex items-center gap-3 p-3 rounded-2xl bg-white/5 border border-transparent cursor-pointer hover:bg-white/10 transition; }
.account-row.active { @apply border-accent/50 bg-accent/10; }
.icon-btn { @apply w-8 h-8 rounded-lg grid place-items-center hover:bg-white/10 text-muted; }
.icon-btn.danger { @apply hover:bg-red-500/20 hover:text-red-400; }
</style>
