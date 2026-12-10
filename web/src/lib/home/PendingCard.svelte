<!-- "Pengajuan menunggu" (Figma 02.1) with quick approve / reject. -->
<script lang="ts">
	import { post, ApiError } from '#lib/api/client.js';
	import { Avatar, Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatAge } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { requestShort, requestTitle } from './request.js';
	import type { RequestRow } from './types.js';

	let { rows, total, shown = 3, onchange }: { rows: RequestRow[]; total: number; shown?: number; onchange: () => void } = $props();

	const visible = $derived(rows.slice(0, shown));
	const rest = $derived(rows.slice(shown));
	const more = $derived(Math.max(0, total - visible.length));

	let busy = $state<number | null>(null);
	let rejecting = $state<RequestRow | null>(null);
	let rejectOpen = $state(false);
	let note = $state('');

	async function decide(r: RequestRow, approve: boolean, reason?: string) {
		busy = r.id;
		try {
			await post(`/requests/${r.id}/${approve ? 'approve' : 'reject'}`, { note: reason?.trim() || null });
			toast.show(t(approve ? 'home.approved' : 'home.rejected', { name: r.employee_name }), 'ok');
			rejectOpen = false;
			onchange();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = null;
		}
	}

	function askReject(r: RequestRow) {
		rejecting = r;
		note = '';
		rejectOpen = true;
	}
</script>

<section class="card box">
	<header class="head">
		<Icon name="inbox" size={16} />
		<h2>{t('home.pending_title')}</h2>
		{#if total}<span class="count">{total}</span>{/if}
		<span class="spacer"></span>
		<a class="inbox" href="/requests">{t('home.inbox')}<Icon name="chevronRight" size={14} /></a>
	</header>
	{#if visible.length === 0}
		<p class="none">{t('home.no_pending')}</p>
	{:else}
		<ul class="items">
			{#each visible as r (r.id)}
				<li>
					<Avatar name={r.employee_name} src={r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null} size={28} />
					<a class="text" href="/requests">
						<span class="ellipsis"><span class="medium">{r.employee_name}</span> · {requestTitle(r)}</span>
						<span class="detail ellipsis">{r.reason || '–'}</span>
					</a>
					<span class="right">
						<span class="age">{formatAge(r.created_at, session.tz)}</span>
						<button
							type="button"
							class="act reject"
							aria-label={t('home.reject_label', { name: r.employee_name })}
							title={t('home.reject')}
							disabled={busy === r.id}
							onclick={() => askReject(r)}
						>
							<Icon name="x" size={15} />
						</button>
						<button
							type="button"
							class="act approve"
							aria-label={t('home.approve_label', { name: r.employee_name })}
							title={t('home.approve')}
							disabled={busy === r.id}
							onclick={() => decide(r, true)}
						>
							<Icon name="check" size={15} />
						</button>
					</span>
				</li>
			{/each}
		</ul>
		{#if more > 0}
			<a class="foot" href="/requests">
				{rest.length
					? t('home.more_requests', { n: more, list: rest.map(requestShort).join(', ') })
					: t('home.more_requests_plain', { n: more })}
			</a>
		{/if}
	{/if}
</section>

<Dialog bind:open={rejectOpen} width={440} title={rejecting ? t('home.reject_title', { name: rejecting.employee_name }) : ''}>
	{#if rejecting}
		<p class="hint">{requestTitle(rejecting)}</p>
		<div class="field">
			<label class="label" for="reject-note">{t('home.reject_reason')} <span class="muted">{t('common.optional')}</span></label>
			<textarea id="reject-note" class="textarea" maxlength="500" bind:value={note}></textarea>
			<span class="help">{t('home.reject_help')}</span>
		</div>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (rejectOpen = false)}>{t('common.cancel')}</Button>
		<Button variant="danger" size="md" icon="x" disabled={busy !== null} onclick={() => rejecting && decide(rejecting, false, note)}>
			{t('home.reject')}
		</Button>
	{/snippet}
</Dialog>

<style>
	.box {
		overflow: hidden;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 48px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	.inbox {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-primary);
		text-decoration: none;
	}
	.items {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.items li {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 64px;
		padding: 11px 16px;
	}
	.items li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
		color: inherit;
		text-decoration: none;
	}
	.detail {
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.right {
		display: flex;
		align-items: center;
		gap: 10px;
		flex: none;
	}
	.age {
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.act {
		display: grid;
		place-items: center;
		height: 28px;
		padding: 0 7px;
		border-radius: var(--radius-button);
		box-shadow: var(--shadow-xs);
		cursor: pointer;
	}
	.act:disabled {
		opacity: 0.5;
		cursor: default;
	}
	.reject {
		background: var(--action-secondary-bg);
		border: 1px solid var(--border-default);
		color: var(--icon-primary);
	}
	.approve {
		background: var(--action-primary-bg);
		border: 1px solid var(--action-primary-bg);
		color: var(--icon-inverse);
	}
	.foot {
		display: grid;
		place-items: center;
		min-height: 66px;
		padding: 8px 16px;
		background: var(--bg-subtle);
		border-top: 1px solid var(--border-subtle);
		font-size: var(--text-13);
		color: var(--text-secondary);
		text-align: center;
		text-decoration: none;
	}
	.none {
		margin: 0;
		padding: 16px;
		color: var(--text-secondary);
	}
	.hint {
		margin: 0;
	}
</style>
