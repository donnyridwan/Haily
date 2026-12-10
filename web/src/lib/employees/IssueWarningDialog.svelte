<!-- Issue a warning letter (03.9): level, issue date, validity, reason, optional letter file. -->
<script lang="ts">
	import { upload } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import FormSegments from './FormSegments.svelte';
	import { errorOf, today } from './labels.js';
	import { addMonths, firstName } from './logic.js';

	let {
		open = $bindable(false),
		employee,
		level: initialLevel = 1,
		onissued
	}: { open?: boolean; employee: { id: number; name: string }; level?: number; onissued: () => void } = $props();

	let level = $state(1);
	let issuedOn = $state(today());
	let months = $state(6);
	let reason = $state('');
	let file = $state<File | null>(null);
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);
	let input = $state<HTMLInputElement>();

	$effect(() => {
		if (open) level = initialLevel;
	});

	const validUntil = $derived(issuedOn ? addMonths(issuedOn, months) : '');
	const fieldError = (f: string) => (error?.field === f ? tError(error.code) : null);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		try {
			await upload(`/employees/${employee.id}/warnings`, { level, issued_on: issuedOn, valid_until: validUntil, reason, file });
			toast.show(t('employees.warnings.issued_ok'));
			open = false;
			reason = '';
			file = null;
			issuedOn = today();
			onissued();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={t('employees.warnings.dialog_title', { name: employee.name })} width={500}>
	<form id="issue-warning" class="form" onsubmit={submit} novalidate>
		<p class="hint">{t('employees.warnings.dialog_text', { name: firstName(employee.name) })}</p>
		<FormSegments label={t('employees.warnings.level_label')} options={[1, 2, 3].map((n) => ({ value: n, label: t('employees.warnings.level', { n }) }))} bind:value={level} />
		<div class="two">
			<label class="field">
				<span class="label">{t('employees.warnings.issued_on')}</span>
				<input class="input" type="date" bind:value={issuedOn} required aria-invalid={!!fieldError('issued_on')} />
				{#if fieldError('issued_on')}<span class="field-error">{fieldError('issued_on')}</span>{/if}
			</label>
			<label class="field">
				<span class="label">{t('employees.warnings.validity')}</span>
				<select class="select" bind:value={months}>
					{#each [3, 6, 12] as n (n)}<option value={n}>{t('employees.warnings.months', { n })}</option>{/each}
				</select>
				{#if validUntil}<span class="help">{t('employees.warnings.until', { date: formatDate(validUntil) })}</span>{/if}
				{#if fieldError('valid_until')}<span class="field-error">{fieldError('valid_until')}</span>{/if}
			</label>
		</div>
		<label class="field">
			<span class="label">{t('employees.warnings.reason')}</span>
			<textarea class="textarea" bind:value={reason} required maxlength="1000" aria-invalid={!!fieldError('reason')}></textarea>
			{#if fieldError('reason')}<span class="field-error">{fieldError('reason')}</span>{/if}
		</label>
		<div class="field">
			<span class="label" id="att-label">{t('employees.warnings.attachment')} <span class="opt">{t('common.optional')}</span></span>
			<input bind:this={input} type="file" accept="application/pdf,image/jpeg,image/png,image/webp" hidden onchange={(e) => (file = e.currentTarget.files?.[0] ?? null)} />
			<button type="button" class="input pick" aria-labelledby="att-label" onclick={() => input?.click()}>
				<Icon name="paperclip" size={15} />
				<span class="ellipsis" class:muted={!file}>{file?.name ?? t('employees.warnings.choose_file')}</span>
			</button>
			{#if fieldError('file')}<span class="field-error">{fieldError('file')}</span>{/if}
		</div>
		{#if error && !['issued_on', 'valid_until', 'reason', 'file', 'level'].includes(error.field ?? '')}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="issue-warning" size="md" icon="flag" disabled={busy}>{t('employees.warnings.issue')}</Button>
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
	.two {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.opt {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.pick {
		display: flex;
		align-items: center;
		gap: 8px;
		text-align: left;
		cursor: pointer;
		color: var(--text-primary);
	}
	.pick :global(.icon) {
		flex: none;
		color: var(--icon-secondary);
	}
</style>
