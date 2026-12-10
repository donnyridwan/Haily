<script lang="ts">
	import { onMount } from 'svelte';
	import { api, type Health } from '#lib/api/client.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { Badge, Button, LanguageSwitcher, ThemeSwitcher } from '#lib/components/index.js';

	let health = $state<{ state: 'checking' } | { state: 'ok'; version: string } | { state: 'down' }>(
		{ state: 'checking' }
	);

	onMount(async () => {
		try {
			const h = await api<Health>('/health');
			health = { state: 'ok', version: h.version };
		} catch {
			health = { state: 'down' };
		}
	});
</script>

<svelte:head>
	<title>{t('app.name')}</title>
</svelte:head>

<main class="page">
	<div class="card">
		<div class="brand">
			<span class="logo" aria-hidden="true">H</span>
			<span class="name">{t('app.name')}</span>
		</div>
		<h1>{t('home.title')}</h1>
		<p class="lead">{t('home.lead')}</p>

		<div class="row">
			<span class="row-label">{t('home.server')}</span>
			{#if health.state === 'checking'}
				<Badge tone="gray" label={t('home.server_checking')} />
			{:else if health.state === 'ok'}
				<Badge tone="green" label={t('home.server_ok', { version: health.version })} />
			{:else}
				<Badge tone="red" label={t('home.server_down')} />
			{/if}
		</div>

		<div class="switchers">
			<LanguageSwitcher />
			<ThemeSwitcher />
		</div>

		<Button href="/dev/components" variant="secondary" size="md" iconEnd="arrowRight">
			{t('home.open_components')}
		</Button>
	</div>
</main>

<style>
	.page {
		min-height: 100dvh;
		display: grid;
		place-items: center;
		padding: 24px 16px;
		background-color: var(--bg-subtle);
		background-image: radial-gradient(var(--border-default) 1px, transparent 1px);
		background-size: 16px 16px;
	}
	.card {
		width: 100%;
		max-width: 440px;
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 16px;
		padding: 28px;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-card);
	}
	.brand {
		display: flex;
		align-items: center;
		gap: 9px;
	}
	.logo {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		border-radius: var(--radius-sm);
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
	}
	.name {
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	h1 {
		margin: 0;
		font-size: var(--text-24);
		line-height: var(--lh-24);
		letter-spacing: var(--ls-24);
		font-weight: var(--weight-medium);
	}
	.lead {
		margin: 0;
		color: var(--text-secondary);
	}
	.row {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.row-label {
		color: var(--text-secondary);
		font-size: var(--text-13);
	}
	.switchers {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
</style>
