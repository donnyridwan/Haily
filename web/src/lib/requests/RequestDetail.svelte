<!--
  Admin detail pane of one request (05.1–05.3): header with actions, then the facts
  the decision needs (balance, affected schedule, others away on the same days).
-->
<script lang="ts">
	import { Avatar, Badge, Button, Icon, requestTone } from '#lib/components/index.js';
	import { formatDate, formatDuration } from '#lib/format.js';
	import { formatRupiah, t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { categoryLabel, correctionSummary, dayTime, isImageName, longRange, overtimeMinutes, pendingBalance, profileChanges, shortRange, signed, timeRange, typeName } from './logic.js';
	import type { LeaveType, RequestDetail } from './types.js';

	let {
		detail,
		location = null,
		leaveTypes,
		busy = false,
		back,
		onapprove,
		onreject,
		oncancel,
		onpaid
	}: {
		detail: RequestDetail;
		location?: string | null;
		leaveTypes: LeaveType[];
		busy?: boolean;
		/** Phone: link back to the list. */
		back?: string;
		onapprove: () => void;
		onreject: () => void;
		oncancel: () => void;
		onpaid: (paid: boolean) => void;
	} = $props();

	const d = $derived(detail);
	const tz = $derived(session.tz);
	const first = $derived(d.employee_name.split(' ')[0]);
	const type = $derived(leaveTypes.find((lt) => lt.id === d.leave_type_id));
	const deducts = $derived(d.kind === 'leave' && (type ? type.deducts_quota : d.leave_type_code === 'annual'));
	const pb = $derived(d.balance && deducts ? pendingBalance(d.balance, d.days, d.status) : null);
	const attachmentUrl = $derived(`/api/v1/requests/${d.id}/attachment`);
	const photo = $derived(d.has_photo ? `/api/v1/employees/${d.employee_id}/photo` : null);

	const title = $derived.by(() => {
		if (d.kind === 'overtime') return `${typeName(d)} · ${formatDate(d.start_date, { year: false })} ${timeRange(d)}`;
		if (d.kind === 'reimbursement') return `${typeName(d)} · ${formatRupiah(d.amount ?? 0)}`;
		if (d.kind === 'correction') return `${typeName(d)} · ${formatDate(d.start_date, { weekday: 'long' })}`;
		if (d.kind === 'profile') return t('requests.profile_title', { n: profileChanges(d).length });
		return `${typeName(d)} · ${t('requests.work_days', { n: d.days })}`;
	});

	const meta = $derived.by(() => {
		const parts = [d.position, location].filter(Boolean) as string[];
		if (d.on_behalf) parts.push(t('requests.meta.on_behalf', { name: d.decided_by_name ?? '', when: dayTime(d.created_at, tz) }));
		else if (d.status === 'pending') parts.push(t('requests.meta.submitted', { when: dayTime(d.created_at, tz) }));
		else if (d.status === 'cancelled') parts.push(t('requests.meta.cancelled'));
		else if (d.decided_at) parts.push(t(`requests.meta.${d.status}`, { name: d.decided_by_name ?? '', when: dayTime(d.decided_at, tz) }));
		return parts.join(' · ');
	});

	const affected = $derived.by(() => {
		if (!d.affected) return null;
		const n = d.affected.length;
		if (!n) return t('requests.affected_none');
		const names = [...new Set(d.affected.map((a) => a.plan.shift_name).filter(Boolean))].join(', ');
		const text = names ? t('requests.affected_shifts', { n, names }) : t('requests.affected_days', { n });
		return location ? `${text} · ${location}` : text;
	});

	const statusWord = $derived(d.kind === 'leave' ? t('status.leave') : d.leave_category === 'sick' ? t('status.sick') : t('status.personal_leave'));
	const note = $derived.by(() => {
		if (d.status === 'pending') {
			const dates = shortRange(d.start_date, d.end_date);
			if (d.kind === 'overtime') return t('requests.note.overtime', { name: first });
			if (d.kind === 'reimbursement') return t('requests.note.reimbursement', { name: first });
			if (d.kind === 'correction') return t('requests.note.correction', { name: first });
			if (d.kind === 'profile') return t('requests.note.profile', { name: first });
			if (deducts) return t('requests.note.leave', { name: first, dates });
			return t('requests.note.permit', { name: first, dates, status: statusWord });
		}
		if (d.kind === 'reimbursement' && d.status === 'approved' && !d.paid_at) return t('requests.note.unpaid');
		return '';
	});
</script>

<header class="dhead">
	{#if back}
		<a class="back" href={back} aria-label={t('common.back')}><Icon name="arrowLeft" size={18} /></a>
	{/if}
	<Avatar name={d.employee_name} src={photo} size={32} />
	<div class="who">
		<span class="medium ellipsis">{d.employee_name}</span>
		<span class="hint ellipsis">{meta}</span>
	</div>
	<div class="actions">
		{#if d.status === 'pending'}
			<Button variant="secondary" size="md" icon="x" disabled={busy} onclick={onreject}>{t('requests.reject')}</Button>
			<Button size="md" icon="check" disabled={busy} onclick={onapprove}>{t('requests.approve')}</Button>
		{:else}
			<Badge tone={requestTone(d.status)} label={t(`status.${d.status}`)} />
			{#if d.kind === 'reimbursement' && d.status === 'approved'}
				{#if d.paid_at}
					<Button variant="secondary" size="md" icon="x" disabled={busy} onclick={() => onpaid(false)}>{t('requests.mark_unpaid')}</Button>
				{:else}
					<Button size="md" icon="banknote" disabled={busy} onclick={() => onpaid(true)}>{t('requests.mark_paid')}</Button>
				{/if}
			{/if}
			{#if d.status === 'approved' && !d.paid_at}
				<Button variant="danger" size="md" icon="x" disabled={busy} onclick={oncancel}>{t('requests.cancel_approved')}</Button>
			{/if}
		{/if}
	</div>
</header>

<div class="dbody">
	<h2 class="dtitle">{title}</h2>

	{#if d.over_quota && d.status === 'pending' && pb}
		<div class="note" data-tone="yellow" role="status">
			<Icon name="triangle" size={15} />
			<span>{t('requests.over_quota_admin', { name: d.employee_name, have: signed(pb.before), days: d.days, after: signed(pb.after) })}</span>
		</div>
	{/if}

	{#if (d.status === 'rejected' || d.status === 'cancelled') && d.decision_note}
		<div class="reason-box">
			<span class="label-red">{t(d.status === 'rejected' ? 'requests.rejection_from' : 'requests.cancelled_by', { name: d.decided_by_name ?? '' })}</span>
			<span>{d.decision_note}</span>
		</div>
	{:else if d.decision_note}
		<div class="note"><Icon name="message" size={15} /><span>{d.decision_note}</span></div>
	{/if}

	{#if d.kind === 'reimbursement'}
		<div class="reimb">
			{#if d.attachment_name}
				<a class="receipt" href={attachmentUrl} target="_blank" rel="noopener" aria-label={t('requests.receipt_open')}>
					{#if isImageName(d.attachment_name)}
						<img src={attachmentUrl} alt={t('requests.form.receipt')} />
					{:else}
						<Icon name="file" size={34} />
						<span class="small muted ellipsis">{d.attachment_name}</span>
					{/if}
				</a>
			{:else}
				<div class="receipt">
					<Icon name="receipt" size={34} />
					<span class="small muted">{t('requests.no_receipt')}</span>
				</div>
			{/if}
			<div class="stack grow">
				<dl class="kv narrow">
					<dt>{t('requests.form.category')}</dt>
					<dd>{categoryLabel(d.category_code, d.category_name)}</dd>
					<dt>{t('requests.form.date')}</dt>
					<dd>{formatDate(d.start_date, { weekday: true })}</dd>
					<dt>{t('requests.form.amount')}</dt>
					<dd>{formatRupiah(d.amount ?? 0)}</dd>
					{#if d.reason}
						<dt>{t('requests.form.description')}</dt>
						<dd>{d.reason}</dd>
					{/if}
					{#if d.status === 'approved'}
						<dt>{t('requests.payment_status')}</dt>
						<dd>
							{#if d.paid_at}
								<Badge tone="green" label={`${t('status.paid')} · ${formatDate(d.paid_at.slice(0, 10), { year: false })}`} />
							{:else}
								<Badge tone="yellow" label={t('status.unpaid')} />
							{/if}
						</dd>
					{/if}
				</dl>
				{#if note}<div class="note"><Icon name="wallet" size={15} /><span>{note}</span></div>{/if}
			</div>
		</div>
	{:else}
		<dl class="kv">
			{#if d.kind === 'correction'}
				{@const c = correctionSummary(d)}
				<dt>{t('requests.correction.recorded')}</dt>
				<dd>{c.recorded}</dd>
				<dt>{t('requests.correction.requested')}</dt>
				<dd>{c.requested}</dd>
			{:else if d.kind === 'profile'}
				{#each profileChanges(d) as c (c.field)}
					<dt>{c.label}</dt>
					<dd>{c.from} → {c.to}</dd>
				{/each}
			{:else}
			<dt>{d.kind === 'overtime' ? t('requests.form.date') : t('requests.dates')}</dt>
			<dd>{longRange(d.start_date, d.end_date)}</dd>
			{/if}
			{#if d.kind === 'correction' || d.kind === 'profile'}
				<!-- facts above -->
			{:else if d.kind === 'overtime'}
				<dt>{t('requests.hours')}</dt>
				<dd>{timeRange(d)} · {formatDuration(overtimeMinutes(d.start_min ?? 0, d.end_min ?? 0))}</dd>
			{:else}
				<dt>{t('requests.form.type')}</dt>
				<dd>{typeName(d)}{d.kind === 'leave' ? ` · ${deducts ? t('requests.deducted') : t('requests.not_deducted')}` : ''}</dd>
				{#if deducts && d.balance}
					<dt>{t('requests.balance')}</dt>
					<dd>
						{#if pb}
							{t('requests.balance_change', { before: signed(pb.before), after: signed(pb.after) })}
						{:else}
							{t('common.days', { n: signed(d.balance.remaining) })}
						{/if}
					</dd>
				{/if}
				{#if affected}
					<dt>{t('requests.affected')}</dt>
					<dd>{affected}</dd>
				{/if}
				{#if d.overlapping}
					<dt>{t('requests.overlapping')}</dt>
					<dd>
						{d.overlapping.length
							? d.overlapping.map((o) => `${o.name} (${shortRange(o.start_date, o.end_date)}, ${t(`status.${o.status}`).toLocaleLowerCase()})`).join(', ')
							: t('requests.overlapping_none')}
					</dd>
				{/if}
			{/if}
			{#if d.attachment_name}
				<dt>{t('common.attachment')}</dt>
				<dd>
					<a class="file-link" href={attachmentUrl} target="_blank" rel="noopener"><Icon name="paperclip" size={14} />{d.attachment_name}</a>
				</dd>
			{/if}
		</dl>
		{#if d.reason}
			<hr />
			<h3 class="section">{d.kind === 'overtime' || d.kind === 'profile' ? t('requests.form.description') : t('common.reason')}</h3>
			<p class="reason">{d.reason}</p>
		{/if}
		{#if d.over_quota && d.status === 'pending' && pb}
			<p class="hint">{t('requests.over_quota_options', { name: first })}</p>
		{:else if note}
			<div class="note"><Icon name="info" size={15} /><span>{note}</span></div>
		{/if}
	{/if}
</div>

<style>
	.dhead {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		min-height: 64px;
		padding: 12px 24px;
		border-bottom: 1px solid var(--border-default);
	}
	.back {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		margin-left: -8px;
		border-radius: var(--radius-md);
		color: var(--icon-primary);
	}
	.who {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.dbody {
		padding: 24px 28px;
		display: flex;
		flex-direction: column;
		gap: 18px;
		max-width: 820px;
	}
	.dtitle {
		margin: 0;
		font-size: var(--text-18);
		line-height: var(--lh-18);
		font-weight: var(--weight-medium);
	}
	.kv {
		grid-template-columns: 150px 1fr;
	}
	.kv.narrow {
		grid-template-columns: 120px 1fr;
	}
	hr {
		width: 100%;
		margin: 0;
		border: 0;
		border-top: 1px solid var(--border-subtle);
	}
	.section {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	.reason {
		margin: -8px 0 0;
		color: var(--text-body);
		white-space: pre-line;
	}
	.note :global(svg) {
		flex: none;
		margin-top: 2px;
	}
	.note:not([data-tone]) :global(svg) {
		color: var(--icon-secondary);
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
	.reimb {
		display: flex;
		gap: 20px;
		align-items: flex-start;
	}
	.grow {
		flex: 1;
		min-width: 0;
		gap: 16px;
	}
	.receipt {
		width: 200px;
		height: 260px;
		flex: none;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 8px;
		border-radius: var(--radius-lg);
		background: var(--bg-muted);
		border: 1px solid var(--border-default);
		color: var(--icon-secondary);
		overflow: hidden;
		text-decoration: none;
	}
	a.receipt:has(img) {
		padding: 0;
	}
	.receipt img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.file-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--text-primary);
	}
	@media (max-width: 760px) {
		.dhead {
			padding: 12px 16px;
		}
		.actions {
			width: 100%;
			justify-content: flex-end;
		}
		.dbody {
			padding: 16px;
		}
		.kv,
		.kv.narrow {
			grid-template-columns: 110px 1fr;
		}
		.reimb {
			flex-direction: column;
		}
		.receipt {
			width: 100%;
			height: 220px;
		}
	}
</style>
