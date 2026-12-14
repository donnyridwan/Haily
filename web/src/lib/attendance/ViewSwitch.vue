<!-- Attendance toolbar: view switch (Harian | Bulanan | Jadwal shift) and the view's own controls on the right. -->
<template>
	<div class="flex flex-wrap items-center gap-2 border-b border-outline-gray-2 px-4 py-3 md:px-5">
		<TabButtons class="max-md:w-full" :fluid="viewport.phone" :aria-label="t('attendance.view.label')" :options="views" :model-value="current" />
		<span class="flex-1 max-md:hidden"></span>
		<div class="flex flex-wrap items-center gap-2 max-md:w-full"><slot /></div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { TabButtons } from 'frappe-ui';
import { icons } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';

defineProps<{ current: 'daily' | 'monthly' | 'schedule' }>();
const views = computed(() =>
	(
		[
			['daily', icons.clock],
			['monthly', icons.calendar],
			['schedule', icons.layers]
		] as const
	).map(([key, icon]) => ({ value: key, label: t(`attendance.view.${key}`), iconLeft: viewport.phone ? undefined : icon, route: `/attendance?view=${key}` }))
);
</script>
