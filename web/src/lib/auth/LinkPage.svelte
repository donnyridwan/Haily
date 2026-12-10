<!-- Invite (/i/…) and password reset (/r/…) links: set a password, then sign in. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError, get, post } from '#lib/api/client.js';
	import { Button, Icon, PasswordInput } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { clientField, session, type SessionInfo } from '#lib/session.svelte.js';
	import { isApp, type Manifest } from '#lib/app/native.svelte.js';
	import AuthLayout from './AuthLayout.svelte';

	type Info = { kind: 'invite' | 'reset'; name: string; login: string | null; business_name: string; expires_at: string };
	let { token }: { token: string } = $props();

	let info = $state<Info | null>(null);
	let loadError = $state<string | null>(null);
	let password = $state('');
	let confirm = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);

	/** In the browser: offer the Android app when this server has one. */
	let apkUrl = $state<string | null>(null);
	$effect(() => {
		if (isApp()) return;
		get<Manifest>('/app/manifest')
			.then((m) => (apkUrl = m.apk_url))
			.catch(() => {});
	});

	$effect(() => {
		get<Info>(`/links/${encodeURIComponent(token)}`)
			.then((r) => (info = r))
			.catch((e) => (loadError = e instanceof ApiError ? e.code : 'unknown'));
	});

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = null;
		if (password.length < 8) return void (error = 'auth.password_too_short');
		if (password !== confirm) return void (error = 'mismatch');
		busy = true;
		try {
			const s = await post<SessionInfo>(`/links/${encodeURIComponent(token)}`, { password, ...clientField() });
			await session.signedIn(s);
			goto(s.user.is_admin ? '/' : '/me', { replaceState: true });
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
</script>

{#if loadError}
	<AuthLayout title={t('auth.link_problem')} lead={tError(loadError)}>
		<Button href="/login" variant="secondary" full>{t('auth.go_to_sign_in')}</Button>
	</AuthLayout>
{:else if info}
	<AuthLayout
		title={t('auth.hello', { name: info.name })}
		lead={info.kind === 'invite' ? t('auth.invite_lead', { business: info.business_name }) : t('auth.reset_lead')}
	>
		<form class="form" onsubmit={submit}>
			{#if info.login}
				<div class="field">
					<span class="label">{t('auth.signs_in_with')}</span>
					<span class="input readonly"><Icon name="smartphone" size={15} />{info.login}</span>
				</div>
			{/if}
			<label class="field">
				<span class="label">{t('auth.new_password')}</span>
				<PasswordInput bind:value={password} autocomplete="new-password" required invalid={error === 'auth.password_too_short'} />
				<span class="help">{t('auth.password_min')}</span>
			</label>
			<label class="field">
				<span class="label">{t('auth.confirm_password')}</span>
				<PasswordInput bind:value={confirm} autocomplete="new-password" required invalid={error === 'mismatch'} />
			</label>
			{#if error}<p class="field-error" role="alert">{error === 'mismatch' ? t('auth.password_mismatch') : tError(error)}</p>{/if}
			<span class="grow"></span>
			<Button type="submit" size="lg" full disabled={busy}>{t('auth.save_and_sign_in')}</Button>
		</form>
		{#if apkUrl && info.kind === 'invite'}
			<div class="app-card">
				<div class="row">
					<Icon name="smartphone" size={16} />
					<span class="medium">{t('auth.app_title')}</span>
				</div>
				<p class="hint">{t('auth.app_text')}</p>
				<img class="qr hide-phone" src={`/api/v1/qr.svg?text=${encodeURIComponent(location.href)}`} alt={t('auth.app_qr')} />
				<Button href={apkUrl} variant="secondary" full icon="download">{t('auth.app_download')}</Button>
			</div>
		{/if}
		{#snippet footer()}<Icon name="clock" size={13} />{t('auth.link_valid_until', { date: formatDate(info!.expires_at.slice(0, 10)) })}{/snippet}
	</AuthLayout>
{/if}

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
	}
	.app-card {
		width: 100%;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		border-radius: var(--radius-lg);
		border: 1px solid var(--border-default);
	}
	.app-card p {
		margin: 0;
	}
	.qr {
		align-self: center;
		width: 160px;
		height: 160px;
		color: var(--text-primary);
	}
	.readonly {
		display: flex;
		align-items: center;
		gap: 8px;
		background: var(--bg-muted);
		color: var(--text-primary);
	}
</style>
