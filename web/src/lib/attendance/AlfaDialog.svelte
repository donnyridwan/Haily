<!-- 04.4 Mark a day as Alfa (unexcused), or remove the mark. -->
<script lang="ts">
	import { ApiError, post } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { parseDate } from '#lib/format.js';
	import { formatDateLong, t, tError } from '#lib/i18n/index.svelte.js';

	export type AlfaTarget = { employee_id: number; name: string; date: string; unmark: boolean };

	let { open = $bindable(false), target, onsaved }: { open?: boolean; target: AlfaTarget | null; onsaved: () => void } = $props();

	let note = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);

	$effect(() => {
		if (open) {
			note = '';
			error = null;
		}
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!target) return;
		busy = true;
		error = null;
		try {
			await post('/attendance/alfa', { employee_id: target.employee_id, work_date: target.date, reason: note || null, unexcused: !target.unmark });
			toast.show(t(target.unmark ? 'attendance.alfa.removed' : 'attendance.alfa.saved'), 'ok');
			open = false;
			onsaved();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
	const date = $derived(target ? formatDateLong(parseDate(target.date), 'UTC') : '');
</script>

<Dialog bind:open title={target ? t(target.unmark ? 'attendance.alfa.unmark_title' : 'attendance.alfa.title', { name: target.name }) : ''} width={440}>
	{#if target}
		<form id="alfa-form" class="form" onsubmit={save}>
			<p class="hint sub">{t(target.unmark ? 'attendance.alfa.unmark_sub' : 'attendance.alfa.sub', { date })}</p>
			{#if !target.unmark}
				<div class="note"><Icon name="info" size={16} /><span>{t('attendance.alfa.note')}</span></div>
			{/if}
			<label class="field">
				<span class="label">{t('attendance.alfa.field')} <span class="muted">{t('common.optional')}</span></span>
				<input class="input" bind:value={note} maxlength="300" />
			</label>
			{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button variant="danger" size="md" icon="flag" type="submit" form="alfa-form" disabled={busy}>
			{t(target?.unmark ? 'attendance.alfa.unmark_confirm' : 'attendance.alfa.confirm')}
		</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.sub {
		margin: -6px 0 0;
	}
	.label .muted {
		font-weight: var(--weight-regular);
	}
</style>
