<!--
  Admin requests inbox (05.1–05.6, phone 10.3–10.4): pending/done tabs, type and
  location filters, list + detail. `?id=` opens one request (notifications link here).
-->
<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { get, post, qs, ApiError } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Empty, Icon, toast } from '#lib/components/index.js';
	import { formatAge } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import CreateDialog, { type PickEmployee } from '#lib/requests/CreateDialog.svelte';
	import RejectDialog from '#lib/requests/RejectDialog.svelte';
	import RequestDetail from '#lib/requests/RequestDetail.svelte';
	import Segments from '#lib/requests/Segments.svelte';
	import { kindLabel, kindTone, requestTitle } from '#lib/requests/logic.js';
	import { KINDS, type Category, type Inbox, type Kind, type LeaveType, type RequestDetail as Detail, type RequestRow } from '#lib/requests/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { counts } from '#lib/shell/counts.svelte.js';

	type Employee = PickEmployee & { location_id: number; location_name: string };

	let tab = $state<'pending' | 'done'>('pending');
	let kind = $state<Kind | ''>('');
	let locationId = $state<number | ''>('');
	let unpaidOnly = $state(false);

	let inbox = $state<Inbox | null>(null);
	let loadError = $state('');
	let employees = $state<Employee[]>([]);
	let leaveTypes = $state<LeaveType[]>([]);
	let categories = $state<Category[]>([]);

	let detail = $state<Detail | null>(null);
	let detailError = $state('');
	let busy = $state(false);
	let rejectOpen = $state(false);
	let cancelMode = $state(false);
	let rejectRow = $state<RequestRow | null>(null);
	let createOpen = $state(false);

	let laptop = $state(true);
	onMount(() => {
		const mq = window.matchMedia('(min-width: 761px)');
		laptop = mq.matches;
		const on = () => (laptop = mq.matches);
		mq.addEventListener('change', on);
		return () => mq.removeEventListener('change', on);
	});

	const urlId = $derived(Number(page.url.searchParams.get('id')) || null);
	const byEmployee = $derived(new Map(employees.map((e) => [e.id, e])));
	const locations = $derived([...new Map(employees.map((e) => [e.location_id, e.location_name])).entries()]);
	const pendingTotal = $derived(Object.values(inbox?.pending ?? {}).reduce((a, b) => a + (b ?? 0), 0));

	const rows = $derived(
		(inbox?.rows ?? []).filter(
			(r) =>
				(tab === 'pending' ? r.status === 'pending' : r.status !== 'pending') &&
				(locationId === '' || byEmployee.get(r.employee_id)?.location_id === locationId) &&
				(!unpaidOnly || tab !== 'done' || (r.kind === 'reimbursement' && r.status === 'approved' && !r.paid_at))
		)
	);
	const filtered = $derived(kind !== '' || locationId !== '' || unpaidOnly);
	/** Laptop shows the first request when none is chosen; phone shows the list. */
	const currentId = $derived(urlId ?? (laptop ? (rows[0]?.id ?? null) : null));

	async function loadInbox() {
		try {
			inbox = await get<Inbox>(`/requests${qs({ status: tab === 'pending' ? 'pending' : 'all', kind, limit: 500 })}`);
			loadError = '';
		} catch (e) {
			loadError = tError(e instanceof ApiError ? e.code : null);
		}
	}

	let firstDetail = true;
	async function loadDetail(id: number) {
		try {
			const d = await get<Detail>(`/requests/${id}`);
			if (currentId !== id) return;
			detail = d;
			detailError = '';
			// Opened from a notification for a request that is already decided: show the Done tab.
			if (firstDetail && urlId === id && d.status !== 'pending' && tab === 'pending') tab = 'done';
		} catch (e) {
			detail = null;
			detailError = tError(e instanceof ApiError ? e.code : null);
		} finally {
			firstDetail = false;
		}
	}

	$effect(() => {
		void tab;
		void kind;
		loadInbox();
	});
	$effect(() => {
		const id = currentId;
		if (id === null) {
			detail = null;
			return;
		}
		untrack(() => {
			if (detail?.id !== id) detail = null;
		});
		loadDetail(id);
	});

	onMount(async () => {
		const [emps, lts, cats] = await Promise.allSettled([
			get<Employee[]>('/employees?status=all'),
			get<LeaveType[]>('/leave-types'),
			get<Category[]>('/reimbursement-categories')
		]);
		if (emps.status === 'fulfilled') employees = emps.value;
		if (lts.status === 'fulfilled') leaveTypes = lts.value;
		if (cats.status === 'fulfilled') categories = cats.value;
	});

	function open(id: number) {
		goto(`/requests?id=${id}`, { replace: laptop, reset: false });
	}

	async function refresh() {
		await loadInbox();
		if (currentId !== null) await loadDetail(currentId);
		counts.load();
	}

	async function approve(row: { id: number }) {
		busy = true;
		try {
			await post(`/requests/${row.id}/approve`, {});
			toast.show(t('requests.approved_toast'));
			await refresh();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}

	function reject(row: RequestRow, cancel = false) {
		rejectRow = row;
		cancelMode = cancel;
		rejectOpen = true;
	}

	async function setPaid(paid: boolean) {
		if (!detail) return;
		busy = true;
		try {
			await post(`/requests/${detail.id}/paid`, { paid });
			toast.show(paid ? t('requests.paid_toast') : t('requests.unpaid_toast'));
			await refresh();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}

	function summary(r: RequestRow): { text: string; warn?: boolean } {
		if (r.status === 'pending') {
			if (r.over_quota) return { text: t('requests.list.over_quota'), warn: true };
			const extra = r.attachment_name ? (r.kind === 'reimbursement' ? t('requests.list.receipt') : t('requests.list.attached')) : '';
			return { text: [r.reason, extra].filter(Boolean).join(' · ') };
		}
		if (r.on_behalf) return { text: t('requests.list.on_behalf', { admin: r.decided_by_name ?? '', name: r.employee_name.split(' ')[0] }) };
		if (r.status === 'cancelled') return { text: t('requests.list.cancelled', { name: r.employee_name.split(' ')[0] }) };
		if (r.status === 'rejected') return { text: r.decision_note ? t('requests.list.rejected_note', { note: r.decision_note }) : t('requests.list.rejected', { name: r.decided_by_name ?? '' }) };
		const name = r.decided_by_name ?? '';
		if (r.kind === 'reimbursement') return { text: t(r.paid_at ? 'requests.list.approved_paid' : 'requests.list.approved_unpaid', { name }) };
		return { text: t('requests.list.approved', { name }) };
	}

	const photo = (r: RequestRow) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);
	const showList = $derived(laptop || urlId === null);
	const showDetail = $derived(laptop || urlId !== null);
</script>

<PageHeader title={t('nav.requests')} count={pendingTotal || undefined}>
	{#if !laptop}
		<button type="button" class="icon-btn" aria-label={t('requests.create')} onclick={() => (createOpen = true)}><Icon name="plus" size={16} /></button>
	{/if}
</PageHeader>

{#if showList}
	<div class="toolbar">
		<!-- Phone (Figma 10.3): a full-width segmented control only; create moves to the header. -->
		<Segments
			inline={laptop}
			label={t('nav.requests')}
			options={[
				{ value: 'pending', label: pendingTotal ? `${t('requests.tab_pending')} ${pendingTotal}` : t('requests.tab_pending') },
				{ value: 'done', label: t('requests.tab_done') }
			]}
			bind:value={tab}
			onchange={() => urlId !== null && goto('/requests', { replace: true, reset: false })}
		/>
		<label class="chip hide-phone">
			<Icon name="layers" size={14} />
			<span class="visually-hidden">{t('requests.filter_type')}</span>
			<select class:ph={!kind} bind:value={kind} aria-label={t('requests.filter_type')}>
				<option value="">{t('requests.filter_type')}</option>
				{#each KINDS as k (k)}<option value={k}>{t(`request_kind.${k}`)}</option>{/each}
			</select>
		</label>
		{#if locations.length > 1}
			<label class="chip hide-phone">
				<Icon name="mapPin" size={14} />
				<select class:ph={locationId === ''} bind:value={locationId} aria-label={t('common.location')}>
					<option value="">{t('common.location')}</option>
					{#each locations as [id, name] (id)}<option value={id}>{name}</option>{/each}
				</select>
			</label>
		{/if}
		{#if tab === 'done' && inbox && inbox.unpaid_reimbursements > 0}
			<button type="button" class="chip" aria-pressed={unpaidOnly} onclick={() => (unpaidOnly = !unpaidOnly)}>
				<Icon name="wallet" size={14} />
				{t('requests.filter_unpaid', { n: inbox.unpaid_reimbursements })}
			</button>
		{/if}
		{#if laptop}
			<span class="spacer"></span>
			<Button size="md" icon="plus" onclick={() => (createOpen = true)}>{t('requests.create')}</Button>
		{/if}
	</div>
{/if}

{#if loadError}
	<div class="content"><p class="field-error" role="alert">{loadError}</p><div><Button variant="secondary" size="md" onclick={loadInbox}>{t('common.retry')}</Button></div></div>
{:else if !inbox}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else if rows.length === 0 && urlId === null}
	<div class="empty-wrap">
		{#if tab === 'pending' && !filtered}
			<div class="empty">
				<span class="ok-tile"><Icon name="circleCheck" size={24} /></span>
				<p class="empty-title">{t('requests.empty_title')}</p>
				<p class="muted empty-text">{t('requests.empty_text')}</p>
				<Button variant="secondary" size="md" icon="history" onclick={() => (tab = 'done')}>{t('requests.view_done')}</Button>
			</div>
		{:else}
			<Empty title={filtered ? t('requests.empty_filtered') : t('requests.empty_done')} />
		{/if}
	</div>
{:else}
	<div class="body">
		{#if showList}
			<ul class="list-col" aria-label={t('nav.requests')}>
				{#each rows as r (r.id)}
					{@const s = summary(r)}
					<li class="item" class:selected={r.id === currentId}>
						<Avatar name={r.employee_name} src={photo(r)} size={28} />
						<div class="item-main">
							<div class="row-top">
								<a class="name ellipsis stretch" href="/requests?id={r.id}" onclick={(e) => { e.preventDefault(); open(r.id); }} aria-current={r.id === currentId ? 'true' : undefined}>{r.employee_name}</a>
								<span class="age">{formatAge(r.created_at, session.tz)}</span>
							</div>
							<span class="ellipsis">{requestTitle(r)}</span>
							{#if s.text}
								<span class="sum ellipsis" class:warn={s.warn}>
									{#if s.warn}<Icon name="triangle" size={14} />{/if}{s.text}
								</span>
							{/if}
							<div class="row-bottom">
								<Badge tone={kindTone(r)} label={kindLabel(r)} />
								<span class="spacer"></span>
								{#if r.status === 'pending'}
									<span class="btns">
										<Button variant="secondary" size="sm" disabled={busy} onclick={() => reject(r)}>{t('requests.reject')}</Button>
										<Button size="sm" disabled={busy} onclick={() => approve(r)}>{t('requests.approve')}</Button>
									</span>
								{:else if !laptop}
									<span class="btns"><Badge tone={r.status === 'approved' ? 'green' : r.status === 'rejected' ? 'red' : 'gray'} label={t(`status.${r.status}`)} /></span>
								{/if}
							</div>
						</div>
					</li>
				{/each}
			</ul>
		{/if}
		{#if showDetail}
			<section class="detail" aria-live="polite">
				{#if detail}
					<RequestDetail
						{detail}
						{leaveTypes}
						{busy}
						location={byEmployee.get(detail.employee_id)?.location_name ?? null}
						back={laptop ? undefined : '/requests'}
						onapprove={() => detail && approve(detail)}
						onreject={() => detail && reject(detail)}
						oncancel={() => detail && reject(detail, true)}
						onpaid={setPaid}
					/>
				{:else if detailError}
					<div class="content"><p class="field-error" role="alert">{detailError}</p></div>
				{:else if currentId !== null}
					<div class="content"><p class="hint">{t('common.loading')}</p></div>
				{/if}
			</section>
		{/if}
	</div>
{/if}

<RejectDialog bind:open={rejectOpen} row={rejectRow} cancel={cancelMode} ondone={() => { toast.show(t(cancelMode ? 'requests.cancelled_toast' : 'requests.rejected_toast')); refresh(); }} />
<CreateDialog bind:open={createOpen} {employees} {leaveTypes} {categories} onsaved={(id) => { refresh(); open(id); }} />

<style>
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
	.body {
		flex: 1;
		display: flex;
		min-height: 0;
	}
	.list-col {
		list-style: none;
		margin: 0;
		width: 410px;
		flex: none;
		padding: 8px;
		border-right: 1px solid var(--border-default);
		display: flex;
		flex-direction: column;
	}
	.item {
		position: relative;
		display: flex;
		gap: 10px;
		padding: 12px;
		border-radius: var(--radius-md);
		border-bottom: 1px solid var(--border-subtle);
	}
	.item:hover {
		background: var(--bg-subtle);
	}
	.item.selected {
		background: var(--bg-muted);
		border-bottom-color: transparent;
	}
	.item-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	.row-top {
		display: flex;
		align-items: baseline;
		gap: 6px;
	}
	.name {
		flex: 1;
		min-width: 0;
		font-weight: var(--weight-medium);
		color: var(--text-primary);
		text-decoration: none;
	}
	.stretch::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: var(--radius-md);
	}
	.name:focus-visible {
		outline: none;
	}
	.name:focus-visible::after {
		outline: 2px solid var(--icon-primary);
	}
	.age {
		flex: none;
		color: var(--text-secondary);
		font-size: var(--text-12);
		line-height: var(--lh-12);
	}
	.sum {
		color: var(--text-secondary);
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.sum.warn {
		color: var(--status-yellow-text);
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.row-bottom {
		display: flex;
		align-items: center;
		gap: 6px;
		padding-top: 4px;
	}
	.btns {
		position: relative;
		z-index: 1;
		display: flex;
		gap: 6px;
	}
	.detail {
		flex: 1;
		min-width: 0;
	}
	.empty-wrap {
		flex: 1;
		display: grid;
		place-items: center;
		padding: 20px 20px 80px;
	}
	.empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		text-align: center;
	}
	.ok-tile {
		display: grid;
		place-items: center;
		width: 52px;
		height: 52px;
		border-radius: 14px;
		background: var(--status-green-bg);
		color: var(--status-green-text);
	}
	.empty-title {
		margin: 0;
		font-size: 17px;
		line-height: 24px;
		font-weight: var(--weight-medium);
	}
	.empty-text {
		margin: 0;
		max-width: 380px;
	}
	@media (max-width: 760px) {
		.toolbar {
			padding: 16px 16px 0;
			border-bottom: 0;
		}
		.toolbar :global(.seg) {
			flex: 1;
		}
		.body {
			flex-direction: column;
		}
		.list-col {
			width: auto;
			margin: 16px;
			padding: 0;
			border: 1px solid var(--border-default);
			border-radius: var(--radius-lg);
		}
		.item {
			border-radius: 0;
		}
		.item:last-child {
			border-bottom: 0;
		}
		.item.selected {
			background: none;
			border-bottom-color: var(--border-subtle);
		}
		.row-bottom {
			padding-top: 6px;
		}
	}
</style>
