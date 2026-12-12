<!-- One warning letter (03.8 on laptop, 09.32 on phone). -->
<script lang="ts">
	import { Badge, Icon } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { monthsSpan } from './logic.js';
	import type { WarningRow } from './types.js';

	let { w, phone = false }: { w: WarningRow; phone?: boolean } = $props();

	const months = $derived(monthsSpan(w.issued_on, w.valid_until));
	const validity = $derived(
		w.active
			? months
				? t('employees.warnings.valid_until_months', { date: formatDate(w.valid_until), n: months })
				: t('employees.warnings.valid_until', { date: formatDate(w.valid_until) })
			: t('employees.warnings.ended', { date: formatDate(w.valid_until) })
	);
	const fileUrl = $derived(`/api/v1/warnings/${w.id}/file`);
</script>

<article class="wcard" class:compact={phone}>
	<div class="top">
		<span class="level">{t('employees.warnings.level', { n: w.level })}</span>
		<Badge tone={w.active ? 'yellow' : 'gray'} label={t(w.active ? 'employees.warnings.active' : 'employees.warnings.expired')} />
		<span class="spacer"></span>
		<span class="date">{phone ? formatDate(w.issued_on) : t('employees.warnings.issued', { date: formatDate(w.issued_on) })}</span>
	</div>
	<p class="reason">{w.reason}</p>
	<div class="info">
		<span class="row-i"><Icon name="calendar" size={phone ? 13 : 14} />{validity}</span>
		{#if w.file_name && !phone}
			<a class="row-i file" href={fileUrl} download aria-label={t('employees.warnings.download', { name: w.file_name })}><Icon name="paperclip" size={14} />{w.file_name}</a>
		{/if}
	</div>
	{#if w.file_name && phone}
		<a class="attach" href={fileUrl} download>
			<Icon name="file" size={15} />
			<span class="ellipsis grow">{w.file_name}</span>
			<Icon name="download" size={15} label={t('employees.warnings.download', { name: w.file_name })} />
		</a>
	{/if}
</article>

<style>
	.wcard {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 16px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
	}
	.wcard.compact {
		padding: 14px;
		gap: 8px;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.level {
		padding: 2px 8px;
		border-radius: 5px;
		background: var(--bg-inverse);
		color: var(--text-inverse);
		font-size: var(--text-12);
		line-height: var(--lh-12);
		font-weight: var(--weight-medium);
	}
	.date {
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.compact .date {
		font-size: var(--text-12);
	}
	.reason {
		margin: 0;
		color: var(--text-primary);
		overflow-wrap: anywhere;
	}
	.info {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 14px;
	}
	.row-i {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.row-i :global(.icon) {
		color: var(--icon-secondary);
	}
	.file {
		text-decoration: underline;
		text-underline-offset: 2px;
	}
	.attach {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 8px 10px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		text-decoration: none;
		font-size: var(--text-13);
	}
	.attach :global(.icon:first-child) {
		color: var(--status-red-text);
		flex: none;
	}
	.attach :global(.icon:last-child) {
		color: var(--icon-secondary);
		flex: none;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
</style>
