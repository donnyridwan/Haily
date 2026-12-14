<!-- Employee: my requests with the leave balance (09.14, empty 09.15, choose type 09.16). -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { get, ApiError } from '#lib/api/client.js';
	import { Badge, Button, Icon, requestTone } from '#lib/components/index.js';
	import { formatDuration } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import Sheet from '#lib/requests/Sheet.svelte';
	import TypePicker from '#lib/requests/TypePicker.svelte';
	import { dayWord, formBalance, kindIcon, overtimeMinutes, requestTitle, shortRange } from '#lib/requests/logic.js';
	import type { Balance, RequestRow } from '#lib/requests/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let rows = $state<RequestRow[] | null>(null);
	let balance = $state<Balance | null>(null);
	let error = $state('');
	let picking = $state(false);

	async function load() {
		error = '';
		try {
			const [r, b] = await Promise.all([get<RequestRow[]>('/me/requests'), get<{ year: number; balance: Balance }>('/me/leave-balance')]);
			rows = r;
			balance = b.balance;
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	onMount(load);

	const left = $derived(balance ? formBalance(balance, 0).before : null);

	function meta(r: RequestRow): string {
		if (r.status === 'cancelled') return t('requests.my.cancelled_by_you');
		switch (r.kind) {
			case 'overtime':
				return formatDuration(overtimeMinutes(r.start_min ?? 0, r.end_min ?? 0));
			case 'reimbursement': {
				const date = shortRange(r.start_date, r.start_date);
				if (r.status !== 'approved') return date;
				return `${date} · ${(r.paid_at ? t('status.paid') : t('status.unpaid')).toLocaleLowerCase()}`;
			}
			default:
				if (r.status === 'pending') return t('requests.my.days_submitted', { n: r.days, when: dayWord(r.created_at, session.tz) });
				if (r.status === 'rejected' && r.decision_note) return r.decision_note;
				return r.reason || (r.attachment_name ? t('requests.list.attached') : t('common.days', { n: r.days }));
		}
	}
</script>

<PageHeader title={t('nav.requests')} />

<div class="content page">
	{#if balance}
		<div class="card balance">
			<div class="bal-row">
				<div class="bal-main">
					<span class="hint">{t('requests.my.balance_label')}</span>
					<span class="bal-num"><span class="big">{left}</span><span class="hint">{t('requests.my.of_days', { n: balance.quota })}</span></span>
				</div>
				<span class="small muted">{t('requests.my.resets')}</span>
			</div>
			<div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax={balance.quota} aria-valuenow={Math.max(0, left ?? 0)} aria-label={t('requests.my.balance_label')}>
				<span style:width="{balance.quota ? Math.max(0, Math.min(100, ((left ?? 0) / balance.quota) * 100)) : 0}%"></span>
			</div>
		</div>
	{/if}

	{#if error}
		<p class="field-error" role="alert">{error}</p>
		<div><Button variant="secondary" size="md" onclick={load}>{t('common.retry')}</Button></div>
	{:else if !rows}
		<p class="hint">{t('common.loading')}</p>
	{:else if rows.length === 0}
		<div class="empty">
			<span class="tile"><Icon name="inbox" size={22} /></span>
			<p class="empty-title">{t('requests.my.empty_title')}</p>
			<p class="muted empty-text">{t('requests.my.empty_text')}</p>
		</div>
	{:else}
		<ul class="card list">
			{#each rows as r (r.id)}
				<li>
					<a class="req" href="/me/requests/{r.id}">
						<span class="itile"><Icon name={kindIcon(r)} size={15} /></span>
						<span class="list-main">
							<span class="ellipsis">{requestTitle(r)}</span>
							<span class="small muted ellipsis">{meta(r)}</span>
						</span>
						<Badge tone={requestTone(r.status)} label={t(`status.${r.status}`)} />
					</a>
				</li>
			{/each}
		</ul>
	{/if}

	<!-- With no rows the empty state takes the free space, centred (Figma 09.15). -->
	{#if rows?.length !== 0}<span class="spacer"></span>{/if}
	<Button size="lg" full onclick={() => (picking = true)}>{t('requests.my.request')}</Button>
</div>

<Sheet bind:open={picking} title={t('requests.pick.title')}>
	<TypePicker {left} />
</Sheet>

<style>
	.page {
		flex: 1;
		gap: 12px;
	}
	.balance {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 14px;
	}
	.bal-row {
		display: flex;
		align-items: flex-end;
		gap: 6px;
	}
	.bal-main {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.bal-num {
		display: flex;
		align-items: baseline;
		gap: 6px;
	}
	.big {
		font-size: var(--text-24);
		line-height: var(--lh-24);
		font-weight: var(--weight-medium);
	}
	.bar {
		height: 6px;
		border-radius: 3px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.bar span {
		display: block;
		height: 100%;
		background: var(--chart-line);
		border-radius: 3px;
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		overflow: hidden;
	}
	.list > li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.req {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 58px;
		padding: 8px 12px;
		color: inherit;
		text-decoration: none;
	}
	.req:hover {
		background: var(--bg-subtle);
	}
	.itile {
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		flex: none;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.empty {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		text-align: center;
		padding: 32px 0;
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
	.empty-title {
		margin: 0;
		font-size: 16px;
		font-weight: var(--weight-medium);
	}
	.empty-text {
		margin: 0;
		max-width: 280px;
	}
</style>
