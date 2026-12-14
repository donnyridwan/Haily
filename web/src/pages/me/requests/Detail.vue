<!-- Employee: one request (pending 09.22, rejected 09.23) with cancel confirmation (09.33). -->
<template>
	<PageHeader :title="d ? typeName(d) : t('nav.requests')" back="/me/requests" :bell="false" />
	<Page size="narrow" class="min-h-full">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!d" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<template v-else>
			<div class="flex flex-col gap-3">
				<div class="flex items-center gap-2">
					<StatusBadge :tone="requestTone(d.status)" :label="t(`status.${d.status}`)" />
					<span class="flex-1" />
					<span class="text-p-sm text-ink-gray-5">
						{{ d.status === 'pending' || !d.decided_at ? t('requests.my.submitted_at', { when: dayTime(d.created_at, tz) }) : t('requests.my.decided_at', { when: dayTime(d.decided_at, tz) }) }}
					</span>
				</div>
				<div v-if="(d.status === 'rejected' || d.status === 'cancelled') && d.decision_note" class="flex flex-col gap-1 rounded-lg bg-surface-red-2 px-3.5 py-3">
					<span class="text-sm font-medium text-ink-red-7">{{ t(d.status === 'rejected' ? 'requests.rejection_from' : 'requests.cancelled_by', { name: d.decided_by_name ?? '' }) }}</span>
					<span class="text-p-base text-ink-gray-8">{{ d.decision_note }}</span>
				</div>
				<Alert v-else-if="d.decision_note" :icon="false" :description="d.decision_note" />
			</div>

			<Section :title="t('ui2_requests.details')" class="border-t border-outline-gray-1 pt-5">
				<Fields :items="facts" />
			</Section>

			<Section v-if="d.reason" :title="reasonLabel" class="border-t border-outline-gray-1 pt-5">
				<p class="whitespace-pre-line text-p-base text-ink-gray-8">{{ d.reason }}</p>
			</Section>

			<Section v-if="d.attachment_name" :title="d.kind === 'reimbursement' ? t('requests.form.receipt') : t('common.attachment')" class="border-t border-outline-gray-1 pt-5">
				<a :href="`/api/v1/requests/${d.id}/attachment`" target="_blank" rel="noopener" class="inline-flex max-w-full items-center gap-1.5 text-base text-ink-gray-8 underline">
					<Icon name="paperclip" :size="14" class="flex-none" />
					<span class="truncate">{{ d.attachment_name }}</span>
				</a>
			</Section>

			<Section :title="t('requests.my.timeline')" class="border-t border-outline-gray-1 pt-5">
				<ol :aria-label="t('requests.my.timeline')">
					<li class="flex gap-3">
						<span class="flex w-[22px] flex-none flex-col items-center">
							<span class="grid size-[22px] place-items-center rounded-full bg-surface-gray-9 text-ink-gray-1"><Icon name="check" :size="12" /></span>
							<span class="min-h-[22px] w-0.5 flex-1 bg-surface-gray-3" />
						</span>
						<span class="flex flex-col gap-0.5 pb-3 pt-0.5">
							<span class="text-base-medium text-ink-gray-8">{{ d.on_behalf ? t('requests.my.step_on_behalf', { name: d.decided_by_name ?? '' }) : t('requests.my.step_sent') }}</span>
							<span class="text-sm text-ink-gray-5">{{ capitalize(dayTime(d.created_at, tz)) }}</span>
						</span>
					</li>
					<li class="flex gap-3">
						<span class="flex w-[22px] flex-none flex-col items-center">
							<span
								class="grid size-[22px] place-items-center rounded-full"
								:class="d.status === 'approved' ? 'bg-surface-gray-9 text-ink-gray-1' : d.status === 'rejected' ? 'bg-surface-red-6 text-ink-gray-1' : 'bg-surface-gray-2 text-ink-gray-5'"
							>
								<Icon :name="d.status === 'pending' ? 'clock' : d.status === 'approved' ? 'check' : 'x'" :size="12" />
							</span>
						</span>
						<span class="flex flex-col gap-0.5 pt-0.5">
							<template v-if="d.status === 'pending'">
								<span class="text-base-medium text-ink-gray-8">{{ t('requests.my.step_waiting') }}</span>
								<span class="text-sm text-ink-gray-5">{{ t('requests.my.step_waiting_hint') }}</span>
							</template>
							<span v-else-if="d.status === 'cancelled'" class="text-base-medium text-ink-gray-8">{{ t('requests.my.step_cancelled') }}</span>
							<template v-else>
								<span class="text-base-medium text-ink-gray-8">{{ t(`requests.my.step_${d.status}`, { name: d.decided_by_name ?? '' }) }}</span>
								<span v-if="d.decided_at" class="text-sm text-ink-gray-5">{{ capitalize(dayTime(d.decided_at, tz)) }}</span>
							</template>
						</span>
					</li>
				</ol>
			</Section>

			<span class="flex-1" />
			<Button v-if="d.status === 'pending'" variant="subtle" size="lg" class="w-full md:w-auto md:self-start" @click="confirmOpen = true">{{ t('requests.my.cancel') }}</Button>
			<Button v-else-if="d.status === 'rejected'" variant="solid" size="lg" class="w-full md:w-auto md:self-start" :route="againHref(d)">{{ t('requests.my.again') }}</Button>
		</template>
	</Page>

	<Sheet v-if="d" v-model:open="confirmOpen" :title="t('requests.my.cancel_title', { kind: kindLabel(d).toLocaleLowerCase() })">
		<p class="text-p-base text-ink-gray-7">{{ t('requests.my.cancel_text', { what: cancelWhat }) }}</p>
		<Button variant="solid" size="lg" class="w-full" :loading="busy" @click="cancel">{{ t('requests.my.cancel_yes') }}</Button>
		<Button variant="subtle" size="lg" class="w-full" @click="confirmOpen = false">{{ t('requests.my.cancel_no') }}</Button>
	</Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { Alert, Button, ErrorMessage } from 'frappe-ui';
