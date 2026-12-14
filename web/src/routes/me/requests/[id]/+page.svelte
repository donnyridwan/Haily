<!-- Employee: one request (pending 09.22, rejected 09.23) with cancel confirmation (09.33). -->
<script lang="ts">
	import { page } from '$app/state';
	import { get, post, ApiError } from '#lib/api/client.js';
	import { Badge, Button, Icon, requestTone, toast } from '#lib/components/index.js';
	import { formatDate, formatDuration, formatRange } from '#lib/format.js';
	import { formatRupiah, t, tError } from '#lib/i18n/index.svelte.js';
	import Sheet from '#lib/requests/Sheet.svelte';
	import { categoryLabel, correctionSummary, dayTime, kindLabel, overtimeMinutes, pendingBalance, profileChanges, requestWhen, shortRange, signed, timeRange, typeName } from '#lib/requests/logic.js';
	import type { LeaveType, RequestDetail } from '#lib/requests/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const id = $derived(Number(page.params.id) || 0);
	let d = $state<RequestDetail | null>(null);
	let leaveTypes = $state<LeaveType[]>([]);
	let error = $state('');
	let confirmOpen = $state(false);
	let busy = $state(false);

	async function load(rid: number) {
		error = '';
		try {
			const [detail, lts] = await Promise.all([get<RequestDetail>(`/requests/${rid}`), get<LeaveType[]>('/leave-types')]);
			d = detail;
			leaveTypes = lts;
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	$effect(() => {
		load(id);
	});

	const tz = $derived(session.tz);
	const deducts = $derived(!!d && d.kind === 'leave' && !!leaveTypes.find((lt) => lt.id === d?.leave_type_id)?.deducts_quota);
	const pb = $derived(d?.balance && deducts ? pendingBalance(d.balance, d.days, d.status) : null);

	async function cancel() {
		if (!d) return;
		busy = true;
		try {
			await post(`/me/requests/${d.id}/cancel`, {});
			confirmOpen = false;
			toast.show(t('requests.my.cancelled_toast'));
			await load(d.id);
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}

	const againHref = $derived.by(() => {
		if (!d) return '/me/requests/new';
		if (d.kind === 'correction') return `/me/attendance/${d.start_date}/correct`;
		if (d.kind === 'profile') return '/me/profile/edit';
		return `/me/requests/new?kind=${d.kind}&from=${d.id}`;
	});
</script>

<PageHeader title={d ? typeName(d) : t('nav.requests')} back="/me/requests" bell={false} />

<div class="content page">
	{#if error}
		<p class="field-error" role="alert">{error}</p>
	{:else if !d}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		<div class="status-row">
			<Badge tone={requestTone(d.status)} label={t(`status.${d.status}`)} />
			<span class="spacer"></span>
			<span class="hint">
				{d.status === 'pending' || !d.decided_at
					? t('requests.my.submitted_at', { when: dayTime(d.created_at, tz) })
					: t('requests.my.decided_at', { when: dayTime(d.decided_at, tz) })}
			</span>
		</div>

		{#if (d.status === 'rejected' || d.status === 'cancelled') && d.decision_note}
			<div class="reason-box">
				<span class="label-red">{t(d.status === 'rejected' ? 'requests.rejection_from' : 'requests.cancelled_by', { name: d.decided_by_name ?? '' })}</span>
				<span>{d.decision_note}</span>
			</div>
		{:else if d.decision_note}
			<div class="note"><Icon name="message" size={15} /><span>{d.decision_note}</span></div>
		{/if}

		<dl class="card kv detail">
			{#if d.kind === 'correction'}
				{@const c = correctionSummary(d)}
				<dt>{t('requests.form.date')}</dt>
				<dd>{formatDate(d.start_date, { weekday: true })}</dd>
				<dt>{t('requests.correction.recorded')}</dt>
				<dd>{c.recorded}</dd>
				<dt>{t('requests.correction.requested')}</dt>
				<dd>{c.requested}</dd>
			{:else if d.kind === 'profile'}
				{#each profileChanges(d) as c (c.field)}
					<dt>{c.label}</dt>
					<dd>{c.to}</dd>
				{/each}
			{:else if d.kind === 'reimbursement'}
				<dt>{t('requests.form.category')}</dt>
				<dd>{categoryLabel(d.category_code, d.category_name)}</dd>
				<dt>{t('requests.form.date')}</dt>
				<dd>{formatDate(d.start_date, { weekday: true })}</dd>
				<dt>{t('requests.form.amount')}</dt>
				<dd>{formatRupiah(d.amount ?? 0)}</dd>
				{#if d.status === 'approved'}
					<dt>{t('requests.payment_status')}</dt>
					<dd><Badge tone={d.paid_at ? 'green' : 'yellow'} label={d.paid_at ? t('status.paid') : t('status.unpaid')} /></dd>
				{/if}
			{:else if d.kind === 'overtime'}
				<dt>{t('requests.form.date')}</dt>
				<dd>{formatDate(d.start_date, { weekday: true })}</dd>
				<dt>{t('requests.hours')}</dt>
				<dd>{timeRange(d)} · {formatDuration(overtimeMinutes(d.start_min ?? 0, d.end_min ?? 0))}</dd>
			{:else}
				<dt>{t('requests.dates')}</dt>
				<dd>{formatRange(d.start_date, d.end_date)}</dd><!-- Figma 09.22: "22–24 Des 2026" -->
				{#if d.status === 'rejected' || d.status === 'cancelled'}
					<dt>{t('requests.form.type')}</dt>
					<dd>{kindLabel(d)} · {t('common.days', { n: d.days })}</dd>
				{:else}
					<dt>{t('requests.duration')}</dt>
					<dd>{t('requests.work_days', { n: d.days })}</dd>
				{/if}
				{#if pb}
					<dt>{t('requests.my.balance')}</dt>
					<dd>{t('requests.balance_change_short', { before: signed(pb.before), after: signed(pb.after) })}</dd>
				{/if}
			{/if}
			{#if d.reason}
				<dt>{d.kind === 'overtime' || d.kind === 'reimbursement' ? t('requests.form.description') : t('common.reason')}</dt>
				<dd class="pre">{d.reason}</dd>
			{/if}
			{#if d.attachment_name}
				<dt>{d.kind === 'reimbursement' ? t('requests.form.receipt') : t('common.attachment')}</dt>
				<dd><a class="file-link" href="/api/v1/requests/{d.id}/attachment" target="_blank" rel="noopener"><Icon name="paperclip" size={14} /><span class="ellipsis">{d.attachment_name}</span></a></dd>
			{/if}
		</dl>

		<ol class="card timeline" aria-label={t('requests.my.timeline')}>
			<li>
				<span class="rail"><span class="dot done"><Icon name="check" size={12} /></span><span class="line"></span></span>
				<span class="step">
					<span class="medium">{d.on_behalf ? t('requests.my.step_on_behalf', { name: d.decided_by_name ?? '' }) : t('requests.my.step_sent')}</span>
					<span class="small muted">{dayTime(d.created_at, tz).replace(/^./, (c) => c.toUpperCase())}</span>
				</span>
			</li>
			<li>
				{#if d.status === 'pending'}
					<span class="rail"><span class="dot wait"><Icon name="clock" size={12} /></span></span>
					<span class="step">
						<span class="medium">{t('requests.my.step_waiting')}</span>
						<span class="small muted">{t('requests.my.step_waiting_hint')}</span>
					</span>
				{:else if d.status === 'cancelled'}
					<span class="rail"><span class="dot wait"><Icon name="x" size={12} /></span></span>
					<span class="step"><span class="medium">{t('requests.my.step_cancelled')}</span></span>
				{:else}
					<span class="rail"><span class="dot" class:done={d.status === 'approved'} class:rejected={d.status === 'rejected'}><Icon name={d.status === 'approved' ? 'check' : 'x'} size={12} /></span></span>
					<span class="step">
						<span class="medium">{t(`requests.my.step_${d.status}`, { name: d.decided_by_name ?? '' })}</span>
						{#if d.decided_at}<span class="small muted">{dayTime(d.decided_at, tz).replace(/^./, (c) => c.toUpperCase())}</span>{/if}
					</span>
				{/if}
			</li>
		</ol>

		<span class="spacer"></span>
		{#if d.status === 'pending'}
			<Button variant="secondary" size="lg" full onclick={() => (confirmOpen = true)}>{t('requests.my.cancel')}</Button>
		{:else if d.status === 'rejected'}
			<Button size="lg" full href={againHref}>{t('requests.my.again')}</Button>
		{/if}
	{/if}
</div>

{#if d}
	<Sheet bind:open={confirmOpen} title={t('requests.my.cancel_title', { kind: kindLabel(d).toLocaleLowerCase() })}>
		<p class="body">
			{t('requests.my.cancel_text', { what: d.kind === 'reimbursement' ? `${typeName(d)} ${formatRupiah(d.amount ?? 0)}` : `${typeName(d)} ${d.kind === 'correction' || d.kind === 'profile' ? requestWhen(d) : shortRange(d.start_date, d.end_date)}` })}
		</p>
		<Button size="lg" full disabled={busy} onclick={cancel}>{t('requests.my.cancel_yes')}</Button>
		<Button variant="secondary" size="lg" full onclick={() => (confirmOpen = false)}>{t('requests.my.cancel_no')}</Button>
	</Sheet>
{/if}

<style>
	.page {
		flex: 1;
		gap: 12px;
	}
	.status-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.detail {
		padding: 14px;
		grid-template-columns: 90px 1fr;
		gap: 10px;
	}
	.pre {
		white-space: pre-line;
	}
	.reason-box {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
		border-radius: var(--radius-lg);
		background: var(--status-red-bg);
	}
	.label-red {
		color: var(--status-red-text);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
	}
	.note :global(svg) {
		flex: none;
		margin-top: 2px;
		color: var(--icon-secondary);
	}
	.file-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		max-width: 100%;
		color: var(--text-primary);
	}
	.timeline {
		list-style: none;
		margin: 0;
		padding: 14px;
	}
	.timeline li {
		display: flex;
		gap: 12px;
	}
	.rail {
		width: 22px;
		flex: none;
		display: flex;
		flex-direction: column;
		align-items: center;
	}
	.dot {
		display: grid;
		place-items: center;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.dot.done {
		background: var(--bg-inverse);
		color: var(--icon-inverse);
	}
	.dot.rejected {
		background: var(--status-red-text);
		color: var(--icon-inverse);
	}
	.line {
		flex: 1;
		width: 2px;
		min-height: 22px;
		background: var(--border-default);
	}
	.step {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 2px 0 12px;
	}
	.timeline li:last-child .step {
		padding-bottom: 0;
	}
	.body {
		margin: 0;
		color: var(--text-body);
	}
</style>
