<!--
  Time field as in Figma (clock icon, "07.55"). A transparent native time input
  covers the field, so the browser's own picker and keyboard entry still work.
-->
<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		value = $bindable(''),
		id,
		required = false,
		invalid = false,
		label,
		onchange
	}: { value?: string; id?: string; required?: boolean; invalid?: boolean; label?: string; onchange?: (value: string) => void } = $props();
</script>

<span class="input time-input" class:empty={!value} aria-invalid={invalid}>
	<Icon name="clock" size={14} />
	<span class="shown">{value ? value.slice(0, 5).replace(':', '.') : '--.--'}</span>
	<input
		type="time"
		{id}
		{required}
		aria-label={label}
		aria-invalid={invalid}
		bind:value
		onchange={(e) => onchange?.(e.currentTarget.value)}
		onclick={(e) => e.currentTarget.showPicker?.()}
	/>
</span>

<style>
	.time-input {
		position: relative;
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--icon-secondary);
	}
	.time-input:focus-within {
		border-color: var(--icon-primary);
	}
	.shown {
		color: var(--text-primary);
		font-variant-numeric: tabular-nums;
	}
	.empty .shown {
		color: var(--text-tertiary);
	}
	input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		opacity: 0;
		border: 0;
		cursor: pointer;
	}
	input::-webkit-calendar-picker-indicator {
		position: absolute;
		inset: 0;
		width: auto;
		height: auto;
		cursor: pointer;
	}
</style>
