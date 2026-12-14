<!--
  Admin detail pane of one request (05.1–05.3): header with actions, then the facts
  the decision needs (balance, affected schedule, others away on the same days).
-->
<template>
	<header class="flex min-h-16 flex-wrap items-center gap-2.5 border-b border-outline-gray-2 px-4 py-3 md:px-6">
		<Button v-if="back" variant="ghost" class="-ml-2" :route="back" :aria-label="t('common.back')">
			<template #icon><Icon name="arrowLeft" :size="18" /></template>
		</Button>
		<Avatar :name="d.employee_name" :src="photo" size="lg" />
		<div class="flex min-w-0 flex-1 flex-col">
			<span class="truncate text-base-medium text-ink-gray-8">{{ d.employee_name }}</span>
			<span class="truncate text-sm text-ink-gray-5">{{ meta }}</span>
		</div>
		<div class="flex items-center gap-2 max-md:w-full max-md:justify-end">
			<template v-if="d.status === 'pending'">
				<Button variant="subtle" :disabled="busy" @click="emit('reject')">
					<template #prefix><Icon name="x" /></template>
					{{ t('requests.reject') }}
				</Button>
				<Button variant="solid" :disabled="busy" @click="emit('approve')">
					<template #prefix><Icon name="check" /></template>
					{{ t('requests.approve') }}
				</Button>
			</template>
			<template v-else>
				<StatusBadge :tone="requestTone(d.status)" :label="t(`status.${d.status}`)" />
				<template v-if="d.kind === 'reimbursement' && d.status === 'approved'">
					<Button v-if="d.paid_at" variant="subtle" :disabled="busy" @click="emit('paid', false)">
						<template #prefix><Icon name="x" /></template>
						{{ t('requests.mark_unpaid') }}
					</Button>
					<Button v-else variant="solid" :disabled="busy" @click="emit('paid', true)">
						<template #prefix><Icon name="banknote" /></template>
						{{ t('requests.mark_paid') }}
					</Button>
				</template>
				<Button v-if="d.status === 'approved' && !d.paid_at" variant="subtle" theme="red" :disabled="busy" @click="emit('cancel')">
					<template #prefix><Icon name="x" /></template>
					{{ t('requests.cancel_approved') }}
				</Button>
			</template>
		</div>
	</header>

	<div class="flex max-w-[820px] flex-col gap-4 p-4 md:px-7 md:py-6">
		<h2 class="text-xl-semibold text-ink-gray-8">{{ title }}</h2>

		<Alert
			v-if="d.over_quota && d.status === 'pending' && pb"
			theme="amber"
			role="status"
			:title="t('requests.list.over_quota')"
			:description="t('requests.over_quota_admin', { name: d.employee_name, have: signed(pb.before), days: d.days, after: signed(pb.after) })"
		/>

		<div v-if="(d.status === 'rejected' || d.status === 'cancelled') && d.decision_note" class="flex flex-col gap-1 rounded-lg bg-surface-red-2 px-3.5 py-3">
			<span class="text-sm font-medium text-ink-red-7">{{ t(d.status === 'rejected' ? 'requests.rejection_from' : 'requests.cancelled_by', { name: d.decided_by_name ?? '' }) }}</span>
			<span class="text-p-base text-ink-gray-8">{{ d.decision_note }}</span>
		</div>
		<Alert v-else-if="d.decision_note" :icon="false" :description="d.decision_note" />

		<div v-if="d.kind === 'reimbursement'" class="flex flex-col items-start gap-5 md:flex-row">
			<a
				v-if="d.attachment_name"
				:href="attachmentUrl"
				target="_blank"
				rel="noopener"
				:aria-label="t('requests.receipt_open')"
				class="flex h-[220px] w-full flex-none flex-col items-center justify-center gap-2 overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-gray-2 text-ink-gray-5 md:h-[260px] md:w-[200px]"
			>
				<img v-if="isImageName(d.attachment_name)" :src="attachmentUrl" :alt="t('requests.form.receipt')" class="h-full w-full object-cover" />
				<template v-else>
					<Icon name="file" :size="34" />
					<span class="max-w-full truncate px-2 text-sm">{{ d.attachment_name }}</span>
				</template>
			</a>
			<div v-else class="flex h-[220px] w-full flex-none flex-col items-center justify-center gap-2 rounded-lg border border-outline-gray-2 bg-surface-gray-2 text-ink-gray-5 md:h-[260px] md:w-[200px]">
				<Icon name="receipt" :size="34" />
				<span class="text-sm">{{ t('requests.no_receipt') }}</span>
			</div>
			<div class="flex min-w-0 flex-1 flex-col gap-4">
				<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-base md:grid-cols-[120px_minmax(0,1fr)]">
					<dt class="text-ink-gray-5">{{ t('requests.form.category') }}</dt>
					<dd class="text-ink-gray-8">{{ categoryLabel(d.category_code, d.category_name) }}</dd>
					<dt class="text-ink-gray-5">{{ t('requests.form.date') }}</dt>
					<dd class="text-ink-gray-8">{{ formatDate(d.start_date, { weekday: true }) }}</dd>
					<dt class="text-ink-gray-5">{{ t('requests.form.amount') }}</dt>
					<dd class="text-ink-gray-8">{{ formatRupiah(d.amount ?? 0) }}</dd>
					<template v-if="d.reason">
						<dt class="text-ink-gray-5">{{ t('requests.form.description') }}</dt>
						<dd class="text-ink-gray-8">{{ d.reason }}</dd>
					</template>
					<template v-if="d.status === 'approved'">
						<dt class="text-ink-gray-5">{{ t('requests.payment_status') }}</dt>
						<dd>
							<StatusBadge v-if="d.paid_at" tone="green" :label="`${t('status.paid')} · ${formatDate(d.paid_at.slice(0, 10), { year: false })}`" />
							<StatusBadge v-else tone="amber" :label="t('status.unpaid')" />
						</dd>
					</template>
				</dl>
				<Alert v-if="note" :icon="false" :description="note" />
			</div>
		</div>

		<template v-else>
			<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-base md:grid-cols-[150px_minmax(0,1fr)]">
				<template v-if="d.kind === 'correction'">
					<dt class="text-ink-gray-5">{{ t('requests.correction.recorded') }}</dt>
					<dd class="text-ink-gray-8">{{ correction.recorded }}</dd>
					<dt class="text-ink-gray-5">{{ t('requests.correction.requested') }}</dt>
					<dd class="text-ink-gray-8">{{ correction.requested }}</dd>
				</template>
				<template v-else-if="d.kind === 'profile'">
					<template v-for="c in profileChanges(d)" :key="c.field">
						<dt class="text-ink-gray-5">{{ c.label }}</dt>
						<dd class="text-ink-gray-8">{{ c.from }} → {{ c.to }}</dd>
					</template>
				</template>
				<template v-else>
					<dt class="text-ink-gray-5">{{ d.kind === 'overtime' ? t('requests.form.date') : t('requests.dates') }}</dt>
					<dd class="text-ink-gray-8">{{ longRange(d.start_date, d.end_date) }}</dd>
				</template>
				<template v-if="d.kind === 'overtime'">
					<dt class="text-ink-gray-5">{{ t('requests.hours') }}</dt>
					<dd class="text-ink-gray-8">{{ timeRange(d) }} · {{ formatDuration(overtimeMinutes(d.start_min ?? 0, d.end_min ?? 0)) }}</dd>
				</template>
				<template v-else-if="d.kind === 'leave' || d.kind === 'permit'">
					<dt class="text-ink-gray-5">{{ t('requests.form.type') }}</dt>
					<dd class="text-ink-gray-8">{{ typeName(d) }}{{ d.kind === 'leave' ? ` · ${deducts ? t('requests.deducted') : t('requests.not_deducted')}` : '' }}</dd>
					<template v-if="deducts && d.balance">
						<dt class="text-ink-gray-5">{{ t('requests.balance') }}</dt>
						<dd class="text-ink-gray-8">
							{{ pb ? t('requests.balance_change', { before: signed(pb.before), after: signed(pb.after) }) : t('common.days', { n: signed(d.balance.remaining) }) }}
						</dd>
					</template>
					<template v-if="affected">
						<dt class="text-ink-gray-5">{{ t('requests.affected') }}</dt>
						<dd class="text-ink-gray-8">{{ affected }}</dd>
					</template>
					<template v-if="d.overlapping">
						<dt class="text-ink-gray-5">{{ t('requests.overlapping') }}</dt>
						<dd class="text-ink-gray-8">
							{{
								d.overlapping.length
									? d.overlapping.map((o) => `${o.name} (${shortRange(o.start_date, o.end_date)}, ${t(`status.${o.status}`).toLocaleLowerCase()})`).join(', ')
									: t('requests.overlapping_none')
							}}
						</dd>
					</template>
				</template>
				<template v-if="d.attachment_name">
					<dt class="text-ink-gray-5">{{ t('common.attachment') }}</dt>
					<dd class="min-w-0">
						<a :href="attachmentUrl" target="_blank" rel="noopener" class="inline-flex max-w-full items-center gap-1.5 text-ink-gray-8 underline">
							<Icon name="paperclip" :size="14" class="flex-none" />
							<span class="truncate">{{ d.attachment_name }}</span>
						</a>
					</dd>
				</template>
			</dl>
			<template v-if="d.reason">
				<hr class="border-outline-gray-1" />
				<h3 class="text-base-medium text-ink-gray-8">{{ d.kind === 'overtime' || d.kind === 'profile' ? t('requests.form.description') : t('common.reason') }}</h3>
				<p class="-mt-2 whitespace-pre-line text-p-base text-ink-gray-7">{{ d.reason }}</p>
			</template>
			<p v-if="d.over_quota && d.status === 'pending' && pb" class="text-p-sm text-ink-gray-5">{{ t('requests.over_quota_options', { name: first }) }}</p>
			<Alert v-else-if="note" :icon="false" :description="note" />
		</template>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Alert, Button } from 'frappe-ui';
