<!-- Logo upload row: preview tile, file name + hint, replace and (optional) remove. -->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { initials } from '#lib/session.svelte.js';

	let {
		src,
		name,
		filename,
		dashed = false,
		busy = false,
		onfile,
		onremove
	}: {
		src: string | null;
		/** Business name, for initials when there is no logo. */
		name: string;
		filename?: string | null;
		dashed?: boolean;
		busy?: boolean;
		onfile: (file: File) => void;
		onremove?: () => void;
	} = $props();

	let input = $state<HTMLInputElement>();
	let error = $state<string | null>(null);
	const MAX = 2 * 1024 * 1024;

	function pick(e: Event) {
		const file = (e.currentTarget as HTMLInputElement).files?.[0];
		(e.currentTarget as HTMLInputElement).value = '';
		if (!file) return;
		error = null;
		if (!/^image\/(png|jpeg)$/.test(file.type)) error = 'upload.bad_type';
		else if (file.size > MAX) error = 'upload.too_large';
		else onfile(file);
	}
</script>

<div class="logo-row" class:dashed>
	{#if src}
		<img class="tile" {src} alt="" />
	{:else}
		<span class="tile" aria-hidden="true">{initials(name || 'HAILY')}</span>
	{/if}
	<span class="text">
		<span class="file ellipsis">{filename || (src ? t('settings.business.logo_current') : t('settings.business.no_logo'))}</span>
		<span class="help">{t('settings.business.logo_hint')}</span>
		{#if error}<span class="field-error" role="alert">{tError(error)}</span>{/if}
	</span>
	<input bind:this={input} type="file" accept="image/png,image/jpeg" hidden onchange={pick} />
	<Button variant="secondary" size="md" icon="upload" disabled={busy} onclick={() => input?.click()}>
		{src ? t('settings.business.logo_replace') : t('settings.business.logo_upload')}
	</Button>
	{#if src && onremove}
		<button type="button" class="trash" onclick={onremove} disabled={busy} aria-label={t('settings.business.logo_remove')}>
			<Icon name="trash" size={15} />
		</button>
	{/if}
</div>

<style>
	.logo-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
	}
	.logo-row.dashed {
		border-style: dashed;
		gap: 14px;
	}
	.tile {
		display: grid;
		place-items: center;
		flex: none;
		width: 48px;
		height: 48px;
		border-radius: 10px;
		background: var(--accent-brand);
		color: var(--on-brand);
		font-size: var(--text-14);
		font-weight: var(--weight-medium);
		object-fit: cover;
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.file {
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
	}
	.trash {
		display: grid;
		place-items: center;
		width: 30px;
		height: 32px;
		border: 0;
		border-radius: var(--radius-md);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.trash:hover {
		background: var(--bg-muted);
	}
</style>
