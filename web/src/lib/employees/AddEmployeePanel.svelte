<!-- Add employee side panel (03.3). Saving creates the account and returns an invite link. -->
<script lang="ts">
	import { post } from '#lib/api/client.js';
	import { Button, Dialog, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import FormSegments from './FormSegments.svelte';
	import { errorOf, today, typeLabel } from './labels.js';
	import { EMPLOYMENT_TYPES, type LinkCreated, type Location } from './types.js';

	let {
		open = $bindable(false),
		locations,
		oncreated
	}: {
		open?: boolean;
		locations: Location[];
		oncreated: (r: { id: number; user_id: number; name: string; invite: LinkCreated | null }) => void;
	} = $props();

	let name = $state('');
	let position = $state('');
	let locationId = $state<number | null>(null);
	let joinDate = $state(today());
	let type = $state<string>('permanent');
	let login = $state('');
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);

	$effect(() => {
		if (open && locationId === null && locations.length) locationId = locations[0].id;
	});

	const fieldError = (f: string) => (error?.field === f ? tError(error.code) : null);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		const contact = login.trim();
		const isEmail = contact.includes('@');
		try {
			const r = await post<{ id: number; user_id: number; invite: LinkCreated | null }>('/employees', {
				name,
				position,
				location_id: locationId,
				join_date: joinDate,
				employment_type: type,
				phone: isEmail ? undefined : contact,
				email: isEmail ? contact : undefined
			});
			oncreated({ ...r, name: name.trim() });
			open = false;
			name = position = login = '';
			type = 'permanent';
			joinDate = today();
		} catch (err) {
			error = errorOf(err);
			// The server reports a missing/invalid login on `phone` or `email`; both are this one field.
			if (error.field === 'email') error.field = 'phone';
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open panel width={460} title={t('employees.add')}>
	<form id="add-employee" class="form" onsubmit={submit} novalidate>
		<label class="field">
			<span class="label">{t('employees.form.full_name')}</span>
			<input class="input" bind:value={name} required autocomplete="off" aria-invalid={!!fieldError('name')} />
			{#if fieldError('name')}<span class="field-error">{fieldError('name')}</span>{/if}
		</label>
		<label class="field">
			<span class="label">{t('employees.form.position')}</span>
			<input class="input" bind:value={position} required autocomplete="off" aria-invalid={!!fieldError('position')} />
			{#if fieldError('position')}<span class="field-error">{fieldError('position')}</span>{/if}
		</label>
		<div class="two">
			<label class="field">
				<span class="label">{t('employees.form.location')}</span>
				<select class="select" bind:value={locationId} aria-invalid={!!fieldError('location_id')}>
					{#each locations as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
				</select>
				{#if fieldError('location_id')}<span class="field-error">{fieldError('location_id')}</span>{/if}
				{#if !locations.length}<a class="help" href="/settings/locations">{t('employees.form.no_location')}</a>{/if}
			</label>
			<label class="field">
				<span class="label">{t('employees.form.join_date')}</span>
				<input class="input" type="date" bind:value={joinDate} aria-invalid={!!fieldError('join_date')} />
				{#if fieldError('join_date')}<span class="field-error">{fieldError('join_date')}</span>{/if}
			</label>
		</div>
		<FormSegments label={t('employees.form.type')} options={EMPLOYMENT_TYPES.map((v) => ({ value: v, label: typeLabel(v) }))} bind:value={type} />
		<label class="field">
			<span class="label">{t('employees.form.phone')}</span>
			<input class="input" bind:value={login} inputmode="tel" autocomplete="off" aria-invalid={!!fieldError('phone')} aria-describedby="login-help" />
			{#if fieldError('phone')}<span class="field-error">{fieldError('phone')}</span>{/if}
			<span class="help" id="login-help">{t('employees.form.phone_help')}</span>
		</label>
		<p class="note"><Icon name="info" size={15} /><span>{t('employees.form.later_note')}</span></p>
		{#if error && !['name', 'position', 'location_id', 'join_date', 'phone'].includes(error.field ?? '')}
			<p class="field-error" role="alert">{tError(error.code)}</p>
		{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="add-employee" size="md" icon="link" disabled={busy}>{t('employees.form.save_invite')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.two {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.note {
		margin: 0;
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
	}
	.note :global(.icon) {
		flex: none;
		color: var(--icon-secondary);
	}
	@media (max-width: 420px) {
		.two {
			grid-template-columns: 1fr;
		}
	}
</style>
