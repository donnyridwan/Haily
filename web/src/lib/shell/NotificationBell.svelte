<!-- Bell with unread dot; opens the notifications panel (Figma 02.3 / 09.29). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { Icon } from '#lib/components/index.js';
	import { formatAge } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { describe, notifications, type Notification } from './notifications.svelte.js';

	let open = $state(false);
	// Figma 02.3: the panel lists the latest five; the footer shows the rest.
	let all = $state(false);
	const shown = $derived(all ? notifications.rows : notifications.rows.slice(0, 5));

	const ICON: Record<string, 'inbox' | 'flag' | 'file' | 'circleCheck' | 'circleX' | 'megaphone' | 'clock' | 'wallet' | 'shield'> = {
		request_new: 'inbox',
		request_on_behalf: 'inbox',
		request_approved: 'circleCheck',
		request_rejected: 'circleX',
		request_cancelled: 'circleX',
		attendance_flagged: 'flag',
		attendance_corrected: 'clock',
		attendance_alfa: 'clock',
		contract_ending: 'file',
		probation_ending: 'clock',
		warning_issued: 'file',
		announcement: 'megaphone',
		policy_new: 'file',
		policy_updated: 'file',
		payslip_published: 'wallet',
		payslip_corrected: 'wallet',
		admin_granted: 'shield'
	};

	async function openItem(n: Notification) {
		open = false;
		if (!n.read_at) notifications.read([n.id]);
		if (n.link) await goto(n.link);
	}
</script>

<div class="wrap">
	<button
		type="button"
		class="bell"
		aria-label={notifications.unread ? t('notif.title_unread', { n: notifications.unread }) : t('notif.title')}
		aria-expanded={open}
		onclick={() => {
			all = false;
			open = !open;
			if (open) notifications.load();
		}}
	>
		<Icon name="bell" size={18} />
		{#if notifications.unread}<span class="dot"></span>{/if}
	</button>

	{#if open}
		<div class="backdrop" role="presentation" onclick={() => (open = false)}></div>
		<div class="panel" role="dialog" aria-label={t('notif.title')}>
			<div class="head">
				<button type="button" class="back hide-laptop" aria-label={t('common.back')} onclick={() => (open = false)}><Icon name="arrowLeft" size={18} /></button>
				<span class="medium head-title">{t('notif.title')}</span>
				<span class="spacer"></span>
				{#if notifications.unread}
					<button type="button" class="text-btn" onclick={() => notifications.read()}>{t('notif.mark_all')}</button>
				{/if}
			</div>
			{#if notifications.rows.length === 0}
				<p class="empty">{t('notif.empty')}</p>
			{:else}
				<ul>
					{#each shown as n (n.id)}
						{@const text = describe(n)}
						<li>
							<button type="button" class="item" class:unread={!n.read_at} onclick={() => openItem(n)}>
								<span class="tile"><Icon name={ICON[n.kind] ?? 'bell'} size={14} /></span>
								<span class="text">
									<span class="title">{text.title}</span>
									{#if text.sub}<span class="sub">{text.sub}</span>{/if}
								</span>
								<span class="meta">
									<span class="sub">{formatAge(n.created_at, session.tz)}</span>
									{#if !n.read_at}<span class="unread-dot" aria-label={t('notif.unread')}></span>{/if}
								</span>
							</button>
						</li>
					{/each}
				</ul>
				{#if shown.length < notifications.rows.length}
					<button type="button" class="foot" onclick={() => (all = true)}>{t('notif.see_all')}</button>
				{/if}
			{/if}
		</div>
	{/if}
</div>

<style>
	.wrap {
		position: relative;
	}
	.bell {
		position: relative;
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border: 0;
		border-radius: var(--radius-md);
		background: none;
		color: var(--icon-primary);
		cursor: pointer;
	}
	.bell:hover {
		background: var(--bg-muted);
	}
	.dot {
		position: absolute;
		left: 19px;
		top: 6px;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--status-red-text);
	}
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
	}
	.panel {
		position: absolute;
		right: 0;
		top: 38px;
		z-index: 41;
		width: 380px;
		max-width: calc(100vw - 24px);
		max-height: min(560px, calc(100vh - 80px));
		overflow: auto;
		border-radius: var(--radius-dialog);
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
	}
	.head {
		position: sticky;
		top: 0;
		display: flex;
		align-items: center;
		height: 48px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-subtle);
		background: var(--bg-surface);
		font-size: var(--text-14);
	}
	.text-btn {
		border: 0;
		background: none;
		color: var(--text-secondary);
		font: inherit;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		cursor: pointer;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.item {
		display: flex;
		gap: 10px;
		width: 100%;
		padding: 12px 16px;
		border: 0;
		background: none;
		text-align: left;
		font: inherit;
		color: var(--text-primary);
		cursor: pointer;
	}
	.item.unread {
		background: var(--bg-subtle);
	}
	.item.unread .title {
		font-weight: var(--weight-medium);
	}
	.tile {
		flex: none;
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: var(--radius-md);
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
	}
	.text {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}
	.title {
		font-size: var(--text-13);
		line-height: 18px;
	}
	.sub {
		font-size: var(--text-12);
		line-height: 16px;
		color: var(--text-secondary);
	}
	.foot {
		display: block;
		width: 100%;
		height: 40px;
		border: 0;
		border-top: 1px solid var(--border-subtle);
		background: none;
		font: inherit;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-primary);
		cursor: pointer;
	}
	.foot:hover {
		background: var(--bg-subtle);
	}
	.meta {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 6px;
		white-space: nowrap;
	}
	.unread-dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--chart-line);
	}
	.empty {
		margin: 0;
		padding: 32px 16px;
		text-align: center;
		color: var(--text-secondary);
		font-size: var(--text-13);
	}
	.back {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		margin-left: -8px;
		border: 0;
		border-radius: var(--radius-md);
		background: none;
		color: var(--icon-primary);
		cursor: pointer;
	}
	/* Phone: a full screen with a back arrow and the list in a card (Figma 09.29). */
	@media (max-width: 760px) {
		.panel {
			position: fixed;
			inset: 0;
			z-index: 60;
			width: auto;
			max-width: none;
			max-height: none;
			border: 0;
			border-radius: 0;
			box-shadow: none;
		}
		.head {
			gap: 8px;
			height: 50px;
			border-bottom-color: var(--border-default);
		}
		.head-title {
			font-size: var(--text-18);
			letter-spacing: var(--ls-18);
		}
		ul {
			margin: 16px;
			overflow: hidden;
			border: 1px solid var(--border-default);
			border-radius: var(--radius-lg);
		}
		.item {
			padding: 12px 14px;
		}
	}
</style>
