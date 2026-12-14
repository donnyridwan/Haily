<!-- Employee: request sent (09.21). `?id=` is the new request. -->
<template>
	<Page size="narrow" class="min-h-full items-center pt-16 text-center md:pt-16">
		<span class="grid size-14 place-items-center rounded-full bg-surface-gray-9 text-ink-gray-1"><Icon name="send" :size="24" /></span>
		<div class="flex flex-col gap-2">
			<h1 class="text-2xl-semibold text-ink-gray-8">{{ t('requests.sent.title') }}</h1>
			<p class="text-p-base text-ink-gray-6">{{ t('requests.sent.text') }}</p>
		</div>
		<div v-if="detail" class="flex w-full flex-col gap-2 border-y border-outline-gray-1 py-4 text-left">
			<div class="flex items-center gap-2">
				<span class="min-w-0 flex-1 truncate text-base-medium text-ink-gray-8">{{ requestTitle(detail) }}</span>
				<StatusBadge :tone="requestTone(detail.status)" :label="t(`status.${detail.status}`)" />
			</div>
			<span v-if="line" class="text-p-sm text-ink-gray-5">{{ line }}</span>
			<span class="text-p-sm text-ink-gray-5">{{ t('requests.sent.cancel_hint') }}</span>
		</div>
		<span class="flex-1 md:hidden" />
		<div class="flex w-full flex-col gap-2.5 md:flex-row md:justify-center">
			<Button variant="subtle" size="lg" class="w-full md:w-auto" :route="id ? `/me/requests/${id}` : '/me/requests'">{{ t('requests.sent.view') }}</Button>
			<Button variant="solid" size="lg" class="w-full md:w-auto" route="/me">{{ t('requests.sent.home') }}</Button>
		</div>
	</Page>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { Button } from 'frappe-ui';
import { get } from '#lib/api/client.js';
import { Icon, StatusBadge, requestTone } from '#lib/components/index.js';
import { formatDuration } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { correctionSummary, overtimeMinutes, pendingBalance, requestTitle, signed } from '#lib/requests/logic.js';
import type { LeaveType, RequestDetail } from '#lib/requests/types.js';

const route = useRoute();
const id = computed(() => Number(route.query.id) || null);
const detail = ref<RequestDetail | null>(null);
const leaveTypes = ref<LeaveType[]>([]);
watch(
	id,
	(rid) => {
		if (!rid) return;
		Promise.all([get<RequestDetail>(`/requests/${rid}`), get<LeaveType[]>('/leave-types')])
			.then(([d, lts]) => {
				leaveTypes.value = lts;
				detail.value = d;
			})
			.catch(() => {});
	},
	{ immediate: true }
);

const line = computed(() => {
	const d = detail.value;
	if (!d) return '';
	if (d.kind === 'overtime') return t('requests.form.overtime_hours', { d: formatDuration(overtimeMinutes(d.start_min ?? 0, d.end_min ?? 0)) });
	if (d.kind === 'reimbursement' || d.kind === 'profile') return d.reason;
	if (d.kind === 'correction') return correctionSummary(d).requested;
	const days = t('requests.work_days', { n: d.days });
	const pb =
		d.kind === 'leave' && d.balance && leaveTypes.value.find((lt) => lt.id === d.leave_type_id)?.deducts_quota ? pendingBalance(d.balance, d.days, d.status) : null;
	return pb ? `${days} · ${t('requests.sent.left_if_approved', { n: signed(pb.after) })}` : days;
});
</script>
