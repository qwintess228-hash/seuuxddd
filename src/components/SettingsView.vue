<script setup lang="ts">
import { ref, watch } from "vue";
import { Moon, Sun, Monitor, Save, Download, Upload, FileImage, Sparkles, Volume2, Palette, Code2 } from "lucide-vue-next";
import { open, save } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import CustomCssEditor from "./CustomCssEditor.vue";
import type { Settings } from "../types";

const props = defineProps<{ settings: Settings }>();
const emit = defineEmits<{ update: [Settings] }>();
const s = ref<Settings>({ ...props.settings });
const saved = ref(false);
const tab = ref("appearance");
const message = ref("");

watch(s, () => emit("update", { ...s.value }), { deep: true });

function applyTheme(theme: string) { s.value.theme = theme; }
async function saveSettings() {
  await api.saveSettings(s.value);
  saved.value = true; message.value = "Настройки сохранены";
  setTimeout(() => saved.value = false, 1500);
}

async function pickBackground() {
  const path = await open({ multiple: false, filters: [{ name: "Медиа", extensions: ["png", "jpg", "jpeg", "webp", "gif", "mp4", "webm"] }] });
  if (typeof path !== "string") return;
  s.value.background = path;
  s.value.background_type = /\.(mp4|webm)$/i.test(path) ? "video" : "image";
}

async function exportTheme() {
  const path = await save({ defaultPath: "seuuxd-theme.ltheme", filters: [{ name: "seuuxd launcher Theme", extensions: ["ltheme"] }] });
  if (!path) return;
  try { await api.exportTheme(path, s.value, s.value.custom_css); message.value = "Тема экспортирована в .ltheme"; }
  catch (e: any) { message.value = String(e); }
}
async function importTheme() {
  const path = await open({ multiple: false, filters: [{ name: "seuuxd launcher Theme", extensions: ["ltheme"] }] });
  if (typeof path !== "string") return;
  try {
    const bundle = await api.importTheme(path);
    s.value = { ...s.value, ...bundle.settings, custom_css: bundle.css };
    message.value = "Тема импортирована и применена";
  } catch (e: any) { message.value = String(e); }
}
</script>

