<!-- 04.7 Manage shifts: list, add, edit, delete. Overnight shifts (end before start) get a "Past midnight" badge. -->
<script lang="ts">
	import { ApiError, del, patch, post } from '#lib/api/client.js';
	import { Badge, Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { parseHM, toTimeInput } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { hours, isOvernight, swatch } from './week.js';
	import type { Shift } from './types.js';

	let { open = $bindable(false), shifts, onchange }: { open?: boolean; shifts: Shift[]; onchange: () => void } = $props();

	let editing = $state<Shift | null>(null);
	let name = $state('');
	let start = $state('08:00');
	let end = $state('17:00');
	let error = $state<ApiError | null>(null);
	let busy = $state(false);
	let confirmDelete = $state<number | null>(null);

	function reset() {
		editing = null;
		name = '';
		start = '08:00';
		end = '17:00';
		error = null;
	}
	$effect(() => {
		if (open) {
			reset();
			confirmDelete = null;
		}
	});

	function edit(s: Shift) {
		editing = s;
		name = s.name;
		start = toTimeInput(s.start_min);
		end = toTimeInput(s.end_min);
		error = null;
		confirmDelete = null;
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		const body = { name, start_min: parseHM(start) ?? -1, end_min: parseHM(end) ?? -1 };
		busy = true;
		error = null;
		try {
			if (editing) await patch(`/shifts/${editing.id}`, body);
			else await post('/shifts', body);
			toast.show(t('attendance.shifts.saved'), 'ok');
			reset();
			onchange();
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}

	async function remove(s: Shift) {
		busy = true;
		try {
			await del(`/shifts/${s.id}`);
			toast.show(t('attendance.shifts.deleted'), 'ok');
			confirmDelete = null;
			if (editing?.id === s.id) reset();
			onchange();
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			busy = false;
		}
	}
	const ids = $derived(shifts.map((s) => s.id));
	const overnightNew = $derived.by(() => {
		const a = parseHM(start);
		const b = parseHM(end);
		return a !== null && b !== null && a !== b && isOvernight(a, b);
	});
</script>

<Dialog bind:open title={t('attendance.manage_shifts')} width={580}>
	<p class="hint sub">{t('attendance.shifts.sub')}</p>
	{#if shifts.length}
		<ul class="card list shifts">
			{#each shifts as s (s.id)}
				<li class="shift">
					{#if confirmDelete === s.id}
						<span class="spacer small">{t('attendance.shifts.delete_confirm', { name: s.name })}</span>
						<Button variant="secondary" onclick={() => (confirmDelete = null)}>{t('common.cancel')}</Button>
						<Button variant="danger" icon="trash" disabled={busy} onclick={() => remove(s)}>{t('common.delete')}</Button>
					{:else}
						<span class="sw" style:background={swatch({ kind: 'shift', shift_id: s.id }, ids)}></span>
						<span class="medium">{s.name}</span>
						<span class="mono">{hours(s, i18n.locale, ' – ')}</span>
						{#if isOvernight(s.start_min, s.end_min)}<Badge tone="gray" label={t('attendance.shifts.overnight')} />{/if}
						<span class="spacer"></span>
						<Button variant="ghost" icon="edit" aria-label={t('attendance.shifts.edit', { name: s.name })} onclick={() => edit(s)} />
						<Button variant="ghost" icon="trash" aria-label={t('attendance.shifts.delete', { name: s.name })} onclick={() => (confirmDelete = s.id)} />
					{/if}
				</li>
			{/each}
		</ul>
	{:else}
		<p class="hint">{t('attendance.shifts.empty')}</p>
	{/if}

	<form class="add" onsubmit={save}>
		<p class="medium small-13">{editing ? t('attendance.shifts.edit_title', { name: editing.name }) : t('attendance.shifts.add_title')}</p>
		<div class="add-row">
			<label class="field grow">
				<span class="label">{t('attendance.shifts.name')}</span>
				<input class="input" bind:value={name} maxlength="40" placeholder={t('attendance.shifts.name_ph')} required aria-invalid={error?.field === 'name'} />
			</label>
			<label class="field time">
				<span class="label">{t('attendance.shifts.in')}</span>
				<input class="input" type="time" bind:value={start} required aria-invalid={error?.field === 'start_min'} />
			</label>
			<label class="field time">
				<span class="label">{t('attendance.shifts.out')}</span>
				<input class="input" type="time" bind:value={end} required aria-invalid={error?.field === 'end_min'} />
			</label>
			<Button variant="secondary" size="md" icon={editing ? 'check' : 'plus'} type="submit" disabled={busy}>
				{editing ? t('attendance.shifts.save') : t('attendance.shifts.add')}
			</Button>
		</div>
		<div class="row">
			{#if overnightNew}<Badge tone="gray" label={t('attendance.shifts.overnight')} />{/if}
			{#if editing}<Button variant="ghost" onclick={reset}>{t('common.cancel')}</Button>{/if}
		</div>
		{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button size="md" onclick={() => (open = false)}>{t('common.done')}</Button>
	{/snippet}
</Dialog>

<style>
	.sub {
		margin: -6px 0 0;
	}
	.shift {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 52px;
		padding: 6px 14px;
	}
	.sw {
		width: 12px;
		height: 12px;
		border-radius: 3px;
		border: 1px solid var(--border-default);
		flex: none;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-body);
	}
	.add {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.add p {
		margin: 0;
	}
	.small-13 {
		font-size: var(--text-13);
	}
	.add-row {
		display: flex;
		align-items: flex-end;
		gap: 10px;
		flex-wrap: wrap;
	}
	.grow {
		flex: 1;
		min-width: 140px;
	}
	.time {
		width: 124px;
	}
	.add-row :global(.btn) {
		height: 38px;
	}
</style>
