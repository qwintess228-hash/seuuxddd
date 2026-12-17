<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import TitleBar from "./components/TitleBar.vue";
import Sidebar from "./components/Sidebar.vue";
import HomeView from "./components/HomeView.vue";
import ProfilesView from "./components/ProfilesView.vue";
import AccountsView from "./components/AccountsView.vue";
import ModsView from "./components/ModsView.vue";
import SettingsView from "./components/SettingsView.vue";
import ConsoleView from "./components/ConsoleView.vue";
import BackgroundLayer from "./components/BackgroundLayer.vue";
import ParticleCanvas from "./components/ParticleCanvas.vue";
import { api } from "./api";
import { configureSfx, installSfxListeners } from "./lib/sfx";
import type { Profile, Settings } from "./types";

const tab = ref("home");
const settings = ref<Settings | null>(null);
const profiles = ref<Profile[]>([]);
const activeProfileId = ref("");

function hexToRgb(hex: string) {
  const clean = hex.replace("#", "");
  const full = clean.length === 3 ? clean.split("").map(c => c + c).join("") : clean;
  const n = parseInt(full, 16);
  if (Number.isNaN(n)) return "99 102 241";
  return `${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255}`;
}

function applyVisuals(value: Settings) {
  document.documentElement.className = value.theme;
  document.documentElement.style.setProperty("--accent", hexToRgb(value.accent));
  let style = document.getElementById("custom-user-css") as HTMLStyleElement | null;
  if (!style) {
    style = document.createElement("style");
    style.id = "custom-user-css";
    document.head.appendChild(style);
  }
  style.textContent = value.custom_css || "";
  configureSfx(value.sfx, value.sfx_volume ?? 45);
}

watch(settings, (value) => { if (value) applyVisuals(value); }, { deep: true });

async function refresh() {
  profiles.value = await api.listProfiles();
  if (!activeProfileId.value && profiles.value[0]) activeProfileId.value = profiles.value[0].id;
}
onMounted(async () => {
  settings.value = await api.getSettings();
  if (settings.value) applyVisuals(settings.value);
  installSfxListeners();
  await refresh();
});
</script>

<template>
  <BackgroundLayer v-if="settings" :settings="settings" />
  <ParticleCanvas v-if="settings" :effect="settings.particle_effect || 'snow'" />
  <div class="h-screen w-screen flex flex-col text-ink relative z-[3]">
    <TitleBar />
    <div class="flex-1 flex gap-4 p-4 min-h-0">
      <Sidebar v-model="tab" />
      <main class="flex-1 min-w-0 overflow-auto">
        <HomeView v-if="tab === 'home'" :profile-id="activeProfileId" :profiles="profiles" :active-account-id="settings?.active_account_id" />
        <AccountsView v-else-if="tab === 'accounts'" :active-id="settings?.active_account_id"
          @active="settings && (settings.active_account_id = $event)" />
        <ProfilesView v-else-if="tab === 'profiles'" :profiles="profiles" :active-id="activeProfileId"
          @select="activeProfileId = $event" @refresh="refresh" />
        <ModsView v-else-if="tab === 'mods'" :profile-id="activeProfileId" />
        <ConsoleView v-else-if="tab === 'console'" :profile-id="activeProfileId" />
        <SettingsView v-else-if="tab === 'settings' && settings" :settings="settings" @update="settings = $event" />
      </main>
    </div>
  </div>
</template>
