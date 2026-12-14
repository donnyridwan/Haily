<!--
  Employee · payslip detail (Figma 09.25). `id` is the payroll period id
  (notifications link to /me/payslips/{period id}). Employees can read only
  their own published slip; the PDF comes in the user's language.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { get, ApiError } from '#lib/api/client.js';
	import { formatMonth } from '#lib/format.js';
	import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import DownloadLink from '#lib/payroll/DownloadLink.svelte';
	import { formatAmount, sumLines } from '#lib/payroll/money.js';
	import type { Slip } from '#lib/payroll/types.js';
	import { initials, session } from '#lib/session.svelte.js';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const id = $derived(Number(page.params.id));
	const employeeId = $derived(session.user?.employee_id ?? null);
	let slip = $state<Slip | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		if (employeeId === null) return;
		slip = null;
		error = null;
		get<Slip>(`/payroll/periods/${id}/slips/${employeeId}`)
			.then((s) => (slip = s))
			.catch((e) => (error = e instanceof ApiError && e.status === 404 ? t('payslips.not_found') : tError(e instanceof ApiError ? e.code : null)));
	});

	/** Opening the slip marks its notification read. */
	$effect(() => {
		const link = `/me/payslips/${id}`;
		const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
		if (ids.length) notifications.read(ids);
	});

	const period = $derived(slip ? formatMonth(slip.period.year, slip.period.month) : '');
</script>

<PageHeader title={slip ? t('payslips.detail_title', { period }) : t('payslips.title')} back="/me/payslips" bell={false} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !slip}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		<section class="card summary">
			<div class="biz">
				<span class="logo">{initials(slip.business_name)}</span>
				<span class="col">
					<span class="medium name">{slip.business_name}</span>
					<span class="small muted">{[slip.employee.name, slip.employee.position].filter(Boolean).join(' · ')}</span>
				</span>
			</div>
			<span class="label-muted">{t('payroll.take_home_pay')}</span>
			<span class="big">{formatRupiah(slip.item.take_home)}</span>
		</section>

		<section class="card lines" aria-label={t('payroll.earnings')}>
			<h2 class="head">{t('payroll.earnings')}</h2>
			<div class="line"><span>{t('payroll.col_base')}</span><span class="mono">{formatAmount(slip.item.base_salary)}</span></div>
			{#each slip.item.allowances as l, i (i)}
				<div class="line"><span>{l.label}</span><span class="mono">{formatAmount(l.amount)}</span></div>
			{/each}
			<div class="line total">
				<span class="medium">{t('payroll.total_earnings')}</span>
				<span class="mono">{formatAmount(slip.item.base_salary + sumLines(slip.item.allowances))}</span>
			</div>
		</section>

		<section class="card lines" aria-label={t('payroll.col_deductions')}>
			<h2 class="head">{t('payroll.col_deductions')}</h2>
			{#each slip.item.deductions as l, i (i)}
				<div class="line"><span>{l.label}</span><span class="mono">{formatAmount(l.amount)}</span></div>
			{:else}
				<div class="line"><span class="muted">{t('payroll.no_lines')}</span><span class="mono">0</span></div>
			{/each}
			<div class="line total">
				<span class="medium">{t('payroll.total_deductions')}</span>
				<span class="mono">{formatAmount(sumLines(slip.item.deductions))}</span>
			</div>
		</section>

		{#if slip.item.note}<p class="hint">{slip.item.note}</p>{/if}

		<span class="spacer"></span>
		<DownloadLink size="lg" full href={`/api/v1/payroll/periods/${id}/slips/${employeeId}/pdf?lang=${i18n.locale}`}>
			{t('payroll.download_pdf')}
		</DownloadLink>
	{/if}
</div>

<style>
	/* Fills the screen so the PDF button sits at the bottom (Figma 09.25). */
	.phone {
		flex: 1;
		gap: 12px;
	}
	.summary {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 16px;
		border-radius: var(--radius-lg);
	}
	.biz {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-bottom: 6px;
	}
	.logo {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		flex: none;
		border-radius: 7px;
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: 10px;
		font-weight: var(--weight-medium);
	}
	.col {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.name {
		font-size: var(--text-13);
	}
	.label-muted {
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.big {
		font-size: 30px;
		line-height: 1.2;
		font-weight: var(--weight-medium);
	}
	.lines {
		overflow: hidden;
		border-radius: var(--radius-lg);
	}
	.head {
		margin: 0;
		display: flex;
		align-items: center;
		height: 36px;
		padding: 0 14px;
		background: var(--bg-muted);
		border-bottom: 1px solid var(--border-default);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
	}
	.line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		min-height: 38px;
		padding: 0 14px;
		border-bottom: 1px solid var(--border-subtle);
		color: var(--text-body);
	}
	.line.total {
		min-height: 40px;
		border-bottom: 0;
		color: var(--text-primary);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-primary);
	}
	.hint {
		margin: 0;
	}
</style>
