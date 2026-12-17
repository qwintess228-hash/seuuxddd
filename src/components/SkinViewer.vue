<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { SkinViewer, IdleAnimation, WalkingAnimation, RunningAnimation } from "skinview3d";
import { Upload, RotateCcw, Shirt } from "lucide-vue-next";

const props = defineProps<{
  skinUrl?: string | null;
  capeUrl?: string | null;
  animation?: "idle" | "walk" | "run";
  width?: number;
  height?: number;
}>();
const emit = defineEmits<{ skinChange: [string]; capeChange: [string] }>();

const host = ref<HTMLDivElement | null>(null);
const canvas = ref<HTMLCanvasElement | null>(null);
const skinInput = ref<HTMLInputElement | null>(null);
const capeInput = ref<HTMLInputElement | null>(null);
const mode = ref(props.animation || "idle");
let viewer: SkinViewer | null = null;
let raf = 0;
let alive = true;
let headTarget = { x: 0, y: 0 };
let observer: ResizeObserver | null = null;

function applyAnimation() {
  if (!viewer) return;
  if (mode.value === "walk") viewer.animation = new WalkingAnimation();
  else if (mode.value === "run") viewer.animation = new RunningAnimation();
  else viewer.animation = new IdleAnimation();
}

async function loadSkin(url?: string | null) {
  if (!viewer || !url) return;
  try { await viewer.loadSkin(url); } catch { /* invalid custom skin */ }
}
async function loadCape(url?: string | null) {
  if (!viewer || !url) return;
  try { await viewer.loadCape(url); } catch { /* cape is optional */ }
}

onMounted(() => {
  if (!canvas.value || !host.value) return;
  viewer = new SkinViewer({
    canvas: canvas.value,
    width: props.width || 320,
    height: props.height || 380,
    skin: props.skinUrl || undefined,
    cape: props.capeUrl || undefined,
  });
  viewer.autoRotate = false;
  viewer.zoom = 0.95;
  viewer.controls.enableRotate = true;
  viewer.controls.enableZoom = true;
  viewer.controls.enablePan = false;
  applyAnimation();

  observer = new ResizeObserver(() => {
    if (!viewer || !host.value) return;
    viewer.setSize(host.value.clientWidth, host.value.clientHeight);
  });
  observer.observe(host.value);

  const animate = () => {
    if (!alive || !viewer) return;
    const head = (viewer.playerObject as any)?.skin?.head;
    if (head?.rotation) {
      head.rotation.y += (headTarget.y - head.rotation.y) * 0.12;
      head.rotation.x += (headTarget.x - head.rotation.x) * 0.12;
    }
    raf = requestAnimationFrame(animate);
  };
  animate();
});

watch(() => props.skinUrl, (url) => void loadSkin(url));
watch(() => props.capeUrl, (url) => void loadCape(url));
watch(() => props.animation, (a) => { mode.value = a || "idle"; applyAnimation(); });

function onMove(event: MouseEvent) {
  if (!host.value) return;
  const rect = host.value.getBoundingClientRect();
  const nx = ((event.clientX - rect.left) / rect.width) * 2 - 1;
  const ny = ((event.clientY - rect.top) / rect.height) * 2 - 1;
  headTarget = { x: Math.max(-0.45, Math.min(0.45, ny * 0.45)), y: Math.max(-0.8, Math.min(0.8, nx * 0.8)) };
}
function resetView() {
  if (viewer) { viewer.camera.position.set(0, 0, 80); viewer.camera.lookAt(0, 0, 0); }
  headTarget = { x: 0, y: 0 };
}

function pick(file: File | undefined, kind: "skin" | "cape") {
  if (!file) return;
  const url = URL.createObjectURL(file);
  if (kind === "skin") { void loadSkin(url); emit("skinChange", url); }
  else { void loadCape(url); emit("capeChange", url); }
}

onBeforeUnmount(() => {
  alive = false; cancelAnimationFrame(raf); observer?.disconnect();
  viewer?.dispose();
  viewer = null;
});
</script>

<template>
  <div ref="host" class="relative w-full h-full min-h-[300px] overflow-hidden rounded-3xl" @mousemove="onMove" @mouseleave="headTarget = { x: 0, y: 0 }">
    <canvas ref="canvas" class="w-full h-full cursor-grab active:cursor-grabbing" />
    <div class="absolute left-3 bottom-3 flex gap-2">
      <button class="skin-btn" title="Загрузить скин" @click="skinInput?.click()"><Upload class="w-4 h-4" /></button>
      <button class="skin-btn" title="Загрузить плащ" @click="capeInput?.click()"><Shirt class="w-4 h-4" /></button>
      <button class="skin-btn" title="Сбросить камеру" @click="resetView"><RotateCcw class="w-4 h-4" /></button>
    </div>
    <div class="absolute right-3 top-3 flex gap-1 rounded-xl bg-black/30 p-1 backdrop-blur">
      <button v-for="m in ['idle','walk','run'] as const" :key="m" class="anim-btn" :class="{ active: mode === m }" @click="mode = m; applyAnimation()">
        {{ m === 'idle' ? 'Стоять' : m === 'walk' ? 'Идти' : 'Бежать' }}
      </button>
    </div>
    <input ref="skinInput" type="file" accept="image/png" class="hidden" @change="pick(($event.target as HTMLInputElement).files?.[0], 'skin')" />
    <input ref="capeInput" type="file" accept="image/png" class="hidden" @change="pick(($event.target as HTMLInputElement).files?.[0], 'cape')" />
  </div>
</template>

<style scoped>
.skin-btn { @apply w-9 h-9 rounded-xl grid place-items-center bg-black/35 backdrop-blur text-white/80 hover:text-white hover:bg-black/55 transition; }
.anim-btn { @apply px-2.5 py-1.5 rounded-lg text-[11px] text-white/60 hover:text-white transition; }
.anim-btn.active { @apply bg-accent text-white; }
</style>
