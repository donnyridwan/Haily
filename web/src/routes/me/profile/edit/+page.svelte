<!-- 11.14 Employee asks to change their contact or bank data; an admin approves it. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError, get, upload } from '#lib/api/client.js';
	import { Button, Icon } from '#lib/components/index.js';
	import { formatPhone } from '#lib/employees/logic.js';
	import type { EmployeeDetail } from '#lib/employees/types.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import AttachmentField from '#lib/requests/AttachmentField.svelte';
	import { PROFILE_FIELDS, type ProfileField } from '#lib/requests/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const GROUPS: { title: string; fields: ProfileField[] }[] = [
		{ title: 'profile.change.contact', fields: ['phone', 'address'] },
		{ title: 'profile.change.emergency', fields: ['emergency_name', 'emergency_phone'] },
		{ title: 'profile.change.bank', fields: ['bank_name', 'bank_account', 'bank_holder'] }
	];

	let initial = $state<Record<ProfileField, string> | null>(null);
	let values = $state<Record<ProfileField, string> | null>(null);
	let reason = $state('');
	let file = $state<File | null>(null);
	let error = $state<ApiError | null>(null);
	let busy = $state(false);

	$effect(() => {
		const id = session.info?.user.employee_id;
		if (!id) return;
		get<EmployeeDetail>(`/employees/${id}`)
			.then((e) => {
				const v = Object.fromEntries(PROFILE_FIELDS.map((f) => [f, f === 'phone' ? formatPhone(e.phone) : (e[f] ?? '')])) as Record<ProfileField, string>;
				initial = { ...v };
				values = v;
			})
			.catch((e) => (error = e instanceof ApiError ? e : new ApiError(0, 'unknown')));
	});

	const changed = $derived(values && initial ? PROFILE_FIELDS.filter((f) => values![f].trim() !== initial![f].trim()) : []);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!values) return;
		busy = true;
		error = null;
		try {
			const fields = Object.fromEntries(changed.map((f) => [f, values![f].trim()]));
			const r = await upload<{ id: number }>('/me/requests', { kind: 'profile', ...fields, reason: reason.trim() || null, file });
			goto(`/me/requests/new/sent?id=${r.id}`, { replace: true });
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={t('profile.change.title')} back="/me/profile" close bell={false} />

{#if !values}
	<div class="content">
		{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{:else}<p class="hint">{t('common.loading')}</p>{/if}
	</div>
{:else}
	<form class="content form" onsubmit={submit}>
		{#each GROUPS as g (g.title)}
			<fieldset class="group">
				<legend class="label">{t(g.title)}</legend>
				{#each g.fields as f (f)}
					<label class="field">
						<span class="small muted">{t(`requests.profile_field.${f}`)}</span>
						{#if f === 'address'}
							<textarea class="textarea" maxlength="300" bind:value={values[f]} aria-invalid={error?.field === f}></textarea>
						{:else}
							<input class="input" bind:value={values[f]} maxlength={f === 'bank_account' ? 40 : 100} inputmode={f.endsWith('phone') ? 'tel' : undefined} aria-invalid={error?.field === f} />
						{/if}
					</label>
				{/each}
			</fieldset>
		{/each}
		<label class="field">
			<span class="label">{t('profile.change.reason')} <span class="muted opt">{t('common.optional')}</span></span>
			<textarea class="textarea" maxlength="1000" bind:value={reason}></textarea>
		</label>
		<AttachmentField bind:file label={t('profile.change.proof')} />
		<div class="note"><Icon name="info" size={15} /><span>{t('profile.change.note')}</span></div>
		{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
		<span class="spacer"></span>
		<Button size="lg" full type="submit" disabled={busy || changed.length === 0}>{t('requests.form.submit')}</Button>
	</form>
{/if}

<style>
	.form {
		flex: 1;
		gap: 16px;
	}
	.group {
		display: flex;
		flex-direction: column;
		gap: 10px;
		margin: 0;
		padding: 0;
		border: 0;
	}
	.opt {
		font-weight: var(--weight-regular);
	}
</style>
