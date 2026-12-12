<!--
  Date field as in Figma (calendar icon, "2 Okt 2025"). A transparent native date
  input covers the field, so the browser's own picker and keyboard entry still work.
-->
<script lang="ts">
	import { formatDate } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';

	let {
		value = $bindable(''),
		id,
		min,
		max,
		required = false,
		invalid = false,
		label,
		display = {}
	}: {
		value?: string;
		id?: string;
		min?: string;
		max?: string;
		required?: boolean;
		invalid?: boolean;
		label?: string;
		/** formatDate options, e.g. `{ weekday: true, year: false }` for "Sen, 22 Des" (Figma 09.17). */
		display?: Parameters<typeof formatDate>[1];
	} = $props();
</script>

<span class="input date-input" class:empty={!value} aria-invalid={invalid}>
	<Icon name="calendar" size={14} />
	<span class="shown">{value ? formatDate(value, display) : t('common.pick_date')}</span>
	<input
		type="date"
		{id}
		{min}
		{max}
		{required}
		aria-label={label}
		aria-invalid={invalid}
		bind:value
		onclick={(e) => e.currentTarget.showPicker?.()}
	/>
</span>

<style>
	.date-input {
		position: relative;
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--icon-secondary);
	}
	.date-input:focus-within {
		border-color: var(--icon-primary);
	}
	.shown {
		color: var(--text-primary);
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
