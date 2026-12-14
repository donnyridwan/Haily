<!--
  Admin sidebar (Figma 34:896), 220px wide on laptop.
  Active menu: gray fill + 2px bar on the left edge. Bottom: setup card and the
  account row that switches between "Manage business" and "My account".
-->
<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';
	import { isActive, type NavItem } from './nav.js';

	type Setup = { done: number; total: number; next: string; href: string };
	type Account = { name: string; initials: string; mode: 'business' | 'personal' };

	let {
		business,
		items,
		current,
		setup,
		account,
		onsearch,
		onaccount
	}: {
		business: { name: string; initials: string };
		items: NavItem[];
		/** Current path, e.g. `page.url.pathname`. */
		current: string;
		/** Shown until the 6-step setup is complete. */
		setup?: Setup;
		account: Account;
		onsearch?: () => void;
		onaccount?: () => void;
	} = $props();

	const progress = $derived(
		setup && setup.total > 0 ? Math.min(100, Math.round((setup.done / setup.total) * 100)) : 0
	);
</script>

<aside class="sidebar">
	<div class="business">
		<span class="logo" aria-hidden="true">{business.initials}</span>
		<span class="business-name">{business.name}</span>
	</div>

	<button type="button" class="search" onclick={onsearch}>
		<Icon name="search" size={14} />
		<span class="search-text">{t('sidebar.search_placeholder')}</span>
		<kbd class="shortcut">⌘K</kbd>
	</button>

	<nav aria-label={t('nav.main')}>
		<ul class="menu">
			{#each items as item (item.key)}
				{@const active = isActive(item.href, current, item.exact)}
				<li>
					<a
						href={item.href}
						class="menu-item"
						class:active
						aria-current={active ? 'page' : undefined}
					>
						<Icon name={item.icon} size={16} />
						<span class="menu-label">{t(item.label)}</span>
						{#if item.count}
							<span class="menu-count">{item.count}</span>
						{/if}
					</a>
				</li>
			{/each}
		</ul>
	</nav>

	<div class="spacer"></div>

	{#if setup}
		<a class="setup" href={setup.href}>
			<span class="setup-top">
				<span class="setup-icon"><Icon name="building" size={12} /></span>
				<span class="setup-title">{t('sidebar.setup_title')}</span>
				<span
					class="setup-count"
					aria-label={t('sidebar.setup_progress', { done: setup.done, total: setup.total })}
					>{setup.done}/{setup.total}</span
				>
			</span>
			<span class="progress" aria-hidden="true">
				<span class="progress-fill" style:width="{progress}%"></span>
			</span>
			<span class="setup-bottom">
				<span class="setup-next">{setup.next}</span>
				<span class="setup-continue">{t('sidebar.setup_continue')}</span>
				<Icon name="chevronRight" size={12} />
			</span>
		</a>
	{/if}

	<button
		type="button"
		class="account"
		onclick={onaccount}
		aria-haspopup="menu"
		aria-label={t('sidebar.account_menu')}
	>
		<span class="avatar" aria-hidden="true">{account.initials}</span>
		<span class="account-text">
			<span class="account-name">{account.name}</span>
			<span class="account-mode"
				>{t(account.mode === 'business' ? 'sidebar.manage_business' : 'sidebar.my_account')}</span
			>
		</span>
		<Icon name="updown" size={14} />
	</button>
</aside>

<style>
	.sidebar {
		box-sizing: border-box;
		width: 220px;
		height: 100%;
		min-height: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 14px 12px 12px;
		background: var(--sidebar-bg);
		border-right: 1px solid var(--border-default);
		color: var(--text-primary);
	}

	.business {
		display: flex;
		align-items: center;
		gap: 9px;
		height: 36px;
		padding: 0 4px;
		margin-bottom: 10px;
	}
	.logo {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		border-radius: var(--radius-sm);
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: var(--text-11);
		line-height: 16px;
		font-weight: var(--weight-medium);
		letter-spacing: -0.01em;
	}
	.business-name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 15px;
		line-height: 20px;
		letter-spacing: -0.01em;
		font-weight: var(--weight-medium);
	}

	.search {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		height: 32px;
		padding: 0 6px 0 12px;
		margin-bottom: 12px;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		color: var(--icon-secondary);
		cursor: text;
		text-align: left;
	}
	.search-text {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--text-secondary);
		font-size: var(--text-14);
		line-height: var(--lh-14);
	}
	.shortcut {
		padding: 1px 5px;
		border-radius: 4px;
		background: var(--bg-muted);
		color: var(--text-secondary);
		font-family: var(--font-sans);
		font-size: 10px;
		line-height: 16px;
		font-weight: var(--weight-medium);
	}

	.menu {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.menu-item {
		position: relative;
		display: flex;
		align-items: center;
		gap: 9px;
		height: 32px;
		padding: 0 8px;
		border-radius: var(--radius-sm);
		color: var(--icon-primary);
		text-decoration: none;
	}
	.menu-item:hover {
		background: var(--bg-muted);
	}
	.menu-item.active {
		background: var(--sidebar-active);
	}
	.menu-item.active::before {
		content: '';
		position: absolute;
		left: -12px;
		top: 0;
		bottom: 0;
		width: 2px;
		background: var(--text-primary);
	}
	.menu-label {
		flex: 1;
		min-width: 0;
		color: var(--text-primary);
		font-size: var(--text-14);
		line-height: var(--lh-14);
	}
	.active .menu-label {
		font-weight: var(--weight-medium);
	}
	.menu-count {
		padding: 1px 6px;
		border-radius: 4px;
		background: var(--bg-muted);
		color: var(--text-body);
		font-size: var(--text-11);
		line-height: 16px;
		font-weight: var(--weight-medium);
	}
	.active .menu-count {
		background: var(--bg-surface);
	}

	.spacer {
		flex: 1;
		min-height: 16px;
	}

	.setup {
		box-sizing: border-box;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		margin-bottom: 8px;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		color: var(--text-primary);
		text-decoration: none;
	}
	.setup-top,
	.setup-bottom {
		display: flex;
		align-items: center;
	}
	.setup-top {
		gap: 8px;
	}
	.setup-bottom {
		gap: 4px;
		color: var(--icon-primary);
	}
	.setup-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 11px;
		background: var(--bg-inverse);
		color: var(--icon-inverse);
	}
	.setup-title {
		flex: 1;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		font-weight: var(--weight-medium);
	}
	.setup-count {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-secondary);
	}
	.progress {
		position: relative;
		display: block;
		height: 4px;
		border-radius: 2px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.progress-fill {
		position: absolute;
		inset: 0 auto 0 0;
		border-radius: 2px;
		background: var(--chart-line);
	}
	.setup-next {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-secondary);
	}
	.setup-continue {
		font-size: var(--text-12);
		line-height: var(--lh-12);
		font-weight: var(--weight-medium);
		color: var(--text-primary);
	}

	.account {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 10px 6px 0;
		border: 0;
		border-top: 1px solid var(--border-default);
		background: transparent;
		color: var(--icon-secondary);
		text-align: left;
		cursor: pointer;
	}
	.avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: 14px;
		background: var(--bg-active);
		color: var(--text-body);
		font-size: 10px;
		line-height: 16px;
		font-weight: var(--weight-medium);
	}
	.account-text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.account-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--text-primary);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		font-weight: var(--weight-medium);
	}
	.account-mode {
		color: var(--text-secondary);
		font-size: var(--text-12);
		line-height: var(--lh-12);
	}
</style>
