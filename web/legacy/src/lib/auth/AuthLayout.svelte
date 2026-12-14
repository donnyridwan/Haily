<!--
  Sign-in style page: centered card on a dotted background on laptop (Figma 01.1),
  full-screen column on phone (09.01 / 09.02).
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { initials, session } from '#lib/session.svelte.js';

	let { title, lead, children, footer }: { title: string; lead?: string; children: Snippet; footer?: Snippet } = $props();
	const name = $derived(session.pub?.name ?? session.info?.business.name ?? '');
</script>

<div class="auth">
	<div class="card">
		{#if session.pub?.logo_url}
			<img class="logo" src={session.pub.logo_url} alt="" />
		{:else}
			<span class="logo" aria-hidden="true">{initials(name || 'HAILY')}</span>
		{/if}
		<div class="titles">
			<h1>{title}</h1>
			{#if lead}<p class="lead">{lead}</p>{/if}
		</div>
		{@render children()}
		{#if footer}<div class="card-footer">{@render footer()}</div>{/if}
	</div>
	<p class="foot hint"><Icon name="lock" size={13} />{t('auth.data_on_own_server', { name: name || t('app.name'), host: location.host })}</p>
</div>

<style>
	.auth {
		min-height: 100dvh;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
		background-color: var(--bg-subtle);
		background-image: radial-gradient(var(--border-default) 1px, transparent 1px);
		background-size: 16px 16px;
	}
	.card {
		width: 100%;
		max-width: 420px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 20px;
		padding: 36px 36px 30px;
		border-radius: var(--radius-dialog);
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
	}
	.logo {
		display: grid;
		place-items: center;
		width: 48px;
		height: 48px;
		border-radius: var(--radius-lg);
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: var(--text-14);
		font-weight: var(--weight-medium);
		object-fit: cover;
	}
	.titles {
		display: flex;
		flex-direction: column;
		gap: 6px;
		text-align: center;
	}
	h1 {
		margin: 0;
		font-size: var(--text-24);
		font-weight: var(--weight-medium);
	}
	.lead {
		margin: 0;
		color: var(--text-secondary);
	}
	.card-footer {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--text-secondary);
		font-size: var(--text-12);
		line-height: var(--lh-12);
		text-align: center;
	}
	.foot {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0;
		padding-top: 24px;
		font-size: var(--text-12);
		line-height: var(--lh-12);
		text-align: center;
	}
	@media (min-width: 761px) {
		/* Figma 01.1: sign-in boxes are 40px, the rest of the app uses 38px. */
		.card :global(:is(.input, .select)) {
			min-height: 40px;
		}
	}
	@media (max-width: 760px) {
		.auth {
			justify-content: flex-start;
			padding: 0;
			background: var(--bg-surface);
		}
		.card {
			flex: 1;
			max-width: none;
			align-items: stretch;
			padding: 40px 20px 20px;
			border: 0;
			border-radius: 0;
			box-shadow: none;
		}
		.logo {
			width: 44px;
			height: 44px;
		}
		.titles {
			text-align: left;
		}
		.foot {
			padding: 0 20px 20px;
		}
	}
</style>
