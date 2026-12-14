<!-- Edit an employee's details (side panel opened by "Ubah data"). -->
<script lang="ts">
	import { patch } from '#lib/api/client.js';
	import { Button, Dialog, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import FormSegments from './FormSegments.svelte';
	import { errorOf, typeLabel } from './labels.js';
	import { formatPhone } from './logic.js';
	import { EMPLOYMENT_TYPES, type EmployeeDetail, type Location } from './types.js';

	let {
		open = $bindable(false),
		employee,
		locations,
		onsaved
	}: { open?: boolean; employee: EmployeeDetail; locations: Location[]; onsaved: () => void } = $props();

	type Form = Record<
		'name' | 'position' | 'employee_no' | 'join_date' | 'probation_end' | 'employment_type' | 'phone' | 'email' | 'birth_date' | 'address' | 'emergency_name' | 'emergency_phone' | 'bank_name' | 'bank_account' | 'bank_holder',
		string
	>;
	let f = $state<Form>({} as Form);
	let initial: Form = {} as Form;
	let locationId = $state(0);
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);

	// Fill the form each time the panel opens.
	$effect(() => {
		if (!open) return;
		const e = employee;
		const next: Form = {
			name: e.name,
			position: e.position,
			employee_no: e.employee_no ?? '',
			join_date: e.join_date,
			probation_end: e.probation_end ?? '',
			employment_type: e.employment_type,
			phone: formatPhone(e.phone),
			email: e.email ?? '',
			birth_date: e.birth_date ?? '',
			address: e.address ?? '',
			emergency_name: e.emergency_name ?? '',
			emergency_phone: e.emergency_phone ?? '',
			bank_name: e.bank_name ?? '',
			bank_account: e.bank_account ?? '',
			bank_holder: e.bank_holder ?? ''
		};
		f = next;
		initial = { ...next };
		locationId = e.location_id;
		error = null;
	});

	const fieldError = (k: string) => (error?.field === k ? tError(error.code) : null);
	const known = ['name', 'position', 'employee_no', 'join_date', 'probation_end', 'phone', 'email', 'birth_date', 'address', 'emergency_name', 'emergency_phone', 'bank_name', 'bank_account', 'bank_holder', 'location_id'];

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		try {
			// Send only what changed, so the activity log names the right fields.
			const body: Record<string, string | number> = {};
			for (const k of Object.keys(f) as (keyof Form)[]) if (f[k] !== initial[k]) body[k] = f[k];
			if (locationId !== employee.location_id) body.location_id = locationId;
			if (Object.keys(body).length) await patch(`/employees/${employee.id}`, body);
			toast.show(t('employees.detail.saved'));
			open = false;
			onsaved();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
</script>

{#snippet text(key: keyof Form, label: string, opts: { type?: string; optional?: boolean; inputmode?: 'tel' | 'email' | 'numeric' } = {})}
	<label class="field">
		<span class="label">{label}{#if opts.optional}&nbsp;<span class="opt">{t('common.optional')}</span>{/if}</span>
		<input class="input" type={opts.type ?? 'text'} inputmode={opts.inputmode} bind:value={f[key]} aria-invalid={!!fieldError(key)} />
		{#if fieldError(key)}<span class="field-error">{fieldError(key)}</span>{/if}
	</label>
{/snippet}

<Dialog bind:open panel width={460} title={t('employees.detail.edit_title')}>
	<form id="edit-employee" class="form" onsubmit={submit} novalidate>
		<h3 class="sec">{t('employees.detail.work')}</h3>
		{@render text('name', t('employees.form.full_name'))}
		{@render text('position', t('employees.form.position'))}
		<div class="two">
			{@render text('employee_no', t('employees.form.employee_no'), { optional: true })}
			{@render text('join_date', t('employees.form.join_date'), { type: 'date' })}
		</div>
		{@render text('probation_end', t('employees.form.probation_end'), { type: 'date', optional: true })}
		<label class="field">
			<span class="label">{t('employees.form.location')}</span>
			<select class="select" bind:value={locationId}>
				{#each locations as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
			</select>
		</label>
		<FormSegments label={t('employees.form.type')} options={EMPLOYMENT_TYPES.map((v) => ({ value: v, label: typeLabel(v) }))} bind:value={f.employment_type} />

		<h3 class="sec">{t('employees.detail.personal')}</h3>
		<div class="two">
			{@render text('phone', t('employees.form.phone'), { inputmode: 'tel' })}
			{@render text('email', t('employees.form.email'), { type: 'email', inputmode: 'email' })}
		</div>
		<span class="help">{t('employees.form.login_help')}</span>
		{@render text('birth_date', t('employees.form.birth_date'), { type: 'date', optional: true })}
		<label class="field">
			<span class="label">{t('employees.form.address')}&nbsp;<span class="opt">{t('common.optional')}</span></span>
			<textarea class="textarea" bind:value={f.address} maxlength="300"></textarea>
		</label>
		<div class="two">
			{@render text('emergency_name', t('employees.form.emergency_name'), { optional: true })}
			{@render text('emergency_phone', t('employees.form.emergency_phone'), { inputmode: 'tel', optional: true })}
		</div>
		<div class="two">
			{@render text('bank_name', t('employees.form.bank_name'), { optional: true })}
			{@render text('bank_account', t('employees.form.bank_account'), { inputmode: 'numeric', optional: true })}
		</div>
		{@render text('bank_holder', t('employees.form.bank_holder'), { optional: true })}
		{#if error && !known.includes(error.field ?? '')}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="edit-employee" size="md" disabled={busy}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.sec {
		margin: 4px 0 0;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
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
	@media (max-width: 420px) {
		.two {
			grid-template-columns: 1fr;
		}
	}
</style>
