<!-- Employee · payslips list (Figma 09.24) and empty state (09.26). -->
<script lang="ts">
	import { get, ApiError } from '#lib/api/client.js';
	import { Icon } from '#lib/components/index.js';
	import { formatDate, formatMonth, isoDate } from '#lib/format.js';
	import { formatRupiah, t, tError } from '#lib/i18n/index.svelte.js';
	import type { MySlip } from '#lib/payroll/types.js';
	import { session } from '#lib/session.svelte.js';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let slips = $state<MySlip[] | null>(null);
	let error = $state<string | null>(null);

	get<MySlip[]>('/me/payslips')
		.then((s) => (slips = s))
		.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));

	/** Slips with an unread "payslip published" notification count as new. */
	const unread = $derived(new Set(notifications.rows.filter((n) => !n.read_at && n.link).map((n) => n.link)));

	function published(s: MySlip): string {
		const date = s.published_at ? formatDate(isoDate(new Date(s.published_at), session.tz), { year: false }) : '–';
		return s.corrected ? t('payslips.published_corrected', { date }) : t('payslips.published_on', { date });
	}

	/** The month after the newest slip, or the current month: its slip comes once Admin publishes. */
	const upcoming = $derived.by(() => {
		const today = isoDate(new Date(), session.tz);
		let [y, m] = today.split('-').map(Number);
		const newest = slips?.[0];
		if (newest && newest.year * 12 + newest.month >= y * 12 + m) [y, m] = newest.month === 12 ? [newest.year + 1, 1] : [newest.year, newest.month + 1];
		return formatMonth(y, m).split(' ')[0];
	});
</script>

<PageHeader title={t('payslips.title')} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !slips}
		<p class="hint">{t('common.loading')}</p>
	{:else if slips.length === 0}
		<div class="empty">
			<span class="tile"><Icon name="wallet" size={22} /></span>
			<p class="title">{t('payslips.empty_title')}</p>
			<p class="text">{t('payslips.empty_text')}</p>
		</div>
	{:else}
		<ul class="list card">
			{#each slips as s (s.period_id)}
				{@const isNew = unread.has(`/me/payslips/${s.period_id}`)}
				<li class:new={isNew}>
					<a class="list-item" href={`/me/payslips/${s.period_id}`}>
						<span class="icon"><Icon name="wallet" size={15} /></span>
						<span class="list-main">
							<span class="medium month">
								{formatMonth(s.year, s.month)}
								{#if isNew}<span class="dot" aria-hidden="true"></span><span class="sr-only">{t('payslips.new')}</span>{/if}
							</span>
							<span class="small muted">{published(s)}</span>
						</span>
						<span class="amount">{formatRupiah(s.take_home)}</span>
						<Icon name="chevronRight" size={14} />
					</a>
				</li>
			{/each}
		</ul>
		<p class="hint">{t('payslips.footnote', { month: upcoming })}</p>
	{/if}
</div>

<style>
	.list {
		overflow: hidden;
		border-radius: var(--radius-lg);
	}
	.list-item {
		min-height: 60px;
		gap: 10px;
		padding: 0 14px;
	}
	.list-item :global(svg:last-child) {
		color: var(--icon-secondary);
	}
	li.new {
		background: var(--bg-subtle);
	}
	.icon {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		flex: none;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.month {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}
	.dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--chart-line);
	}
	.amount {
		font-family: var(--font-mono);
		font-size: var(--text-13);
	}
	.hint {
		margin: 0;
	}
	/* Figma 09.26: the empty state sits in the middle of the screen. */
	.phone:has(.empty) {
		flex: 1;
	}
	.empty {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		padding: 0 0 16px;
		text-align: center;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 48px;
		height: 48px;
		border-radius: 14px;
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.title {
		margin: 0;
		font-size: 16px;
		font-weight: var(--weight-medium);
	}
	.text {
		margin: 0;
		max-width: 280px;
		color: var(--text-secondary);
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
