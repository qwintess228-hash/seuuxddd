let ctx: AudioContext | null = null;
let enabled = true;
let volume = 0.45;
let lastHover = 0;

function context(): AudioContext | null {
  if (!enabled) return null;
  if (!ctx) {
    const Ctor = window.AudioContext || (window as any).webkitAudioContext;
    if (!Ctor) return null;
    ctx = new Ctor();
  }
  if (ctx.state === "suspended") void ctx.resume();
  return ctx;
}

export function configureSfx(on: boolean, level: number) {
  enabled = on;
  volume = Math.max(0, Math.min(1, level / 100));
}

function tone(freq: number, duration: number, gainValue: number, type: OscillatorType = "sine", slide = 0) {
  const audio = context();
  if (!audio) return;
  const osc = audio.createOscillator();
  const gain = audio.createGain();
  const now = audio.currentTime;
  osc.type = type;
  osc.frequency.setValueAtTime(freq, now);
  if (slide) osc.frequency.exponentialRampToValueAtTime(Math.max(40, freq + slide), now + duration);
  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(Math.max(0.0002, gainValue * volume), now + 0.012);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);
  osc.connect(gain).connect(audio.destination);
  osc.start(now);
  osc.stop(now + duration + 0.02);
}

export function playSfx(kind: "click" | "hover" | "notify" | "launch") {
  if (!enabled) return;
  if (kind === "hover") {
    const now = performance.now();
    if (now - lastHover < 90) return;
    lastHover = now;
    tone(1180, 0.045, 0.025, "sine");
    return;
  }
  if (kind === "click") { tone(620, 0.085, 0.08, "triangle", -180); return; }
  if (kind === "notify") {
    tone(660, 0.12, 0.07, "sine");
    setTimeout(() => tone(990, 0.16, 0.06, "sine"), 100);
    return;
  }
  tone(220, 0.35, 0.09, "sawtooth", 520);
  setTimeout(() => tone(440, 0.28, 0.07, "triangle", 300), 150);
}

export function installSfxListeners() {
  document.addEventListener("pointerover", (event) => {
    const target = event.target as HTMLElement;
    if (target.closest("button, [data-sfx]")) playSfx("hover");
  });
  document.addEventListener("click", (event) => {
    const target = event.target as HTMLElement;
    if (target.closest("button, [data-sfx]")) playSfx("click");
  });
}