import { Avatar, Icon, StatusBadge, requestTone } from '#lib/components/index.js';
import { formatDate, formatDuration } from '#lib/format.js';
import { formatRupiah, t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { categoryLabel, correctionSummary, dayTime, isImageName, longRange, overtimeMinutes, pendingBalance, profileChanges, shortRange, signed, timeRange, typeName } from './logic.js';
import type { LeaveType, RequestDetail } from './types.js';

const props = withDefaults(
	defineProps<{
		detail: RequestDetail;
		location?: string | null;
		leaveTypes: LeaveType[];
		busy?: boolean;
		/** Phone: link back to the list. */
		back?: string;
	}>(),
	{ location: null, busy: false, back: undefined }
);
const emit = defineEmits<{ approve: []; reject: []; cancel: []; paid: [paid: boolean] }>();

const d = computed(() => props.detail);
const tz = computed(() => session.tz);
const first = computed(() => d.value.employee_name.split(' ')[0]);
const type = computed(() => props.leaveTypes.find((lt) => lt.id === d.value.leave_type_id));
const deducts = computed(() => d.value.kind === 'leave' && (type.value ? type.value.deducts_quota : d.value.leave_type_code === 'annual'));
const pb = computed(() => (d.value.balance && deducts.value ? pendingBalance(d.value.balance, d.value.days, d.value.status) : null));
const attachmentUrl = computed(() => `/api/v1/requests/${d.value.id}/attachment`);
const photo = computed(() => (d.value.has_photo ? `/api/v1/employees/${d.value.employee_id}/photo` : null));
const correction = computed(() => correctionSummary(d.value));

const title = computed(() => {
	const r = d.value;
	if (r.kind === 'overtime') return `${typeName(r)} · ${formatDate(r.start_date, { year: false })} ${timeRange(r)}`;
	if (r.kind === 'reimbursement') return `${typeName(r)} · ${formatRupiah(r.amount ?? 0)}`;
	if (r.kind === 'correction') return `${typeName(r)} · ${formatDate(r.start_date, { weekday: 'long' })}`;
	if (r.kind === 'profile') return t('requests.profile_title', { n: profileChanges(r).length });
	return `${typeName(r)} · ${t('requests.work_days', { n: r.days })}`;
});

const meta = computed(() => {
	const r = d.value;
	const parts = [r.position, props.location].filter(Boolean) as string[];
	if (r.on_behalf) parts.push(t('requests.meta.on_behalf', { name: r.decided_by_name ?? '', when: dayTime(r.created_at, tz.value) }));
	else if (r.status === 'pending') parts.push(t('requests.meta.submitted', { when: dayTime(r.created_at, tz.value) }));
	else if (r.status === 'cancelled') parts.push(t('requests.meta.cancelled'));
	else if (r.decided_at) parts.push(t(`requests.meta.${r.status}`, { name: r.decided_by_name ?? '', when: dayTime(r.decided_at, tz.value) }));
	return parts.join(' · ');
});

const affected = computed(() => {
	const list = d.value.affected;
	if (!list) return null;
	const n = list.length;
	if (!n) return t('requests.affected_none');
	const names = [...new Set(list.map((a) => a.plan.shift_name).filter(Boolean))].join(', ');
	const text = names ? t('requests.affected_shifts', { n, names }) : t('requests.affected_days', { n });
	return props.location ? `${text} · ${props.location}` : text;
});

const note = computed(() => {
	const r = d.value;
	const name = first.value;
	if (r.status === 'pending') {
		const dates = shortRange(r.start_date, r.end_date);
		if (r.kind === 'overtime') return t('requests.note.overtime', { name });
		if (r.kind === 'reimbursement') return t('requests.note.reimbursement', { name });
		if (r.kind === 'correction') return t('requests.note.correction', { name });
		if (r.kind === 'profile') return t('requests.note.profile', { name });
		if (deducts.value) return t('requests.note.leave', { name, dates });
		const status = r.kind === 'leave' ? t('status.leave') : r.leave_category === 'sick' ? t('status.sick') : t('status.personal_leave');
		return t('requests.note.permit', { name, dates, status });
	}
	if (r.kind === 'reimbursement' && r.status === 'approved' && !r.paid_at) return t('requests.note.unpaid');
	return '';
});
</script>
