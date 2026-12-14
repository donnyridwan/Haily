<!-- Demo build only: says the data is made up and switches between the admin and employee view. -->
<script lang="ts">
	import { SegmentedControl } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Role } from './mock.js';

	let { role, onswitch }: { role: Role; onswitch: (role: Role) => void } = $props();
</script>

<div class="demo" role="note">
	<span><strong>{t('demo.title')}</strong> · {t('demo.hint')}</span>
	<SegmentedControl
		label={t('demo.view')}
		value={role}
		options={[
			{ value: 'admin', label: t('demo.admin') },
			{ value: 'employee', label: t('demo.employee') }
		]}
		onchange={onswitch}
	/>
</div>

<style>
	.demo {
		position: fixed;
		right: 16px;
		bottom: 16px;
		z-index: 70;
		display: flex;
		align-items: center;
		gap: 12px;
		max-width: calc(100vw - 32px);
		padding: 8px 8px 8px 14px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-card);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
		color: var(--text-body);
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	strong {
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	/* Above the employee tab bar on phones. */
	@media (max-width: 760px) {
		.demo {
			left: 12px;
			right: 12px;
			bottom: 84px;
			justify-content: space-between;
		}
		span {
			font-size: var(--text-12);
		}
	}
</style>
