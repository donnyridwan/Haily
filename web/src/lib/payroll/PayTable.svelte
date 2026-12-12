<!--
  Period table (Figma 06.2 / 06.5) on laptop, employee cards (10.7) on phone.
  Draft rows open the edit panel; published rows open the payslip preview.
-->
<script lang="ts">
	import { Avatar, Badge, Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { formatAmount, sumLines } from './money.js';
	import { noteLines } from './notes.js';
	import type { DetailRow, PeriodDetail } from './types.js';

	let {
		rows,
		totals,
		draft,
		onopen
	}: { rows: DetailRow[]; totals: PeriodDetail['totals']; draft: boolean; onopen: (row: DetailRow) => void } = $props();

	const photo = (r: DetailRow) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);
</script>

<table class="table pay hide-phone">
	<colgroup><col class="w-name" /><col class="w-base" /><col class="w-allow" /><col class="w-ded" /><col class="w-take" /><col /><col class={draft ? 'w-more' : 'w-slip'} /></colgroup>
	<thead>
		<tr>
			<th class="name">{t('payroll.col_name')}</th>
			<th class="num">{t('payroll.col_base')}</th>
			<th class="num">{t('payroll.col_allowances')}</th>
			<th class="num">{t('payroll.col_deductions')}</th>
			<th class="num">{t('payroll.col_take_home')}</th>
			<th class="notes">{t('payroll.col_notes')}</th>
			<th class="action"><span class="sr-only">{draft ? t('payroll.edit_pay') : t('payroll.slip')}</span></th>
		</tr>
	</thead>
	<tbody>
		{#each rows as r (r.employee_id)}
			{@const [n1, n2] = noteLines(r.notes)}
			<tr class="clickable" onclick={() => onopen(r)}>
				<td>
					<span class="who"><Avatar name={r.name} src={photo(r)} size={24} /><span class="ellipsis">{r.name}</span></span>
				</td>
				{#if r.item}
					<td class="num body">{formatAmount(r.item.base_salary)}</td>
					<td class="num body">{formatAmount(sumLines(r.item.allowances))}</td>
					<td class="num body">{formatAmount(sumLines(r.item.deductions))}</td>
					<td class="num">{formatAmount(r.item.take_home)}</td>
				{:else}
					<td class="unfilled">{t('payroll.not_filled')}</td>
					<td class="muted">–</td>
					<td class="muted">–</td>
					<td class="muted">–</td>
				{/if}
				<td class="notes">
					<span class="n1">{n1}</span>
					<span class="n2">{n2}</span>
				</td>
				<td class="action">
					{#if draft}
						<button type="button" class="icon-btn" aria-label={`${t('payroll.edit_pay')} · ${r.name}`} onclick={(e) => (e.stopPropagation(), onopen(r))}>
							<Icon name="more" size={16} />
						</button>
					{:else}
						<button type="button" class="slip-btn" onclick={(e) => (e.stopPropagation(), onopen(r))}>
							{t('payroll.slip')}<Icon name="chevronRight" size={14} />
						</button>
					{/if}
				</td>
			</tr>
		{/each}
	</tbody>
	<tfoot>
		<tr>
			<td class="muted total-label">
				{totals.unfilled && draft
					? t('payroll.total_row', { n: rows.length, m: totals.unfilled })
					: t('payroll.total_row_all', { n: rows.length })}
			</td>
			<td class="num">{formatAmount(totals.base_salary)}</td>
			<td class="num">{formatAmount(totals.allowances)}</td>
			<td class="num">{formatAmount(totals.deductions)}</td>
			<td class="num">{formatAmount(totals.take_home)}</td>
			<td></td>
			<td></td>
		</tr>
	</tfoot>
</table>

<ul class="cards hide-laptop">
	{#each rows as r (r.employee_id)}
		{@const [n1, n2] = noteLines(r.notes)}
		<li>
			<button type="button" class="card emp" onclick={() => onopen(r)}>
				<span class="top">
					<Avatar name={r.name} src={photo(r)} size={28} />
					<span class="medium ellipsis grow">{r.name}</span>
					{#if r.item}
						<span class="mono">{formatAmount(r.item.take_home)}</span>
					{:else}
						<Badge tone="yellow" label={t('payroll.not_filled')} />
					{/if}
				</span>
				{#if r.item}
					<span class="breakdown">
						<span><span class="lbl">{t('payroll.base_short')}</span><span class="val">{formatAmount(r.item.base_salary)}</span></span>
						<span><span class="lbl">{t('payroll.col_allowances')}</span><span class="val">{formatAmount(sumLines(r.item.allowances))}</span></span>
						<span><span class="lbl">{t('payroll.col_deductions')}</span><span class="val">{formatAmount(sumLines(r.item.deductions))}</span></span>
					</span>
				{/if}
				<span class="lbl">{n1}{n2 !== '–' ? ` · ${n2}` : ''}</span>
			</button>
		</li>
	{/each}
</ul>

<style>
	/* Figma 06.2 / 06.5: text starts at the column start, 16px gap after it. */
	.pay {
		table-layout: fixed;
	}
	.pay th,
	.pay td {
		padding: 0 16px 0 0;
	}
	.pay td {
		height: 52px;
	}
	.pay tfoot td {
		height: 48px;
	}
	.pay th:first-child,
	.pay td:first-child {
		padding-left: 20px;
	}
	.pay th:last-child,
	.pay td:last-child {
		padding-right: 20px;
		text-align: right;
	}
	.w-name {
		width: 246px;
	}
	.w-base {
		width: 116px;
	}
	.w-allow {
		width: 106px;
	}
	.w-ded {
		width: 100px;
	}
	.w-take {
		width: 120px;
	}
	.w-more {
		width: 36px;
	}
	.w-slip {
		width: 90px;
	}
	.pay th.num {
		font-family: var(--font-sans);
		font-size: var(--text-14);
	}
	.pay th.notes,
	.pay td.notes {
		padding-left: 56px;
	}
	.total-label {
		white-space: nowrap;
	}
	.who {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}
	.body {
		color: var(--text-body);
	}
	.unfilled {
		font-family: var(--font-sans) !important;
		font-size: var(--text-14) !important;
		color: var(--status-yellow-text);
		white-space: nowrap;
	}
	.notes {
		line-height: 1.3;
	}
	.n1,
	.n2 {
		display: block;
	}
	.n2 {
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-secondary);
	}
	.icon-btn,
	.slip-btn {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		border: 0;
		background: none;
		color: var(--text-primary);
		cursor: pointer;
		border-radius: var(--radius-sm);
		padding: 4px;
		margin: -4px;
		font-weight: var(--weight-medium);
		font-size: var(--text-13);
	}
	.slip-btn {
		gap: 8px;
	}
	.icon-btn {
		color: var(--icon-secondary);
	}
	.icon-btn:hover,
	.slip-btn:hover {
		background: var(--bg-muted);
	}
	.cards {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.emp {
		width: 100%;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-radius: var(--radius-lg);
		text-align: left;
		color: inherit;
		cursor: pointer;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-primary);
	}
	.breakdown {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 8px;
		width: 100%;
	}
	.breakdown > span {
		display: flex;
		flex-direction: column;
	}
	.lbl {
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-secondary);
	}
	.val {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-body);
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
