<!-- Upload a document (03.7): file, type, contract dates (contracts only), note. -->
<script lang="ts">
	import { upload } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { docTypeLabel, errorOf } from './labels.js';
	import { fileSize, firstName } from './logic.js';
	import { DOC_TYPES } from './types.js';

	let { open = $bindable(false), employee, onuploaded }: { open?: boolean; employee: { id: number; name: string }; onuploaded: () => void } = $props();

	const MAX = 10 * 1024 * 1024;
	let file = $state<File | null>(null);
	let docType = $state<string>('contract');
	let start = $state('');
	let end = $state('');
	let note = $state('');
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);
	let dragging = $state(false);
	let input = $state<HTMLInputElement>();

	function pick(f: File | null | undefined) {
		if (!f) return;
		error = f.size > MAX ? { code: 'upload.too_large', field: 'file' } : null;
		file = f.size > MAX ? null : f;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!file) return void (error = { code: 'validation.required', field: 'file' });
		busy = true;
		error = null;
		try {
			const contract = docType === 'contract';
			await upload(`/employees/${employee.id}/documents`, {
				file,
				doc_type: docType,
				note,
				contract_start: contract ? start : null,
				contract_end: contract ? end : null
			});
			toast.show(t('employees.docs.uploaded'));
			open = false;
			file = null;
			start = end = note = '';
			onuploaded();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={t('employees.docs.upload')} width={500}>
	<form id="upload-doc" class="form" onsubmit={submit}>
		<p class="hint">{t('employees.docs.dialog_text', { name: employee.name, first: firstName(employee.name) })}</p>
		<input bind:this={input} type="file" accept="application/pdf,image/jpeg,image/png,image/webp" hidden onchange={(e) => pick(e.currentTarget.files?.[0])} />
		<button
			type="button"
			class="drop"
			class:dragging
			data-invalid={error?.field === 'file'}
			onclick={() => input?.click()}
			ondragover={(e) => (e.preventDefault(), (dragging = true))}
			ondragleave={() => (dragging = false)}
			ondrop={(e) => (e.preventDefault(), (dragging = false), pick(e.dataTransfer?.files[0]))}
		>
			<Icon name="upload" size={20} />
			{#if file}
				<span class="fname">{file.name}</span>
				<span class="small muted">{t('employees.docs.replace', { size: fileSize(file.size, i18n.locale) })}</span>
			{:else}
				<span class="fname">{t('employees.docs.choose')}</span>
				<span class="small muted">{t('employees.docs.choose_hint')}</span>
			{/if}
		</button>
		{#if error?.field === 'file'}<span class="field-error">{tError(error.code)}</span>{/if}
		<label class="field">
			<span class="label">{t('employees.docs.doc_type')}</span>
			<select class="select" bind:value={docType}>
				{#each DOC_TYPES as d (d)}<option value={d}>{docTypeLabel(d)}</option>{/each}
			</select>
		</label>
		{#if docType === 'contract'}
			<div class="two">
				<label class="field">
					<span class="label">{t('employees.docs.start')}</span>
					<input class="input" type="date" bind:value={start} aria-invalid={error?.field === 'contract_start'} />
				</label>
				<label class="field">
					<span class="label">{t('employees.docs.end')}</span>
					<input class="input" type="date" bind:value={end} min={start || undefined} aria-invalid={error?.field === 'contract_end'} />
				</label>
			</div>
			{#if error?.field === 'contract_end' || error?.field === 'contract_start'}<span class="field-error">{tError(error.code)}</span>{/if}
		{/if}
		<span class="help">{t('employees.docs.dates_help')}</span>
		<label class="field">
			<span class="label">{t('employees.docs.note')} <span class="opt">{t('common.optional')}</span></span>
			<input class="input" bind:value={note} maxlength="500" />
		</label>
		{#if error && !['file', 'contract_start', 'contract_end'].includes(error.field ?? '')}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="upload-doc" size="md" icon="upload" disabled={busy}>{t('common.upload')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.hint {
		margin: 0;
	}
	.drop {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 106px;
		padding: 18px 16px;
		border: 1px dashed var(--border-default);
		border-radius: var(--radius-lg);
		background: var(--bg-subtle);
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.drop.dragging,
	.drop:hover {
		border-color: var(--icon-primary);
	}
	.drop[data-invalid='true'] {
		border-color: var(--status-red-text);
	}
	.fname {
		font-weight: var(--weight-medium);
		color: var(--text-primary);
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.two {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.opt {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
</style>
