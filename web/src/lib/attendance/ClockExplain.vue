<!-- 09.06: why the camera and location are needed, shown before the first clock-in. -->
<template>
	<div class="flex min-h-full flex-col gap-4 px-5 pb-5 pt-7">
		<div class="flex justify-center gap-3.5 pb-1.5 pt-2.5" aria-hidden="true">
			<span v-for="icon in (['camera', 'mapPin'] as const)" :key="icon" class="grid size-14 place-items-center rounded-7 bg-surface-gray-2 text-ink-gray-7">
				<Icon :name="icon" :size="26" />
			</span>
		</div>
		<h2 class="text-3xl font-medium text-ink-gray-9">{{ t('clock.explain.title') }}</h2>
		<p class="text-p-base text-ink-gray-7">{{ t('clock.explain.lead') }}</p>
		<ul class="divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2 bg-surface-base">
			<li v-for="row in rows" :key="row.icon" class="flex items-start gap-3 px-3.5 py-3 text-ink-gray-7">
				<Icon :name="row.icon" :size="18" class="mt-0.5 flex-none" />
				<span class="flex flex-col gap-0.5">
					<span class="text-base font-medium text-ink-gray-8">{{ t(row.title) }}</span>
					<span class="text-p-sm text-ink-gray-5">{{ row.text }}</span>
				</span>
			</li>
		</ul>
		<span class="flex-1"></span>
		<Button variant="solid" size="lg" class="w-full" :label="t('clock.explain.allow')" @click="emit('continue')" />
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Button } from 'frappe-ui';
import { Icon, type IconName } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';

const props = defineProps<{ business: string; retention: number }>();
const emit = defineEmits<{ continue: [] }>();

const rows = computed<{ icon: IconName; title: string; text: string }[]>(() => [
	{ icon: 'camera', title: 'clock.explain.camera_title', text: t('clock.explain.camera_text') },
	{ icon: 'mapPin', title: 'clock.explain.location_title', text: t('clock.explain.location_text') },
	{ icon: 'clock', title: 'clock.explain.storage_title', text: t('clock.explain.storage_text', { business: props.business, n: props.retention }) }
]);
</script>
