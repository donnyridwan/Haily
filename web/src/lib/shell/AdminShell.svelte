<!--
  Admin layout: sidebar on laptop (Figma 34:896), bottom tab bar on phone (34:1088).
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { adminNav, adminTabs, Sidebar, TabBar } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { initials, session } from '#lib/session.svelte.js';
	import AccountMenu from './AccountMenu.svelte';
	import EmployeeSearch from './EmployeeSearch.svelte';
	import { counts } from './counts.svelte.js';

	let { children }: { children: Snippet } = $props();
	let menuOpen = $state(false);
	/** Phones only allow the camera and GPS over HTTPS (localhost is exempt). */
	const insecure = location.protocol === 'http:' && !['localhost', '127.0.0.1'].includes(location.hostname);
	let searchOpen = $state(false);

	const info = $derived(session.info!);
	const items = $derived(adminNav.map((i) => (i.key === 'requests' && counts.pending ? { ...i, count: counts.pending } : i)));
	const STEP_NUMBER: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };
	const setup = $derived.by(() => {
		if (info.setup.complete) return undefined;
		const todo = info.setup.steps.filter((s) => s.state === 'todo');
		const next = todo.map((s) => t(`setup.step_${s.key}`)).join(' & ');
		const first = todo[0]?.key;
		return { done: info.setup.done, total: info.setup.total, next, href: first ? `/setup?step=${STEP_NUMBER[first] ?? 3}` : '/setup' };
	});
	$effect(() => {
		counts.load();
		const id = setInterval(() => counts.load(), 60_000);
		return () => clearInterval(id);
	});
</script>

<div class="admin">
	<div class="side hide-phone">
		<Sidebar
			business={{ name: info.business.name, initials: initials(info.business.name) }}
			{items}
			current={page.url.pathname}
			{setup}
			account={{ name: info.user.name, initials: initials(info.user.name), mode: 'business' }}
			onsearch={() => (searchOpen = true)}
			onaccount={() => (menuOpen = !menuOpen)}
		/>
		<div class="menu-anchor"><AccountMenu bind:open={menuOpen} up /></div>
	</div>
	<main class="main">
		{#if insecure}
			<p class="note https-note" data-tone="yellow" role="status">
				{t('shell.http_warning')}
				<a href="https://github.com/donnyridwan/haily/blob/main/docs/install-guide.md#https" target="_blank" rel="noreferrer">{t('shell.http_guide')}</a>
			</p>
		{/if}
		{@render children()}
	</main>
	<div class="tabs hide-laptop">
		<TabBar items={adminTabs} current={page.url.pathname} />
	</div>
</div>
<EmployeeSearch bind:open={searchOpen} />

<style>
	.admin {
		display: flex;
		min-height: 100dvh;
		background: var(--bg-surface);
	}
	.side {
		position: sticky;
		top: 0;
		height: 100dvh;
		flex: none;
	}
	.menu-anchor {
		position: absolute;
		left: 12px;
		right: 12px;
		bottom: 58px;
	}
	.https-note {
		margin: 12px 20px 0;
	}
	.main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	@media (max-width: 760px) {
		.admin {
			flex-direction: column;
		}
		.main {
			padding-bottom: calc(54px + max(24px, env(safe-area-inset-bottom)));
		}
		.tabs {
			position: fixed;
			left: 0;
			right: 0;
			bottom: 0;
			z-index: 20;
		}
	}
</style>
