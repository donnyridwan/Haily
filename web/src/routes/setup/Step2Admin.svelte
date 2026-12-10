<!-- 01.3 Setup 2 · Admin account (+ "I also clock in"). The parent sends steps 1–2 to POST /setup. -->
<script lang="ts">
	import { PasswordInput } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import Toggle from '#lib/settings/Toggle.svelte';
	import type { AdminDraft } from './types.js';

	let {
		draft = $bindable(),
		error = null,
		onnext
	}: { draft: AdminDraft; error?: { code: string; field?: string } | null; onnext: () => void } = $props();

	let mismatch = $state(false);
	const fieldError = (f: string) => (error?.field === f ? tError(error.code) : null);

	function submit(e: SubmitEvent) {
		e.preventDefault();
		mismatch = draft.password !== draft.confirm;
		if (!mismatch) onnext();
	}
</script>

<form id="step-form" class="fields" onsubmit={submit}>
	<label class="field">
		<span class="label">{t('setup.full_name')}</span>
		<!-- svelte-ignore a11y_autofocus -->
		<input class="input" bind:value={draft.name} required maxlength="100" autocomplete="name" autofocus aria-invalid={!!fieldError('admin_name')} />
		{#if fieldError('admin_name')}<span class="field-error">{fieldError('admin_name')}</span>{/if}
	</label>
	<label class="field">
		<span class="label">{t('setup.login')}</span>
		<input class="input" bind:value={draft.login} required autocomplete="username" inputmode="email" aria-invalid={!!fieldError('login')} />
		{#if fieldError('login')}<span class="field-error">{fieldError('login')}</span>{:else}<span class="help">{t('setup.login_help')}</span>{/if}
	</label>
	<div class="grid-2">
		<label class="field">
			<span class="label">{t('setup.password')}</span>
			<PasswordInput bind:value={draft.password} autocomplete="new-password" required invalid={!!fieldError('password')} />
			{#if fieldError('password')}<span class="field-error">{fieldError('password')}</span>{:else}<span class="help">{t('setup.password_hint')}</span>{/if}
		</label>
		<label class="field">
			<span class="label">{t('setup.password_confirm')}</span>
			<PasswordInput bind:value={draft.confirm} autocomplete="new-password" required invalid={mismatch} />
			{#if mismatch}<span class="field-error" role="alert">{t('setup.password_mismatch')}</span>{/if}
		</label>
	</div>
	<div class="also">
		<span class="also-text">
			<span class="medium">{t('setup.also_employee')}</span>
			<span class="hint">{t('setup.also_employee_text')}</span>
		</span>
		<Toggle bind:checked={draft.alsoEmployee} label={t('setup.also_employee')} />
	</div>
	{#if error && !['admin_name', 'login', 'password'].includes(error.field ?? '')}
		<p class="field-error" role="alert">{tError(error.code)}</p>
	{/if}
</form>

<style>
	.also {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border: 1px solid var(--border-default);
		border-radius: 10px;
	}
	.also-text {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
</style>
