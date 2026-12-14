<!--
  Admin view of one request (05.1–05.3), unboxed: a title block (person, request,
  actions, notices), then sections with the facts the decision needs (balance,
  affected schedule, others away on the same days), the reason and the attachment.
-->
<template>
	<div class="flex flex-col gap-4 border-b border-outline-gray-1 px-5 py-5">
		<div class="flex flex-wrap items-center gap-3">
			<Avatar :name="d.employee_name" :src="photo" size="lg" />
			<div class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-base-medium text-ink-gray-8">{{ d.employee_name }}</span>
				<span class="truncate text-sm text-ink-gray-5">{{ meta }}</span>
			</div>
			<div class="flex flex-wrap items-center gap-2 max-md:w-full max-md:justify-end">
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
		</div>

		<div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
			<h2 class="text-xl-semibold text-ink-gray-9">{{ title }}</h2>
			<StatusBadge :tone="requestTone(d.status)" :label="t(`status.${d.status}`)" />
		</div>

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

		<p v-if="d.over_quota && d.status === 'pending' && pb" class="text-p-sm text-ink-gray-5">{{ t('requests.over_quota_options', { name: first }) }}</p>
		<p v-else-if="note" class="text-p-sm text-ink-gray-5">{{ note }}</p>
	</div>

	<SideSection :title="t('ui2_requests.details')">
		<Fields :items="facts" />
	</SideSection>

	<SideSection v-if="d.reason" :title="d.kind === 'leave' || d.kind === 'permit' || d.kind === 'correction' ? t('common.reason') : t('requests.form.description')">
		<p class="whitespace-pre-line text-p-base text-ink-gray-8">{{ d.reason }}</p>
	</SideSection>

	<SideSection v-if="d.kind === 'reimbursement'" :title="t('requests.form.receipt')">
		<a
			v-if="d.attachment_name"
			:href="attachmentUrl"
			target="_blank"
			rel="noopener"
			:aria-label="t('requests.receipt_open')"
			class="flex h-[260px] w-[200px] max-w-full flex-col items-center justify-center gap-2 overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-gray-2 text-ink-gray-5"
		>
			<img v-if="isImageName(d.attachment_name)" :src="attachmentUrl" :alt="t('requests.form.receipt')" class="h-full w-full object-cover" />
			<template v-else>
				<Icon name="file" :size="34" />
				<span class="max-w-full truncate px-2 text-sm">{{ d.attachment_name }}</span>
			</template>
		</a>
		<p v-else class="flex items-center gap-2 text-base text-ink-gray-5">
			<Icon name="receipt" :size="16" />
			{{ t('requests.no_receipt') }}
		</p>
	</SideSection>
	<SideSection v-else-if="d.attachment_name" :title="t('common.attachment')">
		<a :href="attachmentUrl" target="_blank" rel="noopener" class="inline-flex max-w-full items-center gap-1.5 text-base text-ink-gray-8 underline">
			<Icon name="paperclip" :size="14" class="flex-none" />
			<span class="truncate">{{ d.attachment_name }}</span>
		</a>
	</SideSection>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Alert, Button } from 'frappe-ui';
import { Avatar, Icon, StatusBadge, requestTone } from '#lib/components/index.js';
import { formatDate, formatDuration } from '#lib/format.js';
import { Fields, SideSection } from '#lib/layout/index.js';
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
	}>(),
	{ location: null, busy: false }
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

/** Label/value rows of the Details section, by kind. */
const facts = computed(() => {
	const r = d.value;
	const out: { label: string; value: string }[] = [];
	const add = (label: string, value: string | null) => value !== null && out.push({ label, value });
	if (r.kind === 'reimbursement') {
		add(t('requests.form.category'), categoryLabel(r.category_code, r.category_name));
		add(t('requests.form.date'), formatDate(r.start_date, { weekday: true }));
		add(t('requests.form.amount'), formatRupiah(r.amount ?? 0));
		if (r.status === 'approved') add(t('requests.payment_status'), r.paid_at ? `${t('status.paid')} · ${formatDate(r.paid_at.slice(0, 10), { year: false })}` : t('status.unpaid'));
		return out;
	}
	if (r.kind === 'correction') {
		add(t('requests.correction.recorded'), correction.value.recorded);
		add(t('requests.correction.requested'), correction.value.requested);
	} else if (r.kind === 'profile') {
		for (const c of profileChanges(r)) add(c.label, `${c.from} → ${c.to}`);
	} else {
		add(r.kind === 'overtime' ? t('requests.form.date') : t('requests.dates'), longRange(r.start_date, r.end_date));
	}
	if (r.kind === 'overtime') add(t('requests.hours'), `${timeRange(r)} · ${formatDuration(overtimeMinutes(r.start_min ?? 0, r.end_min ?? 0))}`);
	if (r.kind === 'leave' || r.kind === 'permit') {
		add(t('requests.form.type'), `${typeName(r)}${r.kind === 'leave' ? ` · ${deducts.value ? t('requests.deducted') : t('requests.not_deducted')}` : ''}`);
		if (deducts.value && r.balance)
			add(t('requests.balance'), pb.value ? t('requests.balance_change', { before: signed(pb.value.before), after: signed(pb.value.after) }) : t('common.days', { n: signed(r.balance.remaining) }));
		add(t('requests.affected'), affected.value);
		if (r.overlapping)
			add(
				t('requests.overlapping'),
				r.overlapping.length
					? r.overlapping.map((o) => `${o.name} (${shortRange(o.start_date, o.end_date)}, ${t(`status.${o.status}`).toLocaleLowerCase()})`).join(', ')
					: t('requests.overlapping_none')
			);
	}
	return out;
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
