<!-- Deactivate an employee (03.10): what happens, leaving date, optional reason. -->
<script lang="ts">
	import { post } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { errorOf, today } from './labels.js';
	import { firstName } from './logic.js';

	let { open = $bindable(false), employee, ondone }: { open?: boolean; employee: { id: number; name: string } | null; ondone: () => void } = $props();

	let date = $state(today());
	let reason = $state('');
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!employee) return;
		busy = true;
		error = null;
		try {
			await post(`/employees/${employee.id}/deactivate`, { date, reason });
			toast.show(t('employees.deactivate.done'));
			open = false;
			reason = '';
			ondone();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={t('employees.deactivate.title', { name: employee?.name ?? '' })} width={460}>
	<form id="deactivate-form" class="form" onsubmit={submit}>
		<p class="hint">{t('employees.deactivate.text', { name: firstName(employee?.name ?? '') })}</p>
		<ul class="list-c">
			{#each ['c1', 'c2', 'c3'] as k (k)}
				<li><Icon name="check" size={15} /><span>{t(`employees.deactivate.${k}`)}</span></li>
			{/each}
		</ul>
		<label class="field">
			<span class="label">{t('employees.deactivate.date')}</span>
			<input class="input" type="date" bind:value={date} required aria-invalid={error?.field === 'date'} />
		</label>
		<label class="field">
			<span class="label">{t('employees.deactivate.reason')} <span class="opt">{t('common.optional')}</span></span>
			<input class="input" bind:value={reason} maxlength="300" />
		</label>
		{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<button type="submit" form="deactivate-form" class="danger-btn" disabled={busy}><Icon name="userX" size={15} />{t('employees.deactivate.confirm')}</button>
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
	.list-c {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
		color: var(--text-body);
	}
	.list-c li {
		display: flex;
		gap: 8px;
		align-items: flex-start;
	}
	.list-c :global(.icon) {
		flex: none;
		margin-top: 2px;
		color: var(--icon-secondary);
	}
	.opt {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.danger-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 11px 0 9px;
		border: 0;
		border-radius: var(--radius-button);
		background: var(--status-red-text);
		color: var(--text-inverse);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
		cursor: pointer;
	}
	.danger-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
</style>
