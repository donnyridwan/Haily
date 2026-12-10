<!-- Profile card: header with icon + title (+ optional right side), then the body. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon, type IconName } from '#lib/components/index.js';

	let { icon, title, count, right, children, flush = false }: { icon: IconName; title: string; count?: number; right?: Snippet; children: Snippet; flush?: boolean } = $props();
</script>

<section class="pcard">
	<header>
		<Icon name={icon} size={16} />
		<h2>{title}</h2>
		{#if count !== undefined}<span class="count">{count}</span>{/if}
		<span class="spacer"></span>
		{@render right?.()}
	</header>
	<div class:body={!flush}>{@render children()}</div>
</section>

<style>
	.pcard {
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
		min-width: 0;
	}
	header {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 48px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-subtle);
		color: var(--icon-primary);
	}
	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
		color: var(--text-primary);
	}
	.body {
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
</style>
