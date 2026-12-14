<!-- Employee: request sent (09.21). `?id=` is the new request. -->
<script lang="ts">
	import { page } from '$app/state';
	import { get } from '#lib/api/client.js';
	import { Badge, Button, Icon, requestTone } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { formatDuration } from '#lib/format.js';
	import { correctionSummary, overtimeMinutes, pendingBalance, requestTitle, signed } from '#lib/requests/logic.js';
	import type { LeaveType, RequestDetail } from '#lib/requests/types.js';

	const id = $derived(Number(page.url.searchParams.get('id')) || null);
	let detail = $state<RequestDetail | null>(null);
	let leaveTypes = $state<LeaveType[]>([]);
	$effect(() => {
		if (!id) return;
		Promise.all([get<RequestDetail>(`/requests/${id}`), get<LeaveType[]>('/leave-types')])
			.then(([d, lts]) => {
				leaveTypes = lts;
				detail = d;
			})
			.catch(() => {});
	});

	const line = $derived.by(() => {
		const d = detail;
		if (!d) return '';
		if (d.kind === 'overtime') return t('requests.form.overtime_hours', { d: formatDuration(overtimeMinutes(d.start_min ?? 0, d.end_min ?? 0)) });
		if (d.kind === 'reimbursement') return d.reason;
		if (d.kind === 'correction') return correctionSummary(d).requested;
		if (d.kind === 'profile') return d.reason;
		const days = t('requests.work_days', { n: d.days });
		const pb = d.kind === 'leave' && d.balance && leaveTypes.find((lt) => lt.id === d.leave_type_id)?.deducts_quota ? pendingBalance(d.balance, d.days, d.status) : null;
		return pb ? `${days} · ${t('requests.sent.left_if_approved', { n: signed(pb.after) })}` : days;
	});
</script>

<div class="sent">
	<span class="circle"><Icon name="send" size={24} /></span>
	<h1 class="title">{t('requests.sent.title')}</h1>
	<p class="muted text">{t('requests.sent.text')}</p>
	{#if detail}
		<div class="card summary">
			<div class="row">
				<span class="medium grow ellipsis">{requestTitle(detail)}</span>
				<Badge tone={requestTone(detail.status)} label={t(`status.${detail.status}`)} />
			</div>
			{#if line}<span class="hint">{line}</span>{/if}
			<span class="hint">{t('requests.sent.cancel_hint')}</span>
		</div>
	{/if}
	<span class="spacer"></span>
	<div class="actions">
		<Button variant="secondary" size="lg" full href={id ? `/me/requests/${id}` : '/me/requests'}>{t('requests.sent.view')}</Button>
		<Button size="lg" full href="/me">{t('requests.sent.home')}</Button>
	</div>
</div>

<style>
	.sent {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 14px;
		padding: 64px 20px 20px;
		text-align: center;
	}
	.circle {
		display: grid;
		place-items: center;
		width: 56px;
		height: 56px;
		border-radius: 50%;
		background: var(--bg-inverse);
		color: var(--icon-inverse);
	}
	.title {
		margin: 0;
		font-size: 22px;
		line-height: 28px;
		font-weight: var(--weight-medium);
	}
	.text {
		margin: 0;
	}
	.summary {
		width: 100%;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px;
		text-align: left;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.actions {
		width: 100%;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
</style>
