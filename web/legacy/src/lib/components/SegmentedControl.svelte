<!-- Small radio group used for theme and language choices. -->
<script lang="ts" generics="T extends string">
	import Icon from './Icon.svelte';
	import type { IconName } from './icons.js';

	let {
		label,
		options,
		value,
		onchange
	}: {
		label: string;
		options: { value: T; label: string; icon?: IconName }[];
		value: T;
		onchange: (value: T) => void;
	} = $props();
</script>

<div class="segmented" role="radiogroup" aria-label={label}>
	{#each options as option (option.value)}
		<button
			type="button"
			role="radio"
			aria-checked={option.value === value}
			class:selected={option.value === value}
			onclick={() => onchange(option.value)}
		>
			{#if option.icon}<Icon name={option.icon} size={14} />{/if}
			<span>{option.label}</span>
		</button>
	{/each}
</div>

<style>
	.segmented {
		display: inline-flex;
		gap: 2px;
		padding: 2px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		border: 1px solid var(--border-subtle);
	}
	button {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 26px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--radius-sm);
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		cursor: pointer;
	}
	button.selected {
		background: var(--bg-surface);
		color: var(--text-primary);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
	}
</style>
