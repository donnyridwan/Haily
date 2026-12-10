<!-- Password box with a show/hide toggle. -->
<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';

	let { value = $bindable(''), invalid = false, ...rest }: { value?: string; invalid?: boolean } & Omit<HTMLInputAttributes, 'type' | 'value'> = $props();
	let shown = $state(false);
</script>

<span class="input with-icon" aria-invalid={invalid}>
	<Icon name="lock" size={15} />
	<input type={shown ? 'text' : 'password'} bind:value aria-invalid={invalid} {...rest} />
	<button type="button" class="eye" onclick={() => (shown = !shown)} aria-label={shown ? t('auth.hide_password') : t('auth.show_password')} aria-pressed={shown}>
		<Icon name={shown ? 'eyeOff' : 'eye'} size={15} />
	</button>
</span>

<style>
	.with-icon {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--icon-secondary);
	}
	.with-icon:focus-within {
		border-color: var(--icon-primary);
	}
	input {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
	}
	.eye {
		display: grid;
		place-items: center;
		padding: 2px;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
</style>
