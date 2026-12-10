<!-- Admin files a request for an employee (05.5): approved at once and logged. -->
<script lang="ts">
	import { upload, ApiError } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import RequestFields from './RequestFields.svelte';
	import Segments from './Segments.svelte';
	import { draftComplete, draftFields, emptyDraft } from './logic.js';
	import { KINDS, type Category, type Draft, type LeaveType, type Preview } from './types.js';

	export type PickEmployee = { id: number; name: string; position: string; active: boolean };

	let {
		open = $bindable(false),
		employees,
		leaveTypes,
		categories,
		onsaved
	}: { open?: boolean; employees: PickEmployee[]; leaveTypes: LeaveType[]; categories: Category[]; onsaved: (id: number) => void } = $props();

	let employeeId = $state<number | null>(null);
	let draft = $state<Draft>(emptyDraft('leave', isoDate(new Date(), session.tz)));
	let preview = $state<Preview | null>(null);
	let error = $state<ApiError | null>(null);
	let busy = $state(false);

	const active = $derived(employees.filter((e) => e.active));
	const employee = $derived(active.find((e) => e.id === employeeId));

	$effect(() => {
		if (open) {
			draft = emptyDraft('leave', isoDate(new Date(), session.tz));
			employeeId = null;
			error = null;
		}
	});
	// Reset the per-kind error when the kind changes.
	$effect(() => {
		void draft.kind;
		error = null;
	});

	const generalError = $derived(error && (!error.field || error.field === 'kind') ? tError(error.code) : '');

	async function save() {
		if (!employeeId) {
			error = new ApiError(400, 'validation.required', 'employee_id');
			return;
		}
		busy = true;
		error = null;
		try {
			const r = await upload<{ id: number }>('/requests', draftFields(draft, { employee_id: employeeId }));
			toast.show(t('requests.created'));
			open = false;
			onsaved(r.id);
		} catch (e) {
			error = e instanceof ApiError ? e : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open panel width={460} title={t('requests.create_title')}>
	<div class="field">
		<label class="label" for="cr-emp">{t('requests.employee')}</label>
		<select id="cr-emp" class="select" bind:value={employeeId} aria-invalid={error?.field === 'employee_id'}>
			<option value={null} disabled>{t('requests.pick_employee')}</option>
			{#each active as e (e.id)}
				<option value={e.id}>{e.position ? `${e.name} · ${e.position}` : e.name}</option>
			{/each}
		</select>
		{#if error?.field === 'employee_id'}<span class="field-error" role="alert">{tError(error.code)}</span>{/if}
	</div>
	<div class="field">
		<span class="label">{t('requests.form.type')}</span>
		<Segments label={t('requests.form.type')} options={KINDS.map((k) => ({ value: k, label: t(`requests.kind_short.${k}`) }))} bind:value={draft.kind} />
	</div>
	{#key draft.kind}
		<RequestFields
			bind:draft
			bind:preview
			{leaveTypes}
			{categories}
			{employeeId}
			forEmployee
			employeeName={employee?.name ?? ''}
			{error}
			uid="cr"
		/>
	{/key}
	<div class="note"><Icon name="info" size={15} /><span>{t('requests.create_note')}</span></div>
	{#if generalError}<p class="field-error" role="alert">{generalError}</p>{/if}

	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="check" disabled={busy || !draftComplete(draft)} onclick={save}>{t('requests.save_approve')}</Button>
	{/snippet}
</Dialog>

<style>
	.note :global(svg) {
		flex: none;
		margin-top: 2px;
		color: var(--icon-secondary);
	}
</style>
