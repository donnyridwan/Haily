<!-- Number input with a unit right after the value ("10 menit"). -->
<script lang="ts">
	let {
		value = $bindable(0),
		unit,
		min,
		max,
		step = 1,
		width,
		id,
		label,
		invalid = false,
		onchange
	}: {
		value?: number;
		unit: string;
		min?: number;
		max?: number;
		step?: number;
		width?: number;
		id?: string;
		/** Accessible name when there is no <label for>. */
		label?: string;
		invalid?: boolean;
		onchange?: (value: number) => void;
	} = $props();
</script>

<span class="input num-unit" style:width={width ? `${width}px` : undefined} aria-invalid={invalid}>
	<input
		{id}
		type="number"
		inputmode="numeric"
		{min}
		{max}
		{step}
		aria-label={label}
		bind:value
		onchange={() => onchange?.(value)}
	/>
	<span class="unit">{unit}</span>
</span>

<style>
	.num-unit {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.num-unit:focus-within {
		border-color: var(--icon-primary);
	}
	input {
		flex: 1;
		min-width: 0;
		width: 100%;
		height: 36px;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
		-moz-appearance: textfield;
		appearance: textfield;
	}
	input::-webkit-outer-spin-button,
	input::-webkit-inner-spin-button {
		-webkit-appearance: none;
		margin: 0;
	}
	.unit {
		color: var(--text-secondary);
		white-space: nowrap;
	}
</style>
