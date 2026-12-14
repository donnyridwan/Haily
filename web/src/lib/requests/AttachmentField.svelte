<!-- Optional proof file for correction and data-change requests (same look as the request form). -->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { fileSize } from './logic.js';

	let { file = $bindable(null), label }: { file?: File | null; label: string } = $props();

	let input = $state<HTMLInputElement>();
	let url = $state<string | null>(null);
	$effect(() => {
		const u = file && file.type.startsWith('image/') ? URL.createObjectURL(file) : null;
		url = u;
		return () => {
			if (u) URL.revokeObjectURL(u);
		};
	});
	function pick(e: Event & { currentTarget: HTMLInputElement }) {
		const f = e.currentTarget.files?.[0];
		if (f) file = f;
		e.currentTarget.value = '';
	}
</script>

<div class="field">
	<span class="label">{label} <span class="muted opt">{t('common.optional')}</span></span>
	<input bind:this={input} class="visually-hidden" type="file" accept="image/*,application/pdf" onchange={pick} aria-label={label} tabindex="-1" />
	{#if file}
		<div class="file">
			<span class="thumb">
				{#if url}<img src={url} alt="" />{:else}<Icon name="file" size={18} />{/if}
			</span>
			<span class="file-main">
				<span class="ellipsis">{file.name}</span>
				<span class="muted small">{fileSize(file.size)}</span>
			</span>
			<button type="button" class="remove" onclick={() => (file = null)} aria-label={t('requests.form.remove_file')}>
				<Icon name="x" size={16} />
			</button>
		</div>
	{:else}
		<button type="button" class="add" onclick={() => input?.click()}>
			<Icon name="paperclip" size={16} />
			<span>{t('requests.form.add_file')}</span>
		</button>
	{/if}
</div>

<style>
	.opt {
		font-weight: var(--weight-regular);
	}
	.file {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 62px;
		padding: 10px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.thumb {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		flex: none;
		border-radius: var(--radius-sm);
		background: var(--bg-muted);
		color: var(--icon-secondary);
		overflow: hidden;
	}
	.thumb img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.file-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.remove {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
		border-radius: var(--radius-md);
	}
	.add {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
		height: 44px;
		border: 1px dashed var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--icon-secondary);
		cursor: pointer;
		font-size: var(--text-12);
	}
	.add span {
		color: var(--text-secondary);
	}
	.add:focus-visible,
	.remove:focus-visible {
		outline: 2px solid var(--icon-primary);
		outline-offset: 1px;
	}
</style>
