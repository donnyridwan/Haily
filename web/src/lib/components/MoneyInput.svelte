<!-- Whole-Rupiah input with an "Rp" prefix and thousands separators. -->
<script lang="ts">
	import { i18n } from '#lib/i18n/index.svelte.js';

	let { value = $bindable(0), id, label, invalid = false }: { value?: number; id?: string; label?: string; invalid?: boolean } = $props();
	const fmt = (n: number) => (n ? new Intl.NumberFormat(i18n.locale === 'id' ? 'id-ID' : 'en-US').format(n) : '');
	let text = $state(fmt(value));
	$effect(() => {
		if (Number(text.replace(/\D/g, '') || 0) !== value) text = fmt(value);
	});
</script>

<span class="money" aria-invalid={invalid}>
	<span class="rp">Rp</span>
	<input
		{id}
		aria-label={label}
		inputmode="numeric"
		value={text}
		oninput={(e) => {
			const digits = e.currentTarget.value.replace(/\D/g, '').slice(0, 11);
			value = Number(digits || 0);
			text = fmt(value);
			e.currentTarget.value = text;
		}}
	/>
</span>

<style>
	.money {
		display: flex;
		height: 38px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		overflow: hidden;
		background: var(--bg-surface);
		min-width: 0;
	}
	.money:focus-within {
		border-color: var(--icon-primary);
	}
	.money[aria-invalid='true'] {
		border-color: var(--status-red-text);
	}
	.rp {
		display: grid;
		place-items: center;
		width: 39px;
		flex: none;
		background: var(--bg-muted);
		border-right: 1px solid var(--border-default);
		color: var(--text-secondary);
	}
	input {
		flex: 1;
		min-width: 0;
		border: 0;
		outline: none;
		padding: 0 12px;
		background: transparent;
		font-family: var(--font-mono);
	}
</style>
