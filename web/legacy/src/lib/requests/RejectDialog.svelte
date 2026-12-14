<!-- Reject a pending request, or cancel an approved one (05.3), with a required reason (05.4 dialog on laptop, 10.4 bottom sheet on phone). -->
<script lang="ts">
	import { post, ApiError } from '#lib/api/client.js';
	import { Button } from '#lib/components/index.js';
	import { formatRange } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import Sheet from './Sheet.svelte';
	import { kindLabel, requestTitle, typeName } from './logic.js';
	import type { RequestRow } from './types.js';

	let {
		open = $bindable(false),
		row,
		cancel = false,
		ondone
	}: { open?: boolean; row: RequestRow | null; cancel?: boolean; ondone: () => void } = $props();
	const k = $derived(cancel ? 'cancel_approved' : 'reject');

	let note = $state('');
	let busy = $state(false);
	let error = $state('');
	$effect(() => {
		if (open) {
			note = '';
			error = '';
		}
	});

	const first = $derived(row?.employee_name.split(' ')[0] ?? '');
	const subtitle = $derived(
		row ? (row.kind === 'leave' || row.kind === 'permit' ? `${typeName(row)} · ${formatRange(row.start_date, row.end_date)}` : requestTitle(row)) : ''
	);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!row || !note.trim()) return;
		busy = true;
		error = '';
		try {
			await post(`/requests/${row.id}/${cancel ? 'cancel' : 'reject'}`, { note: note.trim() });
			open = false;
			ondone();
		} catch (err) {
			error = tError(err instanceof ApiError ? err.code : null);
		} finally {
			busy = false;
		}
	}
</script>

{#if row}
	<Sheet
		bind:open
		dialogOnLaptop
		title={t(`requests.${k}_title`, { kind: kindLabel(row).toLocaleLowerCase(), name: row.employee_name })}
		{subtitle}
	>
		<form class="form" onsubmit={submit}>
			<div class="field">
				<label class="label" for="reject-note">{t(`requests.${k}_reason`)}</label>
				<textarea id="reject-note" class="textarea" maxlength="500" required bind:value={note}></textarea>
				<span class="help">{t(`requests.${k}_help`, { name: first })}</span>
				{#if error}<span class="field-error" role="alert">{error}</span>{/if}
			</div>
			<div class="actions hide-phone">
				<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
				<Button variant="destructive" size="md" icon="x" type="submit" disabled={busy || !note.trim()}>{t(`requests.${k}_submit`)}</Button>
			</div>
			<div class="stack-actions hide-laptop">
				<Button size="lg" full type="submit" disabled={busy || !note.trim()}>{t(`requests.${k}_submit`)}</Button>
				<Button variant="secondary" size="lg" full onclick={() => (open = false)}>{t('common.cancel')}</Button>
			</div>
		</form>
	</Sheet>
{/if}

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.textarea {
		height: 88px;
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}
	.stack-actions {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
</style>
