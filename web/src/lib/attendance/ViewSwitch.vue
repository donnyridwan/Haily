<!-- Attendance view tabs (Harian | Bulanan | Jadwal shift), for the ListPage toolbar. -->
<template>
	<TabButtons class="max-md:w-full" :fluid="viewport.phone" :aria-label="t('attendance.view.label')" :options="views" :model-value="current" />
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
