<!--
  Tombol (Figma 34:879). Primary = black main action, secondary = thin outline,
  gray = helper tools (sort, filter), ghost = text only, danger = destructive.
  Sizes: sm 28px, md 32px (laptop), lg 44px (phone).
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';
	import Icon from './Icon.svelte';
	import type { IconName } from './icons.js';

	type Variant = 'primary' | 'secondary' | 'gray' | 'ghost' | 'danger';
	type Size = 'sm' | 'md' | 'lg';

	let {
		variant = 'primary',
		size = 'sm',
		href,
		icon,
		iconEnd,
		full = false,
		type = 'button',
		disabled = false,
		children,
		...rest
	}: {
		variant?: Variant;
		size?: Size;
		/** Render as a link that looks like a button. */
		href?: string;
		icon?: IconName;
		iconEnd?: IconName;
		full?: boolean;
		children?: Snippet;
	} & HTMLButtonAttributes = $props();

	const iconSize = $derived(size === 'lg' ? 18 : 14);
</script>

{#snippet content()}
	{#if icon}<Icon name={icon} size={iconSize} />{/if}
	{#if children}<span class="btn-label">{@render children()}</span>{/if}
	{#if iconEnd}<Icon name={iconEnd} size={iconSize} />{/if}
{/snippet}

{#if href && !disabled}
	<a {href} class="btn {variant} {size}" class:full>
		{@render content()}
	</a>
{:else}
	<button {type} {disabled} class="btn {variant} {size}" class:full {...rest}>
		{@render content()}
	</button>
{/if}

<style>
	.btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border: 1px solid transparent;
		background: transparent;
		font-weight: var(--weight-medium);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		letter-spacing: var(--ls-13);
		white-space: nowrap;
		text-decoration: none;
		cursor: pointer;
		user-select: none;
		transition:
			background-color 120ms ease,
			border-color 120ms ease,
			opacity 120ms ease;
	}
	.btn:disabled {
		cursor: not-allowed;
		opacity: 0.5;
	}
	.full {
		width: 100%;
	}

	/* Sizes */
	.sm {
		height: 28px;
		padding: 0 10px;
		border-radius: var(--radius-sm);
	}
	.md {
		height: 32px;
		padding: 0 12px;
		border-radius: var(--radius-button);
	}
	.lg {
		height: 44px;
		padding: 0 16px;
		border-radius: var(--radius-button-lg);
		font-size: var(--text-14);
		line-height: var(--lh-14);
		letter-spacing: var(--ls-14);
	}

	/* Variants */
	.primary {
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
		box-shadow: var(--shadow-xs);
	}
	.primary:hover:not(:disabled) {
		opacity: 0.88;
	}
	.secondary {
		background: var(--action-secondary-bg);
		border-color: var(--border-default);
		color: var(--action-secondary-text);
		box-shadow: var(--shadow-xs);
	}
	.secondary:hover:not(:disabled) {
		background: var(--bg-subtle);
	}
	.gray {
		background: var(--bg-muted);
		border-color: var(--border-subtle);
		color: var(--text-body);
		font-weight: var(--weight-regular);
	}
	.gray:hover:not(:disabled) {
		background: var(--bg-active);
	}
	.ghost {
		color: var(--text-body);
		font-weight: var(--weight-regular);
	}
	.ghost:hover:not(:disabled) {
		background: var(--bg-muted);
	}
	.danger {
		background: var(--action-secondary-bg);
		border-color: var(--border-default);
		color: var(--text-negative);
		box-shadow: var(--shadow-xs);
	}
	.danger:hover:not(:disabled) {
		background: var(--tint-red);
	}
	/* On phone, gray and ghost labels are medium weight (Figma "HP" size). */
	.lg.gray,
	.lg.ghost {
		font-weight: var(--weight-medium);
	}
</style>