<template>
  <div class="space-y-4">
    <div class="glass bento p-2 flex gap-1">
      <button v-for="t in [
        {id:'appearance',label:'Оформление',icon:Palette},
        {id:'background',label:'Фон и частицы',icon:Sparkles},
        {id:'css',label:'Custom CSS',icon:Code2},
        {id:'sound',label:'Звук',icon:Volume2}
      ]" :key="t.id" class="settings-tab" :class="{ active: tab === t.id }" @click="tab = t.id">
        <component :is="t.icon" class="w-4 h-4" />{{ t.label }}
      </button>
    </div>

    <section v-if="tab === 'appearance'" class="grid grid-cols-12 gap-4">
      <div class="col-span-7 glass bento p-6 space-y-5">
        <h2 class="text-xl font-semibold">Тема и акцент</h2>
        <div class="flex gap-3">
          <button @click="applyTheme('light')" class="theme-btn" :class="{ active: s.theme === 'light' }"><Sun class="w-4 h-4" />Светлая</button>
          <button @click="applyTheme('dark')" class="theme-btn" :class="{ active: s.theme === 'dark' }"><Moon class="w-4 h-4" />Тёмная</button>
          <button @click="applyTheme('oled')" class="theme-btn" :class="{ active: s.theme === 'oled' }"><Monitor class="w-4 h-4" />OLED</button>
        </div>
        <label class="block text-sm">Акцентный цвет<input v-model="s.accent" type="color" class="mt-2 h-12 w-full rounded-xl bg-transparent" /></label>
        <label class="flex items-center gap-3 text-sm"><input v-model="s.vignette" type="checkbox" /> Виньетка поверх фона</label>
        <label class="flex items-center gap-3 text-sm"><input v-model="s.sfx" type="checkbox" /> Звуковые эффекты интерфейса</label>
      </div>
      <div class="col-span-5 glass bento p-6 flex flex-col justify-between">
        <div><h2 class="text-xl font-semibold mb-2">Темы .ltheme</h2><p class="text-sm text-muted">Экспорт включает JSON настроек, Custom CSS и выбранный фон.</p></div>
        <div class="space-y-2">
          <button @click="exportTheme" class="wide-btn"><Download class="w-4 h-4" />Экспорт темы</button>
          <button @click="importTheme" class="wide-btn"><Upload class="w-4 h-4" />Импорт темы</button>
        </div>
      </div>
    </section>

    <section v-else-if="tab === 'background'" class="grid grid-cols-12 gap-4">
      <div class="col-span-7 glass bento p-6 space-y-5">
        <h2 class="text-xl font-semibold">Живой фон</h2>
        <label class="block text-sm">Путь или URL
          <div class="flex gap-2 mt-2"><input v-model="s.background" class="input !mt-0 flex-1" placeholder="C:\wallpapers\bg.mp4" /><button @click="pickBackground" class="h-10 px-3 rounded-xl bg-white/10"><FileImage class="w-4 h-4" /></button></div>
        </label>
        <label class="block text-sm">Тип
          <select v-model="s.background_type" class="input"><option value="none">Без фона</option><option value="image">Изображение / GIF</option><option value="video">Видео MP4 / WEBM</option></select>
        </label>
        <label class="block text-sm">Размытие: {{ s.blur }}px<input v-model.number="s.blur" type="range" min="0" max="40" class="w-full" /></label>
        <label class="block text-sm">Яркость: {{ s.brightness }}%<input v-model.number="s.brightness" type="range" min="10" max="100" class="w-full" /></label>
        <label class="block text-sm">Громкость видео: {{ s.background_volume }}%<input v-model.number="s.background_volume" type="range" min="0" max="100" class="w-full" /></label>
      </div>
      <div class="col-span-5 glass bento p-6 space-y-4">
        <h2 class="text-xl font-semibold">Canvas-частицы</h2>
        <label v-for="p in [{id:'none',n:'Выключено'},{id:'snow',n:'Падающий снег'},{id:'sparks',n:'Летящие искры'},{id:'network',n:'Нейросеть за курсором'}]" :key="p.id" class="particle-row" :class="{ active: s.particle_effect === p.id }">
          <input v-model="s.particle_effect" type="radio" :value="p.id" /><span>{{ p.n }}</span>
        </label>
        <p class="text-xs text-muted">Частицы рисуются на отдельном Canvas и не блокируют клики по интерфейсу.</p>
      </div>
    </section>

    <section v-else-if="tab === 'css'" class="glass bento p-6 space-y-4">
      <div class="flex items-center justify-between">
        <div><h2 class="text-xl font-semibold">Live Custom CSS</h2><p class="text-sm text-muted">Стили применяются мгновенно через &lt;style id="custom-user-css"&gt;.</p></div>
        <button @click="s.custom_css = ''" class="h-9 px-3 rounded-xl bg-white/10 text-sm">Сбросить</button>
      </div>
      <CustomCssEditor v-model="s.custom_css" />
    </section>

    <section v-else class="grid grid-cols-12 gap-4">
      <div class="col-span-7 glass bento p-6 space-y-5">
        <h2 class="text-xl font-semibold">UI SFX</h2>
        <label class="flex items-center gap-3 text-sm"><input v-model="s.sfx" type="checkbox" /> Включить звуковые эффекты</label>
        <label class="block text-sm">Громкость: {{ s.sfx_volume }}%<input v-model.number="s.sfx_volume" type="range" min="0" max="100" class="w-full" /></label>
        <p class="text-sm text-muted">Клик, наведение, уведомление и запуск игры генерируются Web Audio API без внешних файлов.</p>
      </div>
      <div class="col-span-5 glass bento p-6 space-y-4">
        <h2 class="text-xl font-semibold">Java, память и сервер</h2>
        <label class="block text-sm">Путь к Java<input v-model="s.java_path" class="input" placeholder="Автоопределение" /></label>
        <label class="block text-sm">ОЗУ (MB)<input v-model.number="s.memory_mb" type="number" class="input" /></label>
        <div class="grid grid-cols-3 gap-3">
          <label class="col-span-2 block text-sm">Быстрый вход: IP сервера<input v-model="s.server_ip" class="input" placeholder="play.example.com" /></label>
          <label class="block text-sm">Порт<input v-model.number="s.server_port" type="number" min="1" max="65535" class="input" /></label>
        </div>
        <p class="text-xs text-muted">Если IP указан, при запуске будут добавлены аргументы <code>--server</code> и <code>--port</code>.</p>
      </div>
    </section>

    <div class="flex items-center gap-4">
      <button @click="saveSettings" class="h-11 px-6 rounded-xl bg-accent flex items-center gap-2"><Save class="w-4 h-4" />{{ saved ? 'Сохранено' : 'Сохранить настройки' }}</button>
      <span v-if="message" class="text-sm text-muted">{{ message }}</span>
    </div>
  </div>
</template>

<style scoped>
.input { @apply mt-2 w-full h-10 px-3 rounded-xl bg-black/20 border border-edge/60 outline-none focus:border-accent; }
.theme-btn { @apply h-10 px-4 rounded-xl bg-white/5 border border-edge/50 flex items-center gap-2 text-sm; }
.theme-btn.active { @apply ring-2 ring-accent bg-accent/15; }
.settings-tab { @apply h-10 px-4 rounded-xl flex items-center gap-2 text-sm text-muted hover:text-ink transition; }
.settings-tab.active { @apply bg-accent/20 text-ink ring-1 ring-accent/40; }
.wide-btn { @apply w-full h-11 px-4 rounded-xl bg-white/10 hover:bg-white/15 flex items-center justify-center gap-2; }
.particle-row { @apply flex items-center gap-3 p-3 rounded-xl border border-transparent bg-white/5 cursor-pointer; }
.particle-row.active { @apply border-accent/50 bg-accent/15; }
</style>
