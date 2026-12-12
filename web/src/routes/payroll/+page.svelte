<!-- Payroll · periods (Figma 06.1; phone: table rows become cards). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { get, post, ApiError } from '#lib/api/client.js';
	import { Badge, Button, Empty, Icon, toast } from '#lib/components/index.js';
	import { formatDate, formatMonth, isoDate } from '#lib/format.js';
	import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import DownloadLink from '#lib/payroll/DownloadLink.svelte';
	import { periodStatus } from '#lib/payroll/notes.js';
	import type { Period, PeriodList } from '#lib/payroll/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const firstName = (name: string | null) => (name ?? '').trim().split(/\s+/)[0] || '–';

	let data = $state<PeriodList | null>(null);
	let error = $state<string | null>(null);
	let opening = $state(false);

	async function load() {
		error = null;
		try {
			data = await get<PeriodList>('/payroll/periods');
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	load();

	const day = (ts: string) => formatDate(isoDate(new Date(ts), session.tz));
	const nextName = $derived(data ? formatMonth(data.next.year, data.next.month) : '');

	function publishedText(p: Period, filled: number, employees: number): string {
		if (p.status === 'draft') return t('payroll.not_yet_filled', { n: filled, total: employees });
		if (p.reopened_at) return t('payroll.reopened_by', { date: day(p.reopened_at), name: firstName(p.reopened_by_name) });
		return t('payroll.published_by', { date: p.published_at ? day(p.published_at) : '–', name: firstName(p.published_by_name) });
	}

	async function open() {
		if (!data) return;
		opening = true;
		try {
			const r = await post<{ id: number }>('/payroll/periods', data.next);
			await goto(`/payroll/${r.id}`);
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			opening = false;
		}
	}
</script>

<PageHeader title={t('payroll.title')} />

{#if error}
	<div class="content"><p class="note" data-tone="red">{error} <button type="button" class="link" onclick={load}>{t('common.retry')}</button></p></div>
{:else if !data}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else}
	<div class="toolbar">
		<span class="body">{t('payroll.periods_lead')}</span>
		<span class="spacer"></span>
		<Button size="md" icon="plus" disabled={opening} onclick={open}>{t('payroll.open_period', { month: nextName })}</Button>
	</div>
	{#if data.rows.length === 0}
		<Empty icon="wallet" title={t('payroll.empty_title')} text={t('payroll.empty_text')} />
	{:else}
		<table class="table periods">
			<colgroup><col /><col class="w-status" /><col class="w-emp" /><col class="w-total" /><col class="w-pub" /><col class="w-act" /></colgroup>
			<thead>
				<tr>
					<th>{t('payroll.col_period')}</th>
					<th>{t('payroll.col_status')}</th>
					<th class="num">{t('payroll.col_employees')}</th>
					<th class="num">{t('payroll.col_total')}</th>
					<th>{t('payroll.col_published')}</th>
					<th class="act"><span class="sr-only">{t('payroll.col_actions')}</span></th>
				</tr>
			</thead>
			<tbody>
				{#each data.rows as r (r.period.id)}
					{@const st = periodStatus(r.period)}
					<tr class="clickable" onclick={() => goto(`/payroll/${r.period.id}`)}>
						<td data-label={t('payroll.col_period')}>
							<a class="period" href={`/payroll/${r.period.id}`} onclick={(e) => e.stopPropagation()}>
								<Icon name="calendar" size={14} />{formatMonth(r.period.year, r.period.month)}
							</a>
						</td>
						<td data-label={t('payroll.col_status')}><Badge tone={st.tone} label={st.label} /></td>
						<td class="num" data-label={t('payroll.col_employees')}>{r.employees}</td>
						<td class="num" data-label={t('payroll.col_total')}>{formatRupiah(r.total_take_home)}</td>
						<td class:muted={r.period.status === 'draft'} class="body" data-label={t('payroll.col_published')}>
							{publishedText(r.period, r.filled, r.employees)}
						</td>
						<td class="act">
							{#if r.period.status === 'draft'}
								<a class="continue" href={`/payroll/${r.period.id}`} onclick={(e) => e.stopPropagation()}>
									{t('payroll.continue')}<Icon name="chevronRight" size={14} />
								</a>
							{:else}
								<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
								<span onclick={(e) => e.stopPropagation()}>
									<DownloadLink variant="ghost" href={`/api/v1/payroll/periods/${r.period.id}/export?lang=${i18n.locale}`}>
										{t('payroll.summary')}
									</DownloadLink>
								</span>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}
{/if}

<style>
	.body {
		color: var(--text-body);
	}
	.body.muted {
		color: var(--text-secondary);
	}
	/* Figma 06.1: text starts at the column start, 16px gap after it. */
	.periods {
		table-layout: fixed;
	}
	.periods th,
	.periods td {
		padding: 0 16px 0 0;
	}
	.periods td {
		height: 52px;
	}
	.periods th:first-child,
	.periods td:first-child {
		padding-left: 20px;
	}
	.periods th:last-child,
	.periods td:last-child {
		padding-right: 20px;
	}
	.w-status {
		width: 166px;
	}
	.w-emp {
		width: 116px;
	}
	.w-total {
		width: 176px;
	}
	.w-pub {
		width: 216px;
	}
	.w-act {
		width: 160px;
	}
	.periods th.num {
		font-family: var(--font-sans);
		font-size: var(--text-14);
	}
	.period {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--text-primary);
		text-decoration: none;
	}
	.period :global(svg) {
		color: var(--icon-secondary);
	}
	.act {
		text-align: right;
	}
	.continue {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		color: var(--text-primary);
		font-weight: var(--weight-medium);
		font-size: var(--text-13);
		text-decoration: none;
	}
	.link {
		border: 0;
		background: none;
		padding: 0;
		color: inherit;
		text-decoration: underline;
		cursor: pointer;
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
