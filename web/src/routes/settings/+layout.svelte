<!--
  Settings shell (Figma 08): header, sub-menu on the left (laptop), section on the right.
  On phone the sub-menu is the /settings page itself and sections get a back link.
-->
<script lang="ts">
	import '#lib/settings/settings.css';
	import { page } from '$app/state';
	import { Icon, isActive } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { settingsSections } from '#lib/settings/sections.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
	const path = $derived(page.url.pathname);
	const section = $derived(settingsSections.find((s) => isActive(s.href, path)));
</script>

<div class="hide-phone"><PageHeader title={t('settings.title')} /></div>
<div class="hide-laptop">
	<PageHeader title={section ? t(section.label) : t('settings.title')} back={section ? '/settings' : '/more'} />
</div>

<div class="settings">
	<nav class="subnav hide-phone" aria-label={t('settings.menu')}>
		{#each settingsSections as s (s.key)}
			<a href={s.href} class="item" aria-current={section?.key === s.key ? 'page' : undefined}>
				<Icon name={s.icon} size={15} />
				<span>{t(s.label)}</span>
			</a>
		{/each}
	</nav>
	<div class="body">{@render children()}</div>
</div>

<style>
	.settings {
		flex: 1;
		display: flex;
		min-height: 0;
	}
	.subnav {
		flex: none;
		width: 230px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 16px 12px;
		border-right: 1px solid var(--border-default);
	}
	.item {
		display: flex;
		align-items: center;
		gap: 9px;
		height: 32px;
		padding: 0 8px;
		border-radius: var(--radius-sm);
		color: var(--text-body);
		text-decoration: none;
		white-space: nowrap;
	}
	.item :global(svg) {
		color: var(--icon-secondary);
	}
	.item:hover {
		background: var(--bg-subtle);
	}
	.item[aria-current='page'] {
		background: var(--sidebar-active);
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	.item[aria-current='page'] :global(svg) {
		color: var(--icon-primary);
	}
	.body {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 18px;
		padding: 24px 32px;
	}
	@media (max-width: 760px) {
		.body {
			padding: 16px;
			gap: 14px;
		}
	}
</style>
