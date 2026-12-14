<!--
  Edit one employee's pay: base salary, allowance and deduction lines with
  free-text labels, live take-home, read-only reference notes.
  Reference notes are information only and never change the amounts.
-->
<template>
	<Modal v-model:open="open" size="xl" :title="row ? t('payroll.edit_title', { name: row.name, period: periodName }) : ''">
		<form v-if="row" id="pay-form" class="flex flex-col gap-4" @submit.prevent="save">
			<div class="flex flex-col gap-1.5">
				<label class="text-xs text-ink-gray-5" for="pay-base">{{ t('payroll.col_base') }}</label>
				<MoneyInput id="pay-base" v-model="base" :invalid="error?.field === 'base_salary'" />
				<ErrorMessage v-if="error?.field === 'base_salary'" :message="tError(error.code)" />
			</div>
			<fieldset v-for="g in groups" :key="g.kind" class="flex min-w-0 flex-col gap-2">
				<legend class="mb-2 text-xs text-ink-gray-5">{{ t(`payroll.${g.kind}`) }}</legend>
				<div v-for="(line, i) in g.list" :key="i" class="flex items-center gap-2">
					<TextInput
						v-model="line.label"
						class="min-w-0 flex-1"
						:placeholder="g.placeholder"
						:aria-label="t('payroll.line_name', { n: i + 1 })"
						maxlength="60"
						:aria-invalid="(error?.field === g.kind && line.label.trim() === '' && line.amount !== 0) || undefined"
					/>
					<MoneyInput v-model="line.amount" class="w-36 min-w-0 flex-none max-md:w-32" :label="t('payroll.line_amount', { n: i + 1 })" />
					<Button variant="ghost" :aria-label="t('payroll.remove_line', { n: i + 1 })" @click="g.list.splice(i, 1)">
						<template #icon><Icon name="trash" :size="15" /></template>
					</Button>
				</div>
				<ErrorMessage v-if="error?.field === g.kind" :message="tError(error.code)" />
				<Button class="self-start" :label="g.add" @click="g.list.push({ label: '', amount: 0 })">
					<template #prefix><Icon name="plus" :size="14" /></template>
				</Button>
			</fieldset>
			<div class="flex items-center justify-between gap-3 rounded bg-surface-gray-2 px-3.5 py-3 text-ink-gray-8" aria-live="polite">
				<span class="text-base-medium">{{ t('payroll.col_take_home') }}</span>
				<span class="text-lg tabular-nums">{{ formatRupiah(net) }}</span>
			</div>
			<section class="flex flex-col gap-1.5 rounded border border-outline-gray-2 px-3.5 py-3" :aria-label="t('payroll.ref_title', { period: periodName })">
				<h3 class="text-xs text-ink-gray-5">{{ t('payroll.ref_title', { period: periodName }) }}</h3>
				<p class="text-p-sm text-ink-gray-7">{{ t('payroll.ref_attendance', { present: a.present + a.late, late: a.late, absent: a.absent, alfa: a.alfa }) }}</p>
				<p v-if="a.leave || a.permit || a.sick" class="text-p-sm text-ink-gray-7">{{ t('payroll.ref_leave', { leave: a.leave, permit: a.permit, sick: a.sick }) }}</p>
				<p class="text-p-sm text-ink-gray-7">
					{{ t('payroll.ref_overtime', { d: row.notes.overtime_minutes ? formatDuration(row.notes.overtime_minutes) : t('time.hours', { h: 0 }) }) }}
				</p>
				<p class="text-p-sm text-ink-gray-7">
					{{ t('payroll.ref_reimburse', { amount: row.notes.unpaid_reimbursement ? formatRupiah(row.notes.unpaid_reimbursement) : '–' }) }}
				</p>
			</section>
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="pay-form" :loading="saving" :label="t('common.save')">
					<template #prefix><Icon name="check" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import { ApiError, put } from '#lib/api/client.js';
import { Icon, Modal, MoneyInput, toast } from '#lib/components/index.js';
import { formatDuration, formatMonth } from '#lib/format.js';
import { formatRupiah, t, tError } from '#lib/i18n/index.js';
import { cleanLines, takeHome } from './money.js';
import type { DetailRow, Line, Period } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ period: Period; row: DetailRow | null }>();
const emit = defineEmits<{ saved: [] }>();

const base = ref(0);
const allowances = ref<Line[]>([]);
const deductions = ref<Line[]>([]);
const saving = ref(false);
const error = ref<ApiError | null>(null);

/** Reset the form each time the panel opens for a row. */
watch(
	() => [open.value, props.row] as const,
	([isOpen, row]) => {
		if (!isOpen || !row) return;
		base.value = row.item?.base_salary ?? 0;
		allowances.value = (row.item?.allowances ?? []).map((l) => ({ ...l }));
		deductions.value = (row.item?.deductions ?? []).map((l) => ({ ...l }));
		error.value = null;
	},
	{ immediate: true }
);

const net = computed(() => takeHome(base.value, allowances.value, deductions.value));
const periodName = computed(() => formatMonth(props.period.year, props.period.month));
const a = computed(() => props.row!.notes.attendance);
const groups = computed(() => [
	{ kind: 'allowances' as const, list: allowances.value, add: t('payroll.add_allowance'), placeholder: t('payroll.placeholder_allowance') },
	{ kind: 'deductions' as const, list: deductions.value, add: t('payroll.add_deduction'), placeholder: t('payroll.placeholder_deduction') }
]);

async function save() {
	const row = props.row;
	if (!row) return;
	saving.value = true;
	error.value = null;
	try {
		await put(`/payroll/periods/${props.period.id}/items/${row.employee_id}`, {
			base_salary: base.value,
			allowances: cleanLines(allowances.value),
			deductions: cleanLines(deductions.value),
			note: row.item?.note ?? ''
		});
		toast.show(t('payroll.saved', { name: row.name }), 'ok');
		open.value = false;
		emit('saved');
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		if (!error.value.field) toast.show(tError(error.value.code), 'error');
	} finally {
		saving.value = false;
	}
}
</script>
