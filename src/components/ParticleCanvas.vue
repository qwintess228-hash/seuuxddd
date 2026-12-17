<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";

const props = defineProps<{ effect: string }>();
const canvas = ref<HTMLCanvasElement | null>(null);
let raf = 0;
let stop = false;
let mouse = { x: -9999, y: -9999 };
let cleanupResize: (() => void) | null = null;

type P = { x: number; y: number; vx: number; vy: number; r: number; a: number };

function start() {
  const el = canvas.value;
  if (!el) return;
  const ctx = el.getContext("2d");
  if (!ctx) return;
  let w = 0, h = 0, dpr = Math.min(window.devicePixelRatio || 1, 2);
  let particles: P[] = [];
  const network = props.effect === "network";

  const resize = () => {
    w = el.clientWidth; h = el.clientHeight;
    el.width = Math.floor(w * dpr); el.height = Math.floor(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const count = Math.min(180, Math.max(45, Math.floor((w * h) / 16000)));
    particles = Array.from({ length: count }, () => ({
      x: Math.random() * w, y: Math.random() * h,
      vx: (Math.random() - 0.5) * 0.35, vy: (Math.random() - 0.5) * 0.35,
      r: network ? 1.6 + Math.random() * 1.6 : 1 + Math.random() * 2.6,
      a: 0.25 + Math.random() * 0.65
    }));
  };

  const onMove = (e: MouseEvent) => { mouse = { x: e.clientX, y: e.clientY }; };
  window.addEventListener("mousemove", onMove);
  resize();
  window.addEventListener("resize", resize);
  cleanupResize = () => {
    window.removeEventListener("resize", resize);
    window.removeEventListener("mousemove", onMove);
  };

  const frame = () => {
    if (stop) return;
    ctx.clearRect(0, 0, w, h);
    if (props.effect === "none") { raf = requestAnimationFrame(frame); return; }

    if (props.effect === "snow") {
      for (const p of particles) {
        p.x += Math.sin((p.y + p.x) * 0.004) * 0.4 + 0.08;
        p.y += 0.35 + p.r * 0.18;
        if (p.y > h + 8) { p.y = -8; p.x = Math.random() * w; }
        if (p.x > w + 8) p.x = -8;
        ctx.beginPath(); ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        ctx.fillStyle = `rgba(255,255,255,${p.a})`; ctx.fill();
      }
    } else if (props.effect === "sparks") {
      for (const p of particles) {
        p.x += p.vx * 0.5;
        p.y -= 0.45 + p.r * 0.22;
        if (p.y < -10) { p.y = h + 10; p.x = Math.random() * w; }
        const glow = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.r * 7);
        glow.addColorStop(0, `rgba(255,180,80,${p.a})`);
        glow.addColorStop(1, "rgba(255,120,20,0)");
        ctx.fillStyle = glow; ctx.beginPath(); ctx.arc(p.x, p.y, p.r * 7, 0, Math.PI * 2); ctx.fill();
      }
    } else if (network) {
      for (const p of particles) {
        p.x += p.vx; p.y += p.vy;
        if (p.x < 0 || p.x > w) p.vx *= -1;
        if (p.y < 0 || p.y > h) p.vy *= -1;
        const dx = mouse.x - p.x, dy = mouse.y - p.y;
        const dist = Math.hypot(dx, dy);
        if (dist < 220) {
          p.vx += (dx / Math.max(dist, 1)) * 0.006;
          p.vy += (dy / Math.max(dist, 1)) * 0.006;
        }
        p.vx = Math.max(-0.8, Math.min(0.8, p.vx));
        p.vy = Math.max(-0.8, Math.min(0.8, p.vy));
        ctx.beginPath(); ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        ctx.fillStyle = `rgba(129,140,248,${p.a})`; ctx.fill();
      }
      for (let i = 0; i < particles.length; i++) {
        for (let j = i + 1; j < particles.length; j++) {
          const a = particles[i], b = particles[j];
          const d = Math.hypot(a.x - b.x, a.y - b.y);
          if (d < 115) {
            ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y);
            ctx.strokeStyle = `rgba(129,140,248,${(1 - d / 115) * 0.28})`;
            ctx.lineWidth = 0.8; ctx.stroke();
          }
        }
      }
    }
    raf = requestAnimationFrame(frame);
  };
  frame();
}

onMounted(start);
watch(() => props.effect, () => { stop = true; cancelAnimationFrame(raf); cleanupResize?.(); stop = false; start(); });
onBeforeUnmount(() => { stop = true; cancelAnimationFrame(raf); cleanupResize?.(); });
</script>

<template>
  <canvas ref="canvas" class="absolute inset-0 w-full h-full pointer-events-none z-[2]" />
</template>
