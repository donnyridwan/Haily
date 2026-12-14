<!-- 09.07: the camera was refused (or cannot open). Explains how to turn it back on. -->
<template>
	<div class="flex min-h-full flex-col gap-4 px-5 pb-5 pt-7">
		<div class="flex justify-center pb-1.5 pt-2.5" aria-hidden="true">
			<span class="grid size-[60px] place-items-center rounded-7 bg-surface-red-2 text-ink-red-7"><Icon name="cameraOff" :size="28" /></span>
		</div>
		<h2 class="text-3xl font-medium text-ink-gray-9">{{ t(denied ? 'clock.denied.title' : 'clock.denied.unavailable_title') }}</h2>
		<p class="text-p-base text-ink-gray-7">{{ denied ? t('clock.denied.text', { business }) : tError(code) }}</p>
		<ol v-if="denied" class="divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2 bg-surface-base">
			<li v-for="(step, i) in ['step1', 'step2', 'step3']" :key="step" class="flex items-center gap-3 px-3.5 py-3 text-base text-ink-gray-8">
				<span class="grid size-[22px] flex-none place-items-center rounded-full bg-surface-gray-2 text-xs font-medium text-ink-gray-7">{{ i + 1 }}</span>
				<span>{{ t(`clock.denied.${step}`) }}</span>
			</li>
		</ol>
		<span class="flex-1"></span>
		<div class="flex flex-col gap-3">
			<Button variant="solid" size="lg" class="w-full" :label="t('common.retry')" @click="emit('retry')">
				<template #prefix><Icon name="refresh" /></template>
			</Button>
			<Button v-if="canSkip" variant="subtle" size="lg" class="w-full" :label="t('clock.denied.skip_photo')" @click="emit('skip')" />
			<Button v-else variant="subtle" size="lg" class="w-full" route="/me" :label="t('clock.result.back_home')" />
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Button } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';

const props = defineProps<{ code: string; business: string; canSkip: boolean }>();
const emit = defineEmits<{ retry: []; skip: [] }>();
const denied = computed(() => props.code === 'camera_denied');
</script>
