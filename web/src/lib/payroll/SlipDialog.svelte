<!-- Payslip preview for Admin (Figma 06.6), with the PDF in the current language. -->
<script lang="ts">
	import { get, ApiError } from '#lib/api/client.js';
	import { Dialog } from '#lib/components/index.js';
	import { formatDate, formatMonth, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import DownloadLink from './DownloadLink.svelte';
	import SlipView from './SlipView.svelte';
	import type { Slip } from './types.js';

	let { open = $bindable(false), periodId, employeeId, name }: { open?: boolean; periodId: number; employeeId: number | null; name: string } = $props();

	let slip = $state<Slip | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		if (!open || employeeId === null) return;
		slip = null;
		error = null;
		get<Slip>(`/payroll/periods/${periodId}/slips/${employeeId}`)
			.then((s) => (slip = s))
			.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
	});

	const sub = $derived.by(() => {
		if (!slip) return '';
		const period = formatMonth(slip.period.year, slip.period.month);
		const at = slip.period.published_at;
		return at ? t('payroll.slip_sub', { period, date: formatDate(isoDate(new Date(at), session.tz)) }) : period;
	});
</script>

<Dialog bind:open width={520} title={t('payroll.slip_title', { name })}>
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !slip}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		<p class="sub">{sub}</p>
		<SlipView {slip} />
	{/if}
	{#snippet footer()}
		{#if slip && employeeId !== null}
			<DownloadLink variant="primary" href={`/api/v1/payroll/periods/${periodId}/slips/${employeeId}/pdf?lang=${i18n.locale}`}>
				{t('payroll.download_pdf')}
			</DownloadLink>
		{/if}
	{/snippet}
</Dialog>

<style>
	.sub {
		margin: -4px 0 0;
		color: var(--text-secondary);
		font-size: var(--text-13);
	}
</style>
