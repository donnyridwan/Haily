<!--
  Edit one employee's pay (Figma 06.3): base salary, allowance and deduction
  lines with free-text labels, live take-home, read-only reference notes.
  Reference notes are information only and never change the amounts.
-->
<script lang="ts">
	import { put, ApiError } from '#lib/api/client.js';
	import { Button, Dialog, Icon, MoneyInput, toast } from '#lib/components/index.js';
	import { formatDuration, formatMonth } from '#lib/format.js';
	import { formatRupiah, t, tError } from '#lib/i18n/index.svelte.js';
	import { cleanLines, takeHome } from './money.js';
	import type { DetailRow, Line, Period } from './types.js';

	let {
		open = $bindable(false),
		period,
		row,
		onsaved
	}: { open?: boolean; period: Period; row: DetailRow | null; onsaved: () => void } = $props();

	let base = $state(0);
	let allowances = $state<Line[]>([]);
	let deductions = $state<Line[]>([]);
	let saving = $state(false);
	let error = $state<ApiError | null>(null);

	/** Reset the form each time the panel opens for a row. */
	$effect(() => {
		if (open && row) {
			base = row.item?.base_salary ?? 0;
			allowances = (row.item?.allowances ?? []).map((l) => ({ ...l }));
			deductions = (row.item?.deductions ?? []).map((l) => ({ ...l }));
			error = null;
		}
	});

	const net = $derived(takeHome(base, allowances, deductions));
	const periodName = $derived(formatMonth(period.year, period.month));
	const a = $derived(row?.notes.attendance);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!row) return;
		saving = true;
		error = null;
		try {
			await put(`/payroll/periods/${period.id}/items/${row.employee_id}`, {
				base_salary: base,
				allowances: cleanLines(allowances),
				deductions: cleanLines(deductions),
				note: row.item?.note ?? ''
			});
			toast.show(t('payroll.saved', { name: row.name }), 'ok');
			open = false;
			onsaved();
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
			if (!error.field) toast.show(tError(error.code), 'error');
		} finally {
			saving = false;
		}
	}
</script>

{#snippet lines(kind: 'allowances' | 'deductions', list: Line[], addLabel: string, placeholder: string)}
	<fieldset class="group">
		<legend class="label">{t(`payroll.${kind}`)}</legend>
		{#each list as line, i (i)}
			<div class="line">
				<input
					class="input name"
					placeholder={placeholder}
					aria-label={t('payroll.line_name', { n: i + 1 })}
					maxlength="60"
					bind:value={line.label}
					aria-invalid={error?.field === kind && line.label.trim() === '' && line.amount !== 0}
				/>
				<span class="amount"><MoneyInput bind:value={line.amount} label={t('payroll.line_amount', { n: i + 1 })} /></span>
				<button type="button" class="trash" aria-label={t('payroll.remove_line', { n: i + 1 })} onclick={() => list.splice(i, 1)}>
					<Icon name="trash" size={15} />
				</button>
			</div>
		{/each}
		{#if error?.field === kind}<span class="field-error">{tError(error.code)}</span>{/if}
		<button type="button" class="add" onclick={() => list.push({ label: '', amount: 0 })}>
			<Icon name="plus" size={14} />{addLabel}
		</button>
	</fieldset>
{/snippet}

<Dialog bind:open panel width={480} title={row ? t('payroll.edit_title', { name: row.name, period: periodName }) : ''}>
	{#if row && a}
		<form id="pay-form" class="form" onsubmit={save}>
			<div class="field">
				<label class="label" for="pay-base">{t('payroll.col_base')}</label>
				<MoneyInput id="pay-base" bind:value={base} invalid={error?.field === 'base_salary'} />
				{#if error?.field === 'base_salary'}<span class="field-error">{tError(error.code)}</span>{/if}
			</div>
			{@render lines('allowances', allowances, t('payroll.add_allowance'), t('payroll.placeholder_allowance'))}
			{@render lines('deductions', deductions, t('payroll.add_deduction'), t('payroll.placeholder_deduction'))}
			<div class="take-home" aria-live="polite">
				<span class="medium">{t('payroll.col_take_home')}</span>
				<span class="mono">{formatRupiah(net)}</span>
			</div>
			<section class="ref" aria-label={t('payroll.ref_title', { period: periodName })}>
				<h3 class="label">{t('payroll.ref_title', { period: periodName })}</h3>
				<p>{t('payroll.ref_attendance', { present: a.present + a.late, late: a.late, absent: a.absent, alfa: a.alfa })}</p>
				{#if a.leave || a.permit || a.sick}
					<p>{t('payroll.ref_leave', { leave: a.leave, permit: a.permit, sick: a.sick })}</p>
				{/if}
				<p>{t('payroll.ref_overtime', { d: row.notes.overtime_minutes ? formatDuration(row.notes.overtime_minutes) : t('time.hours', { h: 0 }) })}</p>
				<p>
					{t('payroll.ref_reimburse', {
						amount: row.notes.unpaid_reimbursement ? formatRupiah(row.notes.unpaid_reimbursement) : '–'
					})}
				</p>
				<p class="hint">{t('payroll.notes_hint')}</p>
			</section>
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="check" type="submit" form="pay-form" disabled={saving}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.group {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	.group legend {
		padding: 0;
		margin-bottom: 8px;
	}
	.line {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.name {
		flex: 1.3;
		min-width: 0;
	}
	.amount {
		flex: 1;
		min-width: 0;
	}
	.trash {
		display: grid;
		place-items: center;
		width: 29px;
		height: 38px;
		flex: none;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		border-radius: var(--radius-md);
		cursor: pointer;
	}
	.trash:hover {
		background: var(--bg-muted);
		color: var(--text-negative);
	}
	.add {
		align-self: flex-start;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 11px 0 9px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		border: 1px solid var(--border-subtle);
		color: var(--text-body);
		cursor: pointer;
	}
	.add:hover {
		background: var(--bg-active);
	}
	.take-home {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 12px 14px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: 15px;
	}
	@media (max-width: 520px) {
		.name {
			flex: 1;
		}
	}
	.ref {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
		border-radius: var(--radius-md);
		border: 1px solid var(--border-default);
	}
	.ref h3 {
		margin: 0;
	}
	.ref p {
		margin: 0;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-body);
	}
	.ref p.hint {
		color: var(--text-secondary);
		font-size: var(--text-12);
	}
</style>
