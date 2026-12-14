<!-- 11.5 Offboarding: last day, reason, assets to hand back. Replaces plain deactivation. -->
<script lang="ts">
	import { get, post } from '#lib/api/client.js';
	import { Button, DateInput, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { errorOf, today } from './labels.js';
	import { firstName } from './logic.js';
	import type { Asset } from './types.js';

	let { open = $bindable(false), employee, ondone }: { open?: boolean; employee: { id: number; name: string } | null; ondone: () => void } = $props();

	const REASONS = ['resigned', 'contract_end', 'dismissed', 'other'] as const;
	let lastDay = $state(today());
	let reason = $state<(typeof REASONS)[number]>('resigned');
	let note = $state('');
	let held = $state<Asset[]>([]);
	let returned = $state<number[]>([]);
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);

	$effect(() => {
		if (!open || !employee) return;
		error = null;
		returned = [];
		get<Asset[]>(`/employees/${employee.id}/assets`)
			.then((a) => (held = a.filter((x) => !x.returned_on)))
			.catch(() => (held = []));
	});

	function toggle(id: number) {
		returned = returned.includes(id) ? returned.filter((x) => x !== id) : [...returned, id];
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!employee) return;
		busy = true;
		error = null;
		try {
			const r = await post<{ scheduled: boolean }>(`/employees/${employee.id}/offboard`, { last_day: lastDay, reason, note: note.trim() || null, returned });
			toast.show(t(r.scheduled ? 'employees.offboard.scheduled' : 'employees.offboard.done', { date: formatDate(lastDay) }));
			open = false;
			note = '';
			ondone();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={t('employees.offboard.title', { name: employee?.name ?? '' })} width={460} description={t('employees.offboard.text', { name: firstName(employee?.name ?? '') })}>
	<form id="offboard-form" class="form" onsubmit={submit}>
		<div class="field">
			<span class="label">{t('employees.offboard.last_day')}</span>
			<DateInput bind:value={lastDay} required invalid={error?.field === 'last_day'} label={t('employees.offboard.last_day')} />
		</div>
		<label class="field">
			<span class="label">{t('employees.offboard.reason')}</span>
			<select class="select" bind:value={reason}>
				{#each REASONS as r (r)}<option value={r}>{t(`employees.exit_reason.${r}`)}</option>{/each}
			</select>
		</label>
		<label class="field">
			<span class="label">{t('employees.offboard.note')} <span class="opt">{t('common.optional')}</span></span>
			<input class="input" bind:value={note} maxlength="300" />
		</label>
		{#if held.length}
			<fieldset class="field assets">
				<legend class="label">{t('employees.offboard.assets')}</legend>
				{#each held as a (a.id)}
					<label class="asset">
						<input type="checkbox" checked={returned.includes(a.id)} onchange={() => toggle(a.id)} />
						<span>{a.name}{a.note ? ` · ${a.note}` : ''}</span>
					</label>
				{/each}
				<span class="help">{t('employees.offboard.assets_help')}</span>
			</fieldset>
		{/if}
		<ul class="list-c">
			{#each ['c1', 'c2', 'c3'] as k (k)}
				<li><Icon name="check" size={15} /><span>{t(`employees.offboard.${k}`)}</span></li>
			{/each}
		</ul>
		{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button variant="destructive" size="md" icon="userX" type="submit" form="offboard-form" disabled={busy}>{t('employees.offboard.confirm')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.assets {
		margin: 0;
		padding: 0;
		border: 0;
	}
	.asset {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 9px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.asset + .asset {
		margin-top: -1px;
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
</style>
