<!-- Segmented control inside forms ("Segmen"): equal-width items on a muted track. -->
<script lang="ts" generics="T extends string | number">
	let {
		label,
		options,
		value = $bindable()
	}: {
		label: string;
		options: { value: T; label: string }[];
		value: T;
	} = $props();
</script>

<div class="field">
	<span class="label">{label}</span>
	<div class="track" role="radiogroup" aria-label={label}>
		{#each options as o (o.value)}
			<button type="button" role="radio" aria-checked={o.value === value} class:on={o.value === value} onclick={() => (value = o.value)}>
				{o.label}
			</button>
		{/each}
	</div>
</div>

<style>
	.track {
		display: flex;
		gap: 2px;
		height: 34px;
		padding: 3px;
		border-radius: 9px;
		background: var(--bg-muted);
	}
	button {
		flex: 1;
		min-width: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-14);
		cursor: pointer;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	button.on {
		background: var(--bg-surface);
		color: var(--text-primary);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
	}
	button:focus-visible {
		outline: 2px solid var(--icon-primary);
		outline-offset: -2px;
	}
</style>
