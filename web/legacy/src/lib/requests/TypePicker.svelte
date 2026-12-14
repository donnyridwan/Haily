<!-- Choose what to request (09.16): four option cards that open the form. -->
<script lang="ts">
	import { Icon, type IconName } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Kind } from './types.js';

	let { left = null }: { /** Leave days still free, for the leave hint. */ left?: number | null } = $props();

	const options: { kind: Kind; icon: IconName; title: string; hint: () => string }[] = [
		{ kind: 'leave', icon: 'sun', title: 'requests.pick.leave', hint: () => (left === null ? t('requests.pick.leave_hint_plain') : t('requests.pick.leave_hint', { n: left })) },
		{ kind: 'permit', icon: 'heart', title: 'requests.pick.permit', hint: () => t('requests.pick.permit_hint') },
		{ kind: 'overtime', icon: 'timer', title: 'requests.pick.overtime', hint: () => t('requests.pick.overtime_hint') },
		{ kind: 'reimbursement', icon: 'receipt', title: 'requests.pick.reimbursement', hint: () => t('requests.pick.reimbursement_hint') }
	];
</script>

<div class="options">
	{#each options as o (o.kind)}
		<a class="option" href="/me/requests/new?kind={o.kind}">
			<span class="tile"><Icon name={o.icon} size={18} /></span>
			<span class="text">
				<span class="medium">{t(o.title)}</span>
				<span class="hint">{o.hint()}</span>
			</span>
			<Icon name="chevronRight" size={16} />
		</a>
	{/each}
</div>

<style>
	.options {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.option {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 66px;
		padding: 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		color: var(--text-primary);
		text-decoration: none;
	}
	.option:hover {
		background: var(--bg-subtle);
	}
	.option > :global(svg:last-child) {
		color: var(--icon-secondary);
	}
	.tile {
		display: grid;
		place-items: center;
		width: 36px;
		height: 36px;
		flex: none;
		border-radius: 9px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
</style>
