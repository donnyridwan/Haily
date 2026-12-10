<!--
  A file download that looks like a Button. Uses `download` so the SPA router
  lets the browser fetch the file (PDF, spreadsheet) instead of routing to it.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';

	let {
		href,
		variant = 'secondary',
		size = 'md',
		full = false,
		children
	}: { href: string; variant?: 'primary' | 'secondary' | 'ghost'; size?: 'md' | 'lg'; full?: boolean; children: Snippet } = $props();
</script>

<a {href} download class="dl {variant} {size}" class:full>
	<Icon name="download" size={size === 'lg' ? 18 : 14} />
	<span>{@render children()}</span>
</a>

<style>
	.dl {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border: 1px solid transparent;
		font-weight: var(--weight-medium);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		white-space: nowrap;
		text-decoration: none;
		cursor: pointer;
	}
	.md {
		height: 32px;
		padding: 0 11px 0 9px;
		border-radius: var(--radius-button);
	}
	.lg {
		height: 44px;
		padding: 0 16px;
		border-radius: var(--radius-button-lg);
		font-size: var(--text-14);
	}
	.full {
		width: 100%;
	}
	.primary {
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
		box-shadow: var(--shadow-xs);
	}
	.primary:hover {
		opacity: 0.88;
	}
	.secondary {
		background: var(--action-secondary-bg);
		border-color: var(--border-default);
		color: var(--action-secondary-text);
		box-shadow: var(--shadow-xs);
	}
	.secondary:hover,
	.ghost:hover {
		background: var(--bg-muted);
	}
	.ghost {
		height: 28px;
		color: var(--text-body);
		font-weight: var(--weight-regular);
	}
</style>
