<!-- Work week (Figma 08.4): per day a switch, start and end time, or "Off". -->
<template>
	<div class="max-w-2xl rounded-lg border border-outline-gray-2 bg-surface-base">
		<div v-for="d in days" :key="d.weekday" class="flex min-h-14 flex-wrap items-center gap-2 border-b border-outline-gray-1 px-3 py-2 last:border-b-0 md:gap-3 md:px-4">
			<Toggle v-model:checked="d.is_workday" :label="t('settings.hours.workday_of', { day: day(d) })" />
			<span :class="['flex-1 md:w-24 md:flex-none', d.is_workday ? 'text-base-medium text-ink-gray-8' : 'text-base text-ink-gray-5']">{{ day(d) }}</span>
			<div v-if="d.is_workday" class="flex flex-wrap items-center gap-2 max-md:w-full max-md:pl-11">
				<TextInput class="flex-1 md:w-28 md:flex-none" type="time" :model-value="toTimeInput(d.start_min)" :aria-label="t('settings.hours.start_of', { day: day(d) })" @update:model-value="setTime(d, 'start_min', $event)" />
				<span class="text-ink-gray-5">–</span>
				<TextInput class="flex-1 md:w-28 md:flex-none" type="time" :model-value="toTimeInput(d.end_min)" :aria-label="t('settings.hours.end_of', { day: day(d) })" @update:model-value="setTime(d, 'end_min', $event)" />
				<span v-if="d.end_min < d.start_min" class="text-p-sm text-ink-gray-5 max-md:w-full">{{ t('settings.hours.overnight') }}</span>
			</div>
			<span v-else class="text-base text-ink-gray-5">{{ t('settings.hours.off') }}</span>
		</div>
	</div>
</template>

<script setup lang="ts">
import { TextInput } from 'frappe-ui';
import { parseHM, toTimeInput } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import Toggle from './Toggle.vue';
import type { WorkDay } from './types.js';

const days = defineModel<WorkDay[]>('days', { required: true });
const day = (d: WorkDay) => t(`weekday.${d.weekday}`);

function setTime(d: WorkDay, which: 'start_min' | 'end_min', v: unknown) {
	const m = parseHM(String(v ?? ''));
	if (m !== null) d[which] = m;
}
</script>
