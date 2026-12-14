<!--
  Payroll · one period. Draft (Figma 06.2) with edit panel (06.3) and publish
  confirmation (06.4); published (06.5) with reopen and payslip preview (06.6).
  Phone layout follows 10.7.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { get, post, qs, ApiError } from '#lib/api/client.js';
	import { Badge, Button, Dialog, Empty, Icon, toast } from '#lib/components/index.js';
	import { formatDate, formatMonth, isoDate } from '#lib/format.js';
	import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import DownloadLink from '#lib/payroll/DownloadLink.svelte';
	import EditPayPanel from '#lib/payroll/EditPayPanel.svelte';
	import { periodStatus } from '#lib/payroll/notes.js';
	import PayTable from '#lib/payroll/PayTable.svelte';
	import PublishDialog from '#lib/payroll/PublishDialog.svelte';
	import SlipDialog from '#lib/payroll/SlipDialog.svelte';
	import type { DetailRow, PeriodDetail } from '#lib/payroll/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	type Location = { id: number; name: string };

	const id = $derived(Number(page.params.id));
	let data = $state<PeriodDetail | null>(null);
	let error = $state<string | null>(null);
	let locations = $state<Location[]>([]);
	let locationId = $state('');
	let search = $state('');
	let busy = $state(false);

	let editOpen = $state(false);
	let editRow = $state<DetailRow | null>(null);
	let slipOpen = $state(false);
	let slipRow = $state<DetailRow | null>(null);
	let publishOpen = $state(false);
	let reopenOpen = $state(false);

	async function load() {
		error = null;
		try {
			data = await get<PeriodDetail>(`/payroll/periods/${id}${qs({ location_id: locationId })}`);
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	$effect(() => {
		void id;
		void locationId;
		load();
	});
	get<Location[]>('/locations')
		.then((l) => (locations = l))
		.catch(() => {});

	const draft = $derived(data?.period.status === 'draft');
	const periodName = $derived(data ? formatMonth(data.period.year, data.period.month) : '');
	const status = $derived(data ? periodStatus(data.period) : null);
	const rows = $derived.by(() => {
		const q = search.trim().toLowerCase();
		return (data?.rows ?? []).filter((r) => !q || r.name.toLowerCase().includes(q));
	});
	const filled = $derived((data?.rows ?? []).filter((r) => r.item).length);
	const unfilledNames = $derived((data?.rows ?? []).filter((r) => !r.item).map((r) => r.name));
	const exportHref = $derived(`/api/v1/payroll/periods/${id}/export?lang=${i18n.locale}`);
	const publishedHint = $derived.by(() => {
		const p = data?.period;
		if (!p?.published_at) return '';
		return t('payroll.published_hint', {
			date: formatDate(isoDate(new Date(p.published_at), session.tz)),
			name: (p.published_by_name ?? '–').split(' ')[0],
			n: data?.rows.length ?? 0
		});
	});

	function openRow(r: DetailRow) {
		if (draft) {
			editRow = r;
			editOpen = true;
		} else {
			slipRow = r;
			slipOpen = true;
		}
	}

	async function act(path: string, done: (r: Record<string, number>) => void, body?: unknown) {
		busy = true;
		try {
			done(await post<Record<string, number>>(`/payroll/periods/${id}/${path}`, body));
			await load();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}
	const copyPrevious = () => act('copy-previous', (r) => toast.show(t('payroll.copied', { n: r.copied ?? 0 }), 'ok'));
	const publish = (notify: boolean) =>
		act(
			'publish',
			(r) => {
				publishOpen = false;
				toast.show(t('payroll.published_toast', { n: r.slips ?? 0 }), 'ok');
			},
			{ notify }
		);
	const reopen = () =>
		act('reopen', () => {
			reopenOpen = false;
			toast.show(t('payroll.reopened_toast'), 'ok');
		});
</script>

<PageHeader title={data ? periodName : t('payroll.title')} back="/payroll" crumb={t('payroll.title')} />

{#if error}
	<div class="content"><p class="note" data-tone="red">{error}</p></div>
{:else if !data || !status}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else}
	<!-- Laptop toolbar (06.2 / 06.5) -->
	<div class="toolbar hide-phone">
		<Badge tone={status.tone} label={status.label} />
		<span class="hint">{draft ? t('payroll.draft_hint') : publishedHint}</span>
		<span class="spacer"></span>
		{#if draft}
			<Button variant="secondary" size="md" icon="repeat" disabled={busy} onclick={copyPrevious}>{t('payroll.copy_previous')}</Button>
			<DownloadLink href={exportHref}>{t('payroll.download_summary')}</DownloadLink>
			<Button size="md" icon="send" disabled={busy || filled === 0} onclick={() => (publishOpen = true)}>{t('payroll.publish')}</Button>
		{:else}
			<DownloadLink href={exportHref}>{t('payroll.download_summary')}</DownloadLink>
			<Button variant="secondary" size="md" icon="unlock" disabled={busy} onclick={() => (reopenOpen = true)}>{t('payroll.reopen')}</Button>
		{/if}
	</div>
	<div class="toolbar filters hide-phone">
		<label class="search-box">
			<Icon name="search" size={14} />
			<input type="search" placeholder={t('payroll.search')} aria-label={t('payroll.search')} bind:value={search} />
		</label>
		{#if locations.length > 1}
			<label class="chip">
				<Icon name="mapPin" size={14} />
				<span>{t('common.location_filter')}</span>
				<select bind:value={locationId} aria-label={t('common.location')}>
					<option value="">{t('common.all')}</option>
					{#each locations as l (l.id)}<option value={String(l.id)}>{l.name}</option>{/each}
				</select>
			</label>
		{/if}
		<span class="spacer"></span>
		<span class="hint">{t('payroll.notes_hint')}</span>
	</div>

	<!-- Phone header blocks (10.7) -->
	<div class="phone-top hide-laptop">
		<div class="row">
			<Badge tone={status.tone} label={status.label} />
			<span class="hint grow">{draft ? t('payroll.filled_of', { n: filled, total: data.rows.length }) : publishedHint}</span>
			{#if draft}
				<button type="button" class="icon-btn" aria-label={t('payroll.copy_previous')} disabled={busy} onclick={copyPrevious}>
					<Icon name="repeat" size={15} />
				</button>
			{:else}
				<button type="button" class="icon-btn" aria-label={t('payroll.reopen')} disabled={busy} onclick={() => (reopenOpen = true)}>
					<Icon name="unlock" size={15} />
				</button>
			{/if}
		</div>
		<div class="total-bar">
			<span class="hint">{t('payroll.total_paid')}</span>
			<span class="mono">{formatRupiah(data.totals.take_home)}</span>
		</div>
		<p class="hint">{t('payroll.notes_hint')}</p>
	</div>

	{#if data.rows.length === 0}
		<Empty icon="users" title={t('payroll.no_employees')} />
	{:else}
		<div class="list-wrap">
			<PayTable {rows} totals={data.totals} draft={draft} onopen={openRow} />
		</div>
		{#if rows.length === 0}<p class="hint pad">{t('common.no_results')}</p>{/if}
	{/if}

	<div class="phone-bottom hide-laptop">
		{#if draft}
			<Button size="lg" full icon="send" disabled={busy || filled === 0} onclick={() => (publishOpen = true)}>{t('payroll.publish')}</Button>
		{:else}
			<DownloadLink size="lg" full href={exportHref}>{t('payroll.download_summary')}</DownloadLink>
		{/if}
	</div>

	<EditPayPanel bind:open={editOpen} period={data.period} row={editRow} onsaved={load} />
	<SlipDialog bind:open={slipOpen} periodId={id} employeeId={slipRow?.employee_id ?? null} name={slipRow?.name ?? ''} />
	<PublishDialog
		bind:open={publishOpen}
		period={periodName}
		{filled}
		total={data.totals.take_home}
		unfilled={unfilledNames}
		{busy}
		onconfirm={publish}
	/>
	<Dialog bind:open={reopenOpen} width={460} title={t('payroll.reopen_title', { period: periodName })}>
		<p class="body-text">{t('payroll.reopen_text')}</p>
		{#snippet footer()}
			<Button variant="secondary" size="md" onclick={() => (reopenOpen = false)}>{t('common.cancel')}</Button>
			<Button size="md" icon="unlock" disabled={busy} onclick={reopen}>{t('payroll.reopen')}</Button>
		{/snippet}
	</Dialog>
{/if}

<style>
	.filters {
		min-height: 52px;
	}
	.search-box {
		width: 220px;
		min-width: 0;
	}
	.phone-top {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px 16px 0;
	}
	.phone-top p {
		margin: 0;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.icon-btn {
		display: grid;
		place-items: center;
		width: 31px;
		height: 30px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-button);
		background: var(--action-secondary-bg);
		color: var(--icon-primary);
		box-shadow: var(--shadow-xs);
		cursor: pointer;
	}
	.icon-btn:disabled {
		opacity: 0.5;
	}
	.total-bar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 12px 14px;
		border-radius: var(--radius-lg);
		background: var(--bg-muted);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: 15px;
	}
	.pad {
		padding: 0 20px;
	}
	.body-text {
		margin: 0;
		color: var(--text-body);
	}
	@media (max-width: 760px) {
		.list-wrap {
			padding: 12px 16px;
		}
		/* Publish stays in reach above the tab bar while the list scrolls (Figma 10.7). */
		.phone-bottom {
			position: sticky;
			bottom: calc(54px + max(24px, env(safe-area-inset-bottom)));
			z-index: 5;
			padding: 12px 16px;
			background: var(--bg-surface);
		}
	}
</style>