import { get, post, ApiError } from '#lib/api/client.js';
import { Icon, StatusBadge, requestTone, toast } from '#lib/components/index.js';
import { formatDate, formatDuration, formatRange } from '#lib/format.js';
import { formatRupiah, t, tError } from '#lib/i18n/index.js';
import { Fields, Page, Section } from '#lib/layout/index.js';
import Sheet from '#lib/requests/Sheet.vue';
import { againHref, categoryLabel, correctionSummary, dayTime, kindLabel, overtimeMinutes, pendingBalance, profileChanges, requestWhen, shortRange, signed, timeRange, typeName } from '#lib/requests/logic.js';
import type { LeaveType, RequestDetail } from '#lib/requests/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
const id = computed(() => Number(route.params.id) || 0);
const d = ref<RequestDetail | null>(null);
const leaveTypes = ref<LeaveType[]>([]);
const error = ref<string | null>(null);
const confirmOpen = ref(false);
const busy = ref(false);

async function load(rid: number) {
	error.value = null;
	try {
		const [detail, lts] = await Promise.all([get<RequestDetail>(`/requests/${rid}`), get<LeaveType[]>('/leave-types')]);
		d.value = detail;
		leaveTypes.value = lts;
	} catch (e) {
		error.value = e instanceof ApiError ? e.code : 'unknown';
	}
}
watch(id, load, { immediate: true });

const tz = computed(() => session.tz);
const capitalize = (s: string) => s.replace(/^./, (c) => c.toUpperCase());
const deducts = computed(() => !!d.value && d.value.kind === 'leave' && !!leaveTypes.value.find((lt) => lt.id === d.value?.leave_type_id)?.deducts_quota);
const pb = computed(() => (d.value?.balance && deducts.value ? pendingBalance(d.value.balance, d.value.days, d.value.status) : null));

/** Label/value rows of the Details section, by kind. */
const facts = computed(() => {
	const r = d.value;
	if (!r) return [];
	const out: { label: string; value: string }[] = [];
	const add = (label: string, value: string) => out.push({ label, value });
	const day = () => add(t('requests.form.date'), formatDate(r.start_date, { weekday: true }));
	if (r.kind === 'correction') {
		const c = correctionSummary(r);
		day();
		add(t('requests.correction.recorded'), c.recorded);
		add(t('requests.correction.requested'), c.requested);
	} else if (r.kind === 'profile') {
		for (const c of profileChanges(r)) add(c.label, c.to);
	} else if (r.kind === 'reimbursement') {
		add(t('requests.form.category'), categoryLabel(r.category_code, r.category_name));
		day();
		add(t('requests.form.amount'), formatRupiah(r.amount ?? 0));
		if (r.status === 'approved') add(t('requests.payment_status'), r.paid_at ? t('status.paid') : t('status.unpaid'));
	} else if (r.kind === 'overtime') {
		day();
		add(t('requests.hours'), `${timeRange(r)} · ${formatDuration(overtimeMinutes(r.start_min ?? 0, r.end_min ?? 0))}`);
	} else {
		// Figma 09.22: "22–24 Des 2026"
		add(t('requests.dates'), formatRange(r.start_date, r.end_date));
		if (r.status === 'rejected' || r.status === 'cancelled') add(t('requests.form.type'), `${kindLabel(r)} · ${t('common.days', { n: r.days })}`);
		else add(t('requests.duration'), t('requests.work_days', { n: r.days }));
		if (pb.value) add(t('requests.my.balance'), t('requests.balance_change_short', { before: signed(pb.value.before), after: signed(pb.value.after) }));
	}
	return out;
});
const reasonLabel = computed(() => (d.value?.kind === 'overtime' || d.value?.kind === 'reimbursement' ? t('requests.form.description') : t('common.reason')));

const cancelWhat = computed(() => {
	const r = d.value;
	if (!r) return '';
	if (r.kind === 'reimbursement') return `${typeName(r)} ${formatRupiah(r.amount ?? 0)}`;
	return `${typeName(r)} ${r.kind === 'correction' || r.kind === 'profile' ? requestWhen(r) : shortRange(r.start_date, r.end_date)}`;
});

async function cancel() {
	if (!d.value) return;
	busy.value = true;
	try {
		await post(`/me/requests/${d.value.id}/cancel`, {});
		confirmOpen.value = false;
		toast.show(t('requests.my.cancelled_toast'));
		await load(d.value.id);
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
