<!-- Employee · payslips, newest first; slips with an unread notification are marked new. -->
<template>
	<PageHeader :title="t('payslips.title')" />
	<div class="flex min-h-full flex-1 flex-col gap-3 p-4">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!slips" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!slips.length" class="my-auto" icon="wallet" :title="t('payslips.empty_title')" :text="t('payslips.empty_text')" />
		<template v-else>
			<ul class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2">
				<li v-for="s in slips" :key="s.period_id" :class="{ 'bg-surface-gray-1': isNew(s) }">
					<RouterLink :to="`/me/payslips/${s.period_id}`" class="flex min-h-[60px] items-center gap-2.5 px-3.5 py-2 hover:bg-surface-gray-2">
						<span class="grid size-8 flex-none place-items-center rounded bg-surface-gray-2 text-ink-gray-7"><Icon name="wallet" :size="15" /></span>
						<span class="flex min-w-0 flex-1 flex-col gap-0.5">
							<span class="flex items-center gap-1.5 text-base-medium text-ink-gray-8">
								{{ formatMonth(s.year, s.month) }}
								<Badge v-if="isNew(s)" theme="blue" size="sm" :label="t('payslips.new')" />
							</span>
							<span class="truncate text-sm text-ink-gray-5">{{ published(s) }}</span>
						</span>
						<span class="text-base tabular-nums text-ink-gray-8">{{ formatRupiah(s.take_home) }}</span>
						<Icon name="chevronRight" :size="14" class="text-ink-gray-5" />
					</RouterLink>
				</li>
			</ul>
			<p class="text-p-sm text-ink-gray-5">{{ t('payslips.footnote', { month: upcoming }) }}</p>
		</template>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { Badge, ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon } from '#lib/components/index.js';
import { formatDate, formatMonth, isoDate } from '#lib/format.js';
import { formatRupiah, t, tError } from '#lib/i18n/index.js';
import type { MySlip } from '#lib/payroll/types.js';
import { session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const { data: slips, error } = useGet<MySlip[]>('/me/payslips');

const unread = computed(() => new Set(notifications.rows.filter((n) => !n.read_at && n.link).map((n) => n.link)));
const isNew = (s: MySlip) => unread.value.has(`/me/payslips/${s.period_id}`);

function published(s: MySlip): string {
	const date = s.published_at ? formatDate(isoDate(new Date(s.published_at), session.tz), { year: false }) : '–';
	return s.corrected ? t('payslips.published_corrected', { date }) : t('payslips.published_on', { date });
}

/** The month after the newest slip, or the current month: its slip comes once Admin publishes. */
const upcoming = computed(() => {
	let [y, m] = isoDate(new Date(), session.tz).split('-').map(Number);
	const newest = slips.value?.[0];
	if (newest && newest.year * 12 + newest.month >= y * 12 + m) [y, m] = newest.month === 12 ? [newest.year + 1, 1] : [newest.year, newest.month + 1];
	return formatMonth(y, m).split(' ')[0];
});
</script>
