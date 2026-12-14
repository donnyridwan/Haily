<!--
  Small OpenStreetMap view without a map library: a block of tiles around the
  center, a radius circle for the work location and pins for points.
-->
<template>
	<div ref="box" class="relative overflow-hidden rounded border border-outline-gray-2 bg-surface-gray-2" :style="{ height: `${height}px` }" role="img" :aria-label="t('map.label')">
		<img
			v-for="tile in tiles"
			:key="`${tile.x}/${tile.y}`"
			class="pointer-events-none absolute size-64 max-w-none select-none"
			alt=""
			:src="`https://tile.openstreetmap.org/${zoom}/${tile.x}/${tile.y}.png`"
			:style="{ left: `${tile.left}px`, top: `${tile.top}px` }"
			loading="lazy"
			referrerpolicy="strict-origin-when-cross-origin"
		/>
		<template v-if="radius">
			<span
				class="absolute rounded-full border-[1.5px] border-dashed border-outline-blue-5 bg-surface-blue-2/40"
				:style="{ left: `${width / 2 - r}px`, top: `${height / 2 - r}px`, width: `${r * 2}px`, height: `${r * 2}px` }"
			></span>
			<span class="absolute left-1/2 top-1/2 -ml-2 -mt-2 grid text-ink-blue-6"><Icon name="mapPin" :size="16" /></span>
		</template>
		<span
			v-for="(pin, i) in pins"
			:key="i"
			:class="['absolute -ml-[7px] -mt-[7px] size-3.5 rounded-full border-2 border-outline-gray-1 shadow-sm', PIN[pin.tone ?? 'blue']]"
			:style="{ left: `${place(pin).left}px`, top: `${place(pin).top}px` }"
		></span>
		<span class="absolute bottom-0.5 right-1 rounded-sm bg-surface-base px-1 text-2xs text-ink-gray-6">© OpenStreetMap</span>
	</div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import { t } from '#lib/i18n/index.js';
import Icon from './Icon.vue';

type Pin = { lat: number; lng: number; tone?: 'blue' | 'green' | 'red' | 'yellow' };
const props = withDefaults(defineProps<{ lat: number; lng: number; radius?: number; pins?: Pin[]; height?: number; zoom?: number }>(), {
	pins: () => [],
	height: 180,
	zoom: 17
});
const PIN = { blue: 'bg-surface-blue-6', green: 'bg-surface-green-6', red: 'bg-surface-red-6', yellow: 'bg-surface-amber-6' };

const box = useTemplateRef<HTMLElement>('box');
const width = ref(320);
let observer: ResizeObserver | null = null;
onMounted(() => {
	observer = new ResizeObserver(([e]) => (width.value = e.contentRect.width));
	if (box.value) observer.observe(box.value);
});
onBeforeUnmount(() => observer?.disconnect());

const n = computed(() => 2 ** props.zoom);
const tx = (lo: number) => ((lo + 180) / 360) * n.value;
const ty = (la: number) => {
	const rad = (la * Math.PI) / 180;
	return ((1 - Math.log(Math.tan(rad) + 1 / Math.cos(rad)) / Math.PI) / 2) * n.value;
};
const cx = computed(() => tx(props.lng));
const cy = computed(() => ty(props.lat));
const tiles = computed(() => {
	const out: { x: number; y: number; left: number; top: number }[] = [];
	const span = Math.ceil(width.value / 512) + 1;
	for (let dx = -span; dx <= span; dx++)
		for (let dy = -1; dy <= 1; dy++) {
			const x = Math.floor(cx.value) + dx;
			const y = Math.floor(cy.value) + dy;
			out.push({ x, y, left: (x - cx.value) * 256 + width.value / 2, top: (y - cy.value) * 256 + props.height / 2 });
		}
	return out;
});
const metersPerPx = computed(() => (156543.03 * Math.cos((props.lat * Math.PI) / 180)) / n.value);
const r = computed(() => (props.radius ?? 0) / metersPerPx.value);
const place = (p: { lat: number; lng: number }) => ({
	left: (tx(p.lng) - cx.value) * 256 + width.value / 2,
	top: (ty(p.lat) - cy.value) * 256 + props.height / 2
});
</script>
