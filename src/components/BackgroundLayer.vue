<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Settings } from "../types";

const props = defineProps<{ settings: Settings }>();
const video = ref<HTMLVideoElement | null>(null);

const src = computed(() => {
  const raw = props.settings.background?.trim();
  if (!raw) return "";
  if (/^(https?:|data:|blob:)/.test(raw)) return raw;
  return convertFileSrc(raw);
});
const isVideo = computed(() => props.settings.background_type === "video");
const filter = computed(() => `blur(${props.settings.blur || 0}px) brightness(${props.settings.brightness || 100}%)`);

watch(() => props.settings.background_volume, (v) => {
  if (video.value) video.value.volume = Math.max(0, Math.min(1, v / 100));
});
function enableAudio() {
  if (!video.value) return;
  video.value.muted = (props.settings.background_volume || 0) === 0;
  video.value.volume = Math.max(0, Math.min(1, (props.settings.background_volume || 0) / 100));
  void video.value.play().catch(() => {});
}

watch(() => src.value, () => {
  if (video.value) { video.value.load(); void video.value.play().catch(() => {}); }
});
</script>

<template>
  <div class="fixed inset-0 -z-10 overflow-hidden bg-surface">
    <template v-if="src">
      <video v-if="isVideo" ref="video" :src="src" autoplay loop playsinline
        class="w-full h-full object-cover scale-105" :style="{ filter }"
        @canplay="enableAudio" />
      <img v-else :src="src" class="w-full h-full object-cover scale-105" :style="{ filter }" />
    </template>
    <div v-else class="w-full h-full bg-[radial-gradient(circle_at_20%_10%,rgba(99,102,241,.22),transparent_45%),radial-gradient(circle_at_80%_90%,rgba(14,165,233,.16),transparent_45%)]" />
    <div class="absolute inset-0 bg-surface/45" />
    <div v-if="settings.vignette" class="absolute inset-0" style="background:radial-gradient(ellipse at center, transparent 45%, rgba(0,0,0,.72) 100%)" />
  </div>
</template>
