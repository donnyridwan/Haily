<!--
  Clock-in selfie. Photos are deleted after the retention period; the server then
  answers `attendance.photo_deleted`, shown here as a word instead of a broken image.
-->
<template>
	<div class="relative flex-none overflow-hidden rounded bg-surface-gray-2" :style="{ width: size(width), height: size(height) }">
		<img v-if="has && !failed" :src="src" :alt="alt" class="block h-full w-full object-cover" @error="onError" />
		<div v-else class="flex h-full flex-col items-center justify-center gap-1.5 p-1.5 text-center text-2xs leading-tight text-ink-gray-5" :title="message">
			<Icon name="cameraOff" :size="compact ? 16 : 20" />
			<span :class="compact && 'sr-only'">{{ message }}</span>
		</div>
		<slot />
	</div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import Icon from '#lib/components/Icon.vue';
import { t, tError } from '#lib/i18n/index.js';

const props = withDefaults(defineProps<{ src: string; has: boolean; alt: string; width?: number | string; height?: number | string; compact?: boolean }>(), {
	width: 72,
	height: 74
});

const failed = ref<string | null>(null);
watch(
	() => props.src,
	() => (failed.value = null)
);

async function onError() {
	try {
		const res = await fetch(props.src, { credentials: 'same-origin' });
		const body = await res.json().catch(() => null);
		failed.value = body?.error?.code ?? 'unknown';
	} catch {
		failed.value = 'network';
	}
}
const size = (v: number | string) => (typeof v === 'number' ? `${v}px` : v);
const message = computed(() =>
	!props.has || failed.value === 'attendance.photo_deleted' ? t('attendance.detail.photo_deleted') : failed.value ? tError(failed.value) : ''
);
</script>
