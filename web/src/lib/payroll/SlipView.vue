<!-- Payslip body (admin preview). Reference notes are never printed on a slip. -->
<template>
	<div class="flex flex-col gap-3.5 rounded-lg border border-outline-gray-2 p-5">
		<div class="flex items-center gap-2.5">
			<span class="grid size-8 flex-none place-items-center rounded bg-surface-gray-9 text-xs font-medium text-ink-gray-1">{{ initials(slip.business_name) }}</span>
			<span class="flex min-w-0 flex-col">
				<span class="truncate text-base-medium text-ink-gray-8">{{ slip.business_name }}</span>
				<span class="text-sm text-ink-gray-5">{{ t('payroll.slip_heading', { period: formatMonth(slip.period.year, slip.period.month) }) }}</span>
			</span>
		</div>
		<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-base">
			<dt class="text-ink-gray-5">{{ t('payroll.col_name') }}</dt>
			<dd class="text-ink-gray-8">{{ slip.employee.name }}</dd>
			<dt class="text-ink-gray-5">{{ t('payroll.position') }}</dt>
			<dd class="text-ink-gray-8">{{ [slip.employee.position, slip.employee.location_name].filter(Boolean).join(' · ') }}</dd>
		</dl>
		<hr class="border-outline-gray-1" />
		<div class="flex flex-col gap-3.5 text-base">
			<span class="text-sm-medium text-ink-gray-5">{{ t('payroll.earnings') }}</span>
			<div class="flex justify-between gap-3 text-ink-gray-7">
				<span>{{ t('payroll.col_base') }}</span><span class="tabular-nums text-ink-gray-8">{{ formatAmount(item.base_salary) }}</span>
			</div>
			<div v-for="(l, i) in item.allowances" :key="i" class="flex justify-between gap-3 text-ink-gray-7">
				<span class="min-w-0 break-words">{{ l.label }}</span><span class="tabular-nums text-ink-gray-8">{{ formatAmount(l.amount) }}</span>
			</div>
			<div class="flex justify-between gap-3 border-t border-outline-gray-1 pt-1.5 text-ink-gray-8">
				<span class="font-medium">{{ t('payroll.total_earnings') }}</span>
				<span class="tabular-nums">{{ formatAmount(item.base_salary + sumLines(item.allowances)) }}</span>
			</div>
		</div>
		<div class="flex flex-col gap-3.5 text-base">
			<span class="text-sm-medium text-ink-gray-5">{{ t('payroll.col_deductions') }}</span>
			<div v-for="(l, i) in item.deductions" :key="i" class="flex justify-between gap-3 text-ink-gray-7">
				<span class="min-w-0 break-words">{{ l.label }}</span><span class="tabular-nums text-ink-gray-8">{{ formatAmount(l.amount) }}</span>
			</div>
			<div v-if="!item.deductions.length" class="flex justify-between gap-3">
				<span class="text-ink-gray-5">{{ t('payroll.no_lines') }}</span><span class="tabular-nums text-ink-gray-8">0</span>
			</div>
			<div class="flex justify-between gap-3 border-t border-outline-gray-1 pt-1.5 text-ink-gray-8">
				<span class="font-medium">{{ t('payroll.total_deductions') }}</span>
				<span class="tabular-nums">{{ formatAmount(sumLines(item.deductions)) }}</span>
			</div>
		</div>
		<div class="flex items-center justify-between gap-3 rounded bg-surface-gray-2 px-3.5 py-3 text-ink-gray-8">
			<span class="text-base-medium">{{ t('payroll.take_home_pay') }}</span>
			<span class="text-lg tabular-nums">{{ formatRupiah(item.take_home) }}</span>
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { formatMonth } from '#lib/format.js';
import { formatRupiah, t } from '#lib/i18n/index.js';
import { initials } from '#lib/session.js';
import { formatAmount, sumLines } from './money.js';
import type { Slip } from './types.js';

const props = defineProps<{ slip: Slip }>();
const item = computed(() => props.slip.item);
</script>
