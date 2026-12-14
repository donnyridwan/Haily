<!-- Payslip body (Figma 06.6 slip panel). Reference notes are never printed on a slip. -->
<script lang="ts">
	import { formatMonth } from '#lib/format.js';
	import { formatRupiah, t } from '#lib/i18n/index.svelte.js';
	import { initials } from '#lib/session.svelte.js';
	import { formatAmount, sumLines } from './money.js';
	import type { Slip } from './types.js';

	let { slip }: { slip: Slip } = $props();
	const item = $derived(slip.item);
</script>

<div class="slip">
	<div class="biz">
		<span class="logo">{initials(slip.business_name)}</span>
		<span class="col">
			<span class="medium">{slip.business_name}</span>
			<span class="small muted">{t('payroll.slip_heading', { period: formatMonth(slip.period.year, slip.period.month) })}</span>
		</span>
	</div>
	<dl class="kv">
		<dt>{t('payroll.col_name')}</dt>
		<dd>{slip.employee.name}</dd>
		<dt>{t('payroll.position')}</dt>
		<dd>{[slip.employee.position, slip.employee.location_name].filter(Boolean).join(' · ')}</dd>
	</dl>
	<hr />
	<div class="section">
		<span class="label">{t('payroll.earnings')}</span>
		<div class="line"><span>{t('payroll.col_base')}</span><span class="mono">{formatAmount(item.base_salary)}</span></div>
		{#each item.allowances as l, i (i)}
			<div class="line"><span>{l.label}</span><span class="mono">{formatAmount(l.amount)}</span></div>
		{/each}
		<div class="line total">
			<span class="medium">{t('payroll.total_earnings')}</span><span class="mono">{formatAmount(item.base_salary + sumLines(item.allowances))}</span>
		</div>
	</div>
	<div class="section">
		<span class="label">{t('payroll.col_deductions')}</span>
		{#each item.deductions as l, i (i)}
			<div class="line"><span>{l.label}</span><span class="mono">{formatAmount(l.amount)}</span></div>
		{:else}
			<div class="line"><span class="muted">{t('payroll.no_lines')}</span><span class="mono">0</span></div>
		{/each}
		<div class="line total">
			<span class="medium">{t('payroll.total_deductions')}</span><span class="mono">{formatAmount(sumLines(item.deductions))}</span>
		</div>
	</div>
	<div class="take-home">
		<span class="medium">{t('payroll.take_home_pay')}</span>
		<span class="big">{formatRupiah(item.take_home)}</span>
	</div>
</div>

<style>
	.slip {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 20px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
	}
	.biz {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.logo {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		flex: none;
		border-radius: var(--radius-md);
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
	}
	.col {
		display: flex;
		flex-direction: column;
	}
	.kv {
		grid-template-columns: 110px 1fr;
		gap: 10px 16px;
	}
	hr {
		width: 100%;
		margin: 0;
		border: 0;
		border-top: 1px solid var(--border-subtle);
	}
	.section {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.line {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		color: var(--text-body);
	}
	.line.total {
		padding-top: 6px;
		border-top: 1px solid var(--border-subtle);
		color: var(--text-primary);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-primary);
	}
	.take-home {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 12px 14px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
	}
	.big {
		font-family: var(--font-mono);
		font-size: 15px;
	}
</style>
