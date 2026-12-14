<!--
  Account menu (Figma 02.4): view switch for admins who also clock in,
  language, theme, change password, sign out. Choices are saved to the account.
-->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { patch, post, ApiError } from '#lib/api/client.js';
	import { Button, Dialog, Icon, SegmentedControl, toast } from '#lib/components/index.js';
	import { i18n, t, tError, type Locale } from '#lib/i18n/index.svelte.js';
	import { formatPhone } from '#lib/employees/logic.js';
	import { session } from '#lib/session.svelte.js';
	import { theme, type ThemePreference } from '#lib/theme/theme.svelte.js';
	import { notifications } from './notifications.svelte.js';

	let { open = $bindable(false), up = false }: { open?: boolean; up?: boolean } = $props();

	let pwOpen = $state(false);
	let current = $state('');
	let next = $state('');
	let pwError = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);

	const user = $derived(session.user);

	async function setLocale(locale: Locale) {
		i18n.set(locale);
		await patch('/account', { locale }).catch(() => {});
	}
	async function setTheme(pref: ThemePreference) {
		theme.set(pref);
		await patch('/account', { theme: pref }).catch(() => {});
	}
	function switchMode(mode: 'business' | 'personal') {
		session.setMode(mode);
		open = false;
		goto(mode === 'business' ? '/' : '/me');
	}
	async function changePassword(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		pwError = null;
		try {
			await post('/account/password', { current, new: next });
			pwOpen = false;
			current = next = '';
			toast.show(t('account.password_changed'));
		} catch (err) {
			pwError = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}
	async function logout() {
		open = false;
		notifications.stop();
		await session.logout();
		goto('/login');
	}
</script>

{#if open && user}
	<div class="backdrop" role="presentation" onclick={() => (open = false)}></div>
	<div class="menu" class:up role="menu" aria-label={t('sidebar.account_menu')}>
		<div class="info">
			<span class="medium small">{user.name}</span>
			<span class="hint">{[user.phone ? formatPhone(user.phone) : user.email, user.is_admin ? t('account.role_admin') : t('account.role_employee')].filter(Boolean).join(' · ')}</span>
		</div>
		{#if user.is_admin && user.employee_id}
			<hr />
			<span class="section hint">{t('account.view')}</span>
			<button type="button" class="option" class:selected={session.mode === 'business'} onclick={() => switchMode('business')}>
				<Icon name="building" size={15} />
				<span class="opt-text"><span class="opt-title">{t('sidebar.manage_business')}</span><span class="opt-sub">{t('account.admin_menu')}</span></span>
				{#if session.mode === 'business'}<Icon name="check" size={14} />{/if}
			</button>
			<button type="button" class="option" class:selected={session.mode === 'personal'} onclick={() => switchMode('personal')}>
				<Icon name="user" size={15} />
				<span class="opt-text"><span class="opt-title">{t('sidebar.my_account')}</span><span class="opt-sub">{t('account.own_records')}</span></span>
				{#if session.mode === 'personal'}<Icon name="check" size={14} />{/if}
			</button>
		{/if}
		<hr />
		<div class="setting">
			<Icon name="globe" size={15} />
			<span class="grow">{t('language.label')}</span>
			<SegmentedControl
				label={t('language.label')}
				options={[
					{ value: 'id', label: 'ID' },
					{ value: 'en', label: 'EN' }
				]}
				value={i18n.locale}
				onchange={(v: string) => setLocale(v as Locale)}
			/>
		</div>
		<div class="setting">
			<Icon name={theme.resolved === 'dark' ? 'moon' : 'sun'} size={15} />
			<span class="grow">{t('theme.label')}</span>
			<select class="theme-select" value={theme.preference} onchange={(e) => setTheme(e.currentTarget.value as ThemePreference)} aria-label={t('theme.label')}>
				<option value="light">{t('theme.light')}</option>
				<option value="dark">{t('theme.dark')}</option>
				<option value="system">{t('theme.system')}</option>
			</select>
		</div>
		<button type="button" class="row-btn" onclick={() => ((pwOpen = true), (open = false))}><Icon name="key" size={15} />{t('account.change_password')}</button>
		<button type="button" class="row-btn" onclick={logout}><Icon name="logout" size={15} />{t('account.sign_out')}</button>
	</div>
{/if}

<Dialog bind:open={pwOpen} title={t('account.change_password')} width={420}>
	<form id="pw-form" class="stack" onsubmit={changePassword}>
		<label class="field">
			<span class="label">{t('account.current_password')}</span>
			<input class="input" type="password" autocomplete="current-password" required bind:value={current} aria-invalid={pwError?.code === 'auth.wrong_password'} />
		</label>
		<label class="field">
			<span class="label">{t('account.new_password')}</span>
			<input class="input" type="password" autocomplete="new-password" minlength="8" required bind:value={next} />
			<span class="help">{t('account.password_hint')}</span>
		</label>
		{#if pwError}<p class="field-error" role="alert">{tError(pwError.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => (pwOpen = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="pw-form" disabled={saving}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
	}
	.menu {
		position: absolute;
		z-index: 41;
		left: 0;
		top: calc(100% + 6px);
		width: 240px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: var(--radius-dialog);
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
	}
	.menu.up {
		top: auto;
		bottom: calc(100% + 6px);
	}
	.info {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 8px 10px;
	}
	hr {
		width: 100%;
		margin: 2px 0;
		border: 0;
		border-top: 1px solid var(--border-subtle);
	}
	.section {
		padding: 6px 10px 2px;
	}
	.option,
	.row-btn {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		font: inherit;
		font-size: var(--text-13);
		color: var(--text-body);
		text-align: left;
		cursor: pointer;
	}
	.option:hover,
	.row-btn:hover,
	.option.selected {
		background: var(--sidebar-active);
	}
	.option.selected .opt-title {
		font-weight: var(--weight-medium);
	}
	.opt-text {
		flex: 1;
		display: flex;
		flex-direction: column;
	}
	.opt-title {
		color: var(--text-primary);
	}
	.opt-sub {
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
	.setting {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 42px;
		padding: 4px 10px;
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.grow {
		flex: 1;
	}
	/* Compact controls, as in Figma 02.4. */
	.setting :global(.segmented button) {
		height: 20px;
		padding: 0 8px;
		font-size: var(--text-12);
	}
	.theme-select {
		height: 24px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-sm);
		background: var(--bg-surface);
		color: var(--text-primary);
		font: inherit;
		font-size: var(--text-12);
	}
</style>
