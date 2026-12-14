<!--
  Pay table of one period, edge to edge. Laptop: name, amounts, reference notes, sticky totals row;
  phone: one card-like row per employee. Draft rows open the edit panel,
  published rows open the payslip preview.
-->
<template>
	<!-- Scrolls sideways only where 860px does not fit next to the sidebar; from xl the
	     page scrolls, so the totals row can stick to the bottom. -->
	<div class="md:max-xl:overflow-x-auto">
		<List :columns="columns" class="list-row-px-4 md:min-w-[860px] md:list-row-px-5">
			<ListHeader v-if="!viewport.phone">
				<ListHeaderCell>{{ t('payroll.col_name') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_base') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_allowances') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_deductions') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_take_home') }}</ListHeaderCell>
				<ListHeaderCell class="pl-6">{{ t('payroll.col_notes') }}</ListHeaderCell>
				<ListHeaderCell><span class="sr-only">{{ draft ? t('payroll.edit_pay') : t('payroll.slip') }}</span></ListHeaderCell>
			</ListHeader>
			<ListRows :items="rows" :row-key="(r: DetailRow) => r.employee_id" v-slot="{ item: r }">
				<ListRow class="py-2.5" @click="emit('open', r)">
					<!-- Phone: name, take-home and a small breakdown. -->
					<ListCell class="md:hidden">
						<span class="flex min-w-0 flex-1 flex-col gap-2">
							<span class="flex items-center gap-2.5">
								<Avatar :name="r.name" :src="photo(r)" size="md" />
								<span class="min-w-0 flex-1 truncate text-base-medium text-ink-gray-8">{{ r.name }}</span>
								<span v-if="r.item" class="text-base tabular-nums text-ink-gray-8">{{ formatAmount(r.item.take_home) }}</span>
								<StatusBadge v-else tone="amber" :label="t('payroll.not_filled')" />
							</span>
							<span v-if="r.item" class="grid grid-cols-3 gap-2">
								<span v-for="b in breakdown(r.item)" :key="b.label" class="flex min-w-0 flex-col">
									<span class="truncate text-xs text-ink-gray-5">{{ b.label }}</span>
									<span class="text-xs tabular-nums text-ink-gray-7">{{ formatAmount(b.amount) }}</span>
								</span>
							</span>
							<span class="text-xs text-ink-gray-5">{{ phoneNotes(r) }}</span>
						</span>
					</ListCell>
					<!-- Laptop cells -->
					<ListCell class="gap-2 max-md:hidden">
						<Avatar :name="r.name" :src="photo(r)" size="sm" />
						<span class="truncate text-base text-ink-gray-8">{{ r.name }}</span>
					</ListCell>
					<template v-if="r.item">
						<ListCell class="justify-end text-base tabular-nums text-ink-gray-7 max-md:hidden">{{ formatAmount(r.item.base_salary) }}</ListCell>
						<ListCell class="justify-end text-base tabular-nums text-ink-gray-7 max-md:hidden">{{ formatAmount(sumLines(r.item.allowances)) }}</ListCell>
						<ListCell class="justify-end text-base tabular-nums text-ink-gray-7 max-md:hidden">{{ formatAmount(sumLines(r.item.deductions)) }}</ListCell>
						<ListCell class="justify-end text-base tabular-nums text-ink-gray-8 max-md:hidden">{{ formatAmount(r.item.take_home) }}</ListCell>
					</template>
					<template v-else>
						<ListCell class="justify-end whitespace-nowrap text-base text-ink-amber-7 max-md:hidden">{{ t('payroll.not_filled') }}</ListCell>
						<ListCell class="justify-end text-ink-gray-4 max-md:hidden">–</ListCell>
						<ListCell class="justify-end text-ink-gray-4 max-md:hidden">–</ListCell>
						<ListCell class="justify-end text-ink-gray-4 max-md:hidden">–</ListCell>
					</template>
					<ListCell class="pl-6 max-md:hidden">
						<span class="flex min-w-0 flex-col">
							<span class="truncate text-sm text-ink-gray-7">{{ noteLines(r.notes)[0] }}</span>
							<span class="truncate text-xs text-ink-gray-5">{{ noteLines(r.notes)[1] }}</span>
						</span>
					</ListCell>
					<ListCell class="justify-end text-ink-gray-5">
						<Icon v-if="draft" name="more" :size="16" />
						<span v-else class="flex items-center gap-1 text-sm-medium text-ink-gray-8 max-md:hidden">
							{{ t('payroll.slip') }}<Icon name="chevronRight" :size="14" />
						</span>
						<Icon v-if="!draft" name="chevronRight" :size="14" class="md:hidden" />
					</ListCell>
				</ListRow>
			</ListRows>
			<ListRow v-if="!viewport.phone" class="sticky bottom-0 z-[1] border-t border-outline-gray-2 bg-surface-base py-2.5">
				<ListCell class="whitespace-nowrap text-sm text-ink-gray-5">
					{{ totals.unfilled && draft ? t('payroll.total_row', { n: rows.length, m: totals.unfilled }) : t('payroll.total_row_all', { n: rows.length }) }}
				</ListCell>
				<ListCell class="justify-end text-base tabular-nums text-ink-gray-8">{{ formatAmount(totals.base_salary) }}</ListCell>
				<ListCell class="justify-end text-base tabular-nums text-ink-gray-8">{{ formatAmount(totals.allowances) }}</ListCell>
				<ListCell class="justify-end text-base tabular-nums text-ink-gray-8">{{ formatAmount(totals.deductions) }}</ListCell>
				<ListCell class="justify-end text-base tabular-nums text-ink-gray-8">{{ formatAmount(totals.take_home) }}</ListCell>
				<ListCell />
				<ListCell />
			</ListRow>
		</List>
	</div>
</template>

<script setup lang="ts">
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { Avatar, Icon, StatusBadge } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import { formatAmount, sumLines } from './money.js';
import { noteLines } from './notes.js';
import type { DetailRow, Item, PeriodDetail } from './types.js';

defineProps<{ rows: DetailRow[]; totals: PeriodDetail['totals']; draft: boolean }>();
const emit = defineEmits<{ open: [row: DetailRow] }>();

const columns = {
	base: ['minmax(0,1fr)', 'auto'],
	md: ['minmax(180px,1.2fr)', '110px', '100px', '100px', '110px', 'minmax(0,1.6fr)', '64px']
};

const photo = (r: DetailRow) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);
const breakdown = (i: Item) => [
	{ label: t('payroll.base_short'), amount: i.base_salary },
	{ label: t('payroll.col_allowances'), amount: sumLines(i.allowances) },
	{ label: t('payroll.col_deductions'), amount: sumLines(i.deductions) }
];
function phoneNotes(r: DetailRow): string {
	const [n1, n2] = noteLines(r.notes);
	return n2 === '–' ? n1 : `${n1} · ${n2}`;
}
</script>
