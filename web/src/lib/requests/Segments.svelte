<!-- Full-width segmented choice (request type, time-off type). -->
<script lang="ts" generics="T extends string | number">
	let {
		label,
		options,
		value = $bindable(),
		id,
		inline = false,
		onchange
	}: {
		label: string;
		options: { value: T; label: string }[];
		value: T | null;
		id?: string;
		/** Toolbar size instead of full width. */
		inline?: boolean;
		onchange?: (value: T) => void;
	} = $props();
</script>

<div class="seg" class:inline role="radiogroup" aria-label={label} {id}>
	{#each options as o (o.value)}
		<button type="button" role="radio" aria-checked={o.value === value} class:on={o.value === value} onclick={() => {
				value = o.value;
				onchange?.(o.value);
			}}>
			{o.label}
		</button>
	{/each}
</div>

<style>
	.seg {
		display: flex;
		gap: 2px;
		padding: 3px;
		border-radius: 9px;
		background: var(--bg-muted);
	}
	button {
		flex: 1 1 0;
		min-width: 0;
		height: 28px;
		padding: 0 8px;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		cursor: pointer;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.inline {
		display: inline-flex;
	}
	.inline button {
		flex: none;
		padding: 0 12px;
		font-size: var(--text-14);
		line-height: var(--lh-14);
	}
	button.on {
		background: var(--bg-surface);
		color: var(--text-primary);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
	}
</style>
