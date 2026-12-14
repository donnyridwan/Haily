<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError, post } from '#lib/api/client.js';
	import AuthLayout from '#lib/auth/AuthLayout.svelte';
	import { Button, Icon, PasswordInput } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { clientField, session, type SessionInfo } from '#lib/session.svelte.js';

	let login = $state('');
	let password = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		try {
			const info = await post<SessionInfo>('/auth/login', { login, password, ...clientField() });
			await session.signedIn(info);
			goto(info.user.is_admin && !session.isPersonal ? '/' : '/me', { replace: true });
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
</script>

<AuthLayout title={t('auth.sign_in_to', { name: session.pub?.name ?? t('app.name') })} lead={t('auth.sign_in_lead')}>
	<form class="form" onsubmit={submit}>
		<label class="field">
			<span class="label">{t('auth.login_label')}</span>
			<span class="input with-icon">
				<Icon name="smartphone" size={15} />
				<input bind:value={login} autocomplete="username" inputmode="email" required />
			</span>
		</label>
		<label class="field">
			<span class="label">{t('auth.password')}</span>
			<PasswordInput bind:value={password} autocomplete="current-password" required invalid={error === 'auth.invalid_credentials'} />
			{#if error}<span class="field-error" role="alert">{error === 'auth.invalid_credentials' ? t('auth.wrong_login') : tError(error)}</span>{/if}
		</label>
		<span class="grow"></span>
		<Button type="submit" size="lg" full disabled={busy}>{t('auth.sign_in')}</Button>
	</form>
	{#snippet footer()}<Icon name="key" size={13} />{t('auth.forgot')}{/snippet}
</AuthLayout>

<style>
	.form {
		width: 100%;
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.grow {
		flex: 1;
		/* Pushes the button down on phone; on laptop Figma has 20px above it, not 2 × 14. */
		margin-top: -8px;
	}
	.with-icon {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--icon-secondary);
	}
	.with-icon:focus-within {
		border-color: var(--icon-primary);
	}
	.with-icon input {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
	}
</style>
