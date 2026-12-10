<!-- Empty state: icon, title, text and an optional action. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	import type { IconName } from './icons.js';

	let { icon = 'inbox', title, text, children }: { icon?: IconName; title: string; text?: string; children?: Snippet } = $props();
</script>

<div class="empty">
	<span class="icon"><Icon name={icon} size={20} /></span>
	<p class="title">{title}</p>
	{#if text}<p class="text">{text}</p>{/if}
	{@render children?.()}
</div>

<style>
	.empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 48px 20px;
		text-align: center;
	}
	.icon {
		display: grid;
		place-items: center;
		width: 44px;
		height: 44px;
		border-radius: var(--radius-lg);
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.title {
		margin: 4px 0 0;
		font-weight: var(--weight-medium);
	}
	.text {
		margin: 0;
		max-width: 360px;
		color: var(--text-secondary);
	}
</style>
