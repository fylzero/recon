<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";

/**
 * The stopwatch in the middle of the import ring: a seconds hand that sweeps once a minute, a
 * minute hand that goes round once an hour, and the elapsed time, to the millisecond for the
 * first hour. Drawn as an SVG group in the ring's 170×170 box. It updates every frame by setting
 * attributes directly, so the rest of the dashboard doesn't re-render at 60 fps.
 */
const props = defineProps<{
  /** When the run started, in ms since the epoch. */
  startedAt: number;
}>();

const C = 85;

const secondHand = ref<SVGLineElement | null>(null);
const minuteHand = ref<SVGLineElement | null>(null);
const readout = ref<SVGTextElement | null>(null);

/** 02:28.351, or 1:22:03 from an hour up. Whole seconds when `exact` is false. */
function formatElapsed(ms: number, exact: boolean) {
  const total = Math.max(0, Math.floor(ms));
  const hours = Math.floor(total / 3_600_000);
  const mins = String(Math.floor((total % 3_600_000) / 60_000)).padStart(2, "0");
  const secs = String(Math.floor((total % 60_000) / 1000)).padStart(2, "0");
  const millis = exact ? `.${String(total % 1000).padStart(3, "0")}` : "";
  return hours ? `${hours}:${mins}:${secs}${millis}` : `${mins}:${secs}${millis}`;
}

const reducedMotion = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

let frame = 0;
let lastText = "";

function draw() {
  const elapsed = Math.max(0, Date.now() - props.startedAt);
  // With reduced motion the hands tick once a second instead of sweeping.
  const shown = reducedMotion ? Math.floor(elapsed / 1000) * 1000 : elapsed;
  secondHand.value?.setAttribute("transform", `rotate(${((shown / 1000) % 60) * 6} ${C} ${C})`);
  minuteHand.value?.setAttribute("transform", `rotate(${((shown / 60_000) % 60) * 6} ${C} ${C})`);
  // Past an hour the milliseconds go, so 1:22:03 stays well inside the dial.
  const text = formatElapsed(shown, !reducedMotion && elapsed < 3_600_000);
  if (text !== lastText && readout.value) {
    readout.value.textContent = text;
    lastText = text;
  }
  frame = requestAnimationFrame(draw);
}

onMounted(() => {
  frame = requestAnimationFrame(draw);
});

onUnmounted(() => {
  cancelAnimationFrame(frame);
});
</script>

<template>
  <g class="import-clock-face">
    <circle :cx="C" :cy="C" r="46" class="import-clock-ring" />
    <line
      v-for="tick in 60"
      :key="tick"
      :x1="C"
      y1="42"
      :x2="C"
      :y2="tick % 5 === 0 ? 47.5 : 44.5"
      class="import-clock-tick"
      :class="{ minor: tick % 5 !== 0 }"
      :transform="`rotate(${tick * 6} ${C} ${C})`"
    />
    <text ref="readout" :x="C" y="108" text-anchor="middle" class="import-clock-digital">00:00.000</text>
    <line ref="minuteHand" :x1="C" :y1="C + 4" :x2="C" y2="62" class="import-clock-hand-min" />
    <line ref="secondHand" :x1="C" :y1="C + 9" :x2="C" y2="44" class="import-clock-hand-sec" />
    <circle :cx="C" :cy="C" r="2.8" class="import-clock-pin" />
  </g>
</template>
