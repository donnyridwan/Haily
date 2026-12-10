<!-- Sakelar (34x20 switch). `label` is the accessible name when no visible label points at it. -->
<script lang="ts">
	let {
		checked = $bindable(false),
		label,
		disabled = false,
		onchange
	}: { checked?: boolean; label: string; disabled?: boolean; onchange?: (checked: boolean) => void } = $props();
</script>

<button
	type="button"
	role="switch"
	class="toggle"
	aria-checked={checked}
	aria-label={label}
	{disabled}
	onclick={() => {
		checked = !checked;
		onchange?.(checked);
	}}
>
	<span class="knob"></span>
</button>

<style>
	.toggle {
		position: relative;
		flex: none;
		width: 34px;
		height: 20px;
		padding: 0;
		border: 0;
		border-radius: 10px;
		background: var(--bg-active);
		cursor: pointer;
		transition: background-color 120ms ease;
	}
	.toggle[aria-checked='true'] {
		background: var(--action-primary-bg);
	}
	.toggle:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
	.toggle:focus-visible {
		outline: 2px solid var(--icon-primary);
		outline-offset: 2px;
	}
	.knob {
		position: absolute;
		top: 2px;
		left: 2px;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
		transition: left 120ms ease;
	}
	.toggle[aria-checked='true'] .knob {
		left: 16px;
	}
</style>
