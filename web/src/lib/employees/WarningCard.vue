<!-- One warning letter: a row of the profile's divided list, or a card on "my warnings" (phone). -->
<template>
	<article :class="['flex flex-col', phone ? 'gap-2 rounded-lg border border-outline-gray-2 bg-surface-base p-3.5' : 'gap-2.5 py-4']">
		<div class="flex items-center gap-2">
			<span class="rounded bg-surface-gray-9 px-2 py-0.5 text-sm font-medium text-ink-gray-1">{{ t('employees.warnings.level', { n: w.level }) }}</span>
			<StatusBadge :tone="w.active ? 'amber' : 'gray'" :label="t(w.active ? 'employees.warnings.active' : 'employees.warnings.expired')" />
			<span class="flex-1"></span>
			<span :class="['text-ink-gray-5', phone ? 'text-sm' : 'text-base']">{{ phone ? formatDate(w.issued_on) : t('employees.warnings.issued', { date: formatDate(w.issued_on) }) }}</span>
		</div>
		<p class="break-words text-p-base text-ink-gray-8">{{ w.reason }}</p>
		<div class="flex flex-wrap gap-x-3.5 gap-y-1.5">
			<span class="inline-flex items-center gap-1.5 text-base text-ink-gray-7"><Icon name="calendar" :size="phone ? 13 : 14" class="text-ink-gray-5" />{{ validity }}</span>
			<a v-if="w.file_name && !phone" class="inline-flex items-center gap-1.5 text-base text-ink-gray-7 underline underline-offset-2" :href="fileUrl" download :aria-label="t('employees.warnings.download', { name: w.file_name })">
				<Icon name="paperclip" :size="14" class="text-ink-gray-5" />{{ w.file_name }}
			</a>
		</div>
		<a v-if="w.file_name && phone" class="flex min-h-9 items-center gap-2 rounded border border-outline-gray-2 px-2.5 py-2 text-base text-ink-gray-8" :href="fileUrl" download>
			<Icon name="file" :size="15" class="text-ink-red-6" />
			<span class="min-w-0 flex-1 truncate">{{ w.file_name }}</span>
			<Icon name="download" :size="15" class="text-ink-gray-5" :label="t('employees.warnings.download', { name: w.file_name })" />
		</a>
	</article>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import Icon from '#lib/components/Icon.vue';
import StatusBadge from '#lib/components/StatusBadge.vue';
import { formatDate } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import { monthsSpan } from './logic.js';
import type { WarningRow } from './types.js';

const props = withDefaults(defineProps<{ w: WarningRow; phone?: boolean }>(), { phone: false });
const months = computed(() => monthsSpan(props.w.issued_on, props.w.valid_until));
const validity = computed(() =>
	props.w.active
		? months.value
			? t('employees.warnings.valid_until_months', { date: formatDate(props.w.valid_until), n: months.value })
			: t('employees.warnings.valid_until', { date: formatDate(props.w.valid_until) })
		: t('employees.warnings.ended', { date: formatDate(props.w.valid_until) })
);
const fileUrl = computed(() => `/api/v1/warnings/${props.w.id}/file`);
</script>
