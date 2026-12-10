<script lang="ts">
	import '#lib/theme/base.css';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Toaster } from '#lib/components/index.js';
	import { i18n, t } from '#lib/i18n/index.svelte.js';
	import { app, isApp } from '#lib/app/native.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import AdminShell from '#lib/shell/AdminShell.svelte';
	import EmployeeShell from '#lib/shell/EmployeeShell.svelte';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import { theme } from '#lib/theme/theme.svelte.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	i18n.init();
	$effect(() => theme.init());
	$effect(() => {
		document.documentElement.dataset.theme = theme.resolved;
	});
	$effect(() => {
		document.documentElement.lang = i18n.locale;
	});

	session.load();

	const path = $derived(page.url.pathname);
	/** Pages that work without signing in and render without the app shell. */
	const isPublic = $derived(/^\/(login|setup|connect|i\/|r\/|dev\/)/.test(path));
	const isEmployeeArea = $derived(path === '/me' || path.startsWith('/me/'));

	/** Where the user should be instead of `path`, or null when the page is fine. */
	const redirect = $derived.by(() => {
		if (!session.loaded) return null;
		if (isApp() && !app.server) return path === '/connect' || path.startsWith('/i/') || path.startsWith('/r/') ? null : '/connect';
		if (session.pub?.needs_setup) return path.startsWith('/setup') ? null : '/setup';
		const user = session.user;
		if (!user) return isPublic && !path.startsWith('/setup') ? null : `/login`;
		if (path === '/login') return user.is_admin && !session.isPersonal ? '/' : '/me';
		if (isPublic) return null;
		if (!user.is_admin && !isEmployeeArea) return '/me';
		if (isEmployeeArea && !user.employee_id) return '/';
		return null;
	});

	$effect(() => {
		if (redirect && redirect !== path) goto(redirect, { replaceState: true });
	});
	$effect(() => {
		if (session.user) notifications.start();
		else notifications.stop();
	});
</script>

<svelte:head><title>{session.info?.business.name ?? session.pub?.name ?? t('app.name')}</title></svelte:head>

{#if !session.loaded || (redirect && redirect !== path)}
	<div class="boot" aria-busy="true"><span class="hint">{t('common.loading')}</span></div>
{:else if isPublic || !session.user}
	{@render children()}
{:else if isEmployeeArea}
	<EmployeeShell>{@render children()}</EmployeeShell>
{:else}
	<AdminShell>{@render children()}</AdminShell>
{/if}
{#if app.apkUpdate}
	<a class="apk-update" href={app.apkUpdate}>{t('connect.apk_outdated')}</a>
{/if}
<Toaster />

<style>
	.apk-update {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		z-index: 60;
		padding: 10px 16px;
		background: var(--status-yellow-bg);
		color: var(--status-yellow-text);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		text-align: center;
	}
	.boot {
		display: grid;
		place-items: center;
		min-height: 100dvh;
	}
</style>
