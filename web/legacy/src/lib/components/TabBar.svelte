<!--
  Bottom tab bar on phone (Figma 34:1057 employee, 34:1088 admin).
  Inactive: gray icon + label. Active: black icon + label with a 2px bar on the top edge.
-->
<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';
	import { isActive, type NavItem } from './nav.js';

	let { items, current }: { items: NavItem[]; current: string } = $props();
</script>

<nav class="tabbar" aria-label={t('nav.main')}>
	{#each items as item (item.key)}
		{@const active = isActive(item.href, current, item.exact)}
		<a href={item.href} class="tab" class:active aria-current={active ? 'page' : undefined}>
			<span class="icon-box"><Icon name={item.icon} size={22} /></span>
			<span class="tab-label">{t(item.label)}</span>
		</a>
	{/each}
</nav>

<style>
	.tabbar {
		box-sizing: border-box;
		display: flex;
		align-items: flex-start;
		width: 100%;
		min-height: 78px;
		padding: 0 6px max(24px, env(safe-area-inset-bottom));
		background: var(--bg-surface);
		border-top: 1px solid var(--border-default);
	}
	.tab {
		position: relative;
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding-top: 10px;
		color: var(--icon-secondary);
		text-decoration: none;
	}
	.icon-box {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
	}
	.tab-label {
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--text-secondary);
		font-size: var(--text-11);
		line-height: var(--lh-11);
		letter-spacing: var(--ls-11);
	}
	.active {
		color: var(--icon-primary);
	}
	.active .tab-label {
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	.active::before {
		content: '';
		position: absolute;
		top: -1px;
		left: 50%;
		width: 26px;
		height: 2px;
		transform: translateX(-50%);
		background: var(--text-primary);
	}
</style>
