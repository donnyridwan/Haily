<!--
  Employee · payslip detail. `id` is the payroll period id (notifications link to
  /me/payslips/{period id}). Employees read only their own published slip; the PDF
  comes in the user's language (laptop: header action; phone: button below the slip).
-->
<template>
	<PageHeader :title="slip ? t('payslips.detail_title', { period }) : t('payslips.title')" back="/me/payslips" :bell="false">
		<DownloadLink v-if="slip && !viewport.phone" :href="pdfHref">{{ t('payroll.download_pdf') }}</DownloadLink>
	</PageHeader>
	<Page size="narrow">
		<ErrorMessage v-if="errorText" :message="errorText" />
		<p v-else-if="!slip" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<template v-else>
			<section class="flex flex-col gap-1.5 border-b border-outline-gray-1 pb-5">
				<div class="mb-1.5 flex items-center gap-2.5">
					<span class="grid size-7 flex-none place-items-center rounded bg-surface-gray-9 text-2xs font-medium text-ink-gray-1">{{ initials(slip.business_name) }}</span>
					<span class="flex min-w-0 flex-col">
						<span class="truncate text-sm-medium text-ink-gray-8">{{ slip.business_name }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ [slip.employee.name, slip.employee.position].filter(Boolean).join(' · ') }}</span>
					</span>
				</div>
				<span class="text-sm text-ink-gray-5">{{ t('payroll.take_home_pay') }}</span>
				<span class="text-3xl-medium text-ink-gray-9">{{ formatRupiah(slip.item.take_home) }}</span>
			</section>

			<Section v-for="s in sections" :key="s.title" :title="s.title">
				<div class="divide-y divide-outline-gray-1">
					<div v-for="(l, i) in s.lines" :key="i" class="flex min-h-[38px] items-center justify-between gap-3 py-2 text-base text-ink-gray-7">
						<span class="min-w-0 break-words" :class="{ 'text-ink-gray-5': l.muted }">{{ l.label }}</span>
						<span class="tabular-nums text-ink-gray-8">{{ formatAmount(l.amount) }}</span>
					</div>
					<div class="flex min-h-10 items-center justify-between gap-3 border-t border-outline-gray-2 text-base text-ink-gray-8">
						<span class="font-medium">{{ s.totalLabel }}</span>
						<span class="tabular-nums">{{ formatAmount(s.total) }}</span>
					</div>
				</div>
			</Section>

			<p v-if="slip.item.note" class="text-p-sm text-ink-gray-5">{{ slip.item.note }}</p>

			<DownloadLink v-if="viewport.phone" size="lg" full :href="pdfHref">{{ t('payroll.download_pdf') }}</DownloadLink>
		</template>
	</Page>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue';
import { useRoute } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { formatMonth } from '#lib/format.js';
import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.js';
import { Page, Section } from '#lib/layout/index.js';
import DownloadLink from '#lib/payroll/DownloadLink.vue';
import { formatAmount, sumLines } from '#lib/payroll/money.js';
import type { Slip } from '#lib/payroll/types.js';
import { initials, session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const route = useRoute();
const id = computed(() => Number(route.params.id));
const employeeId = computed(() => session.user?.employee_id ?? null);
const { data: slip, error } = useGet<Slip>(() => (employeeId.value === null ? null : `/payroll/periods/${id.value}/slips/${employeeId.value}`));
// A slip that is not published (or not this employee's) answers 404.
const errorText = computed(() => (!error.value ? '' : error.value === 'common.not_found' ? t('payslips.not_found') : tError(error.value)));

/** Opening the slip marks its notification read. */
watch(
	() => notifications.rows.filter((n) => !n.read_at && n.link === `/me/payslips/${id.value}`).map((n) => n.id),
	(ids) => {
		if (ids.length) notifications.read(ids);
	},
	{ immediate: true }
);

const pdfHref = computed(() => `/api/v1/payroll/periods/${id.value}/slips/${employeeId.value}/pdf?lang=${i18n.locale}`);
const period = computed(() => (slip.value ? formatMonth(slip.value.period.year, slip.value.period.month) : ''));
const sections = computed(() => {
	const item = slip.value!.item;
	return [
		{
			title: t('payroll.earnings'),
			lines: [{ label: t('payroll.col_base'), amount: item.base_salary }, ...item.allowances],
			totalLabel: t('payroll.total_earnings'),
			total: item.base_salary + sumLines(item.allowances)
		},
		{
			title: t('payroll.col_deductions'),
			lines: item.deductions.length ? item.deductions : [{ label: t('payroll.no_lines'), amount: 0, muted: true }],
			totalLabel: t('payroll.total_deductions'),
			total: sumLines(item.deductions)
		}
	] as { title: string; lines: { label: string; amount: number; muted?: boolean }[]; totalLabel: string; total: number }[];
});
</script>
