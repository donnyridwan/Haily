<!-- Employee profile (09.30): own data (read-only), documents, warnings, settings, sign out. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { get, patch, post, upload } from '#lib/api/client.js';
	import { Avatar, Button, Dialog, Icon, PasswordInput, SegmentedControl, toast, type IconName } from '#lib/components/index.js';
	import { errorOf, typeLabel } from '#lib/employees/labels.js';
	import { formatPhone, latestContractEnd, maskAccount } from '#lib/employees/logic.js';
	import type { DocumentRow, EmployeeDetail, WarningRow } from '#lib/employees/types.js';
	import { formatDate } from '#lib/format.js';
	import { i18n, t, tError, type Locale } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import { theme, type ThemePreference } from '#lib/theme/theme.svelte.js';

	const employeeId = $derived(session.user?.employee_id ?? null);

	let emp = $state<EmployeeDetail | null>(null);
	let docs = $state<DocumentRow[] | null>(null);
	let warnings = $state<WarningRow[] | null>(null);
	let unread = $state<number | null>(null);
	let loadError = $state<string | null>(null);
	let photoVersion = $state(0);
	let photoInput = $state<HTMLInputElement>();

	let pwOpen = $state(false);
	let current = $state('');
	let next = $state('');
	let pwError = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);

	async function loadEmp(id: number) {
		try {
			emp = await get<EmployeeDetail>(`/employees/${id}`);
			loadError = null;
		} catch (err) {
			loadError = errorOf(err).code;
		}
	}

	$effect(() => {
		const id = employeeId;
		if (!id) return;
		loadEmp(id);
		get<DocumentRow[]>(`/employees/${id}/documents`)
			.then((d) => (docs = d))
			.catch(() => (docs = []));
		get<WarningRow[]>(`/employees/${id}/warnings`)
			.then((w) => (warnings = w))
			.catch(() => (warnings = []));
		get<{ unread: number }>('/announcements')
			.then((a) => (unread = a.unread))
			.catch(() => {});
		get<{ acked: boolean }[]>('/policies?mine=1')
			.then((p) => (policiesNew = p.filter((x) => !x.acked).length))
			.catch(() => {});
		get<{ returned_on: string | null }[]>('/me/assets')
			.then((a) => (assetsHeld = a.filter((x) => !x.returned_on).length))
			.catch(() => {});
	});
	let assetsHeld = $state<number | null>(null);
	let policiesNew = $state<number | null>(null);

	const contractEnd = $derived(docs ? latestContractEnd(docs) : null);
	const activeWarnings = $derived(warnings?.filter((w) => w.active).length ?? 0);
	const photo = $derived(emp?.has_photo ? `/api/v1/employees/${emp.id}/photo?v=${photoVersion}` : null);

	type Row = { href?: string; onclick?: () => void; icon: IconName; label: string; meta?: string };
	const rows = $derived<Row[]>([
		{ href: '/me/profile/documents', icon: 'folder', label: t('profile.my_documents'), meta: docs ? t('profile.documents_count', { n: docs.length }) : '' },
		{
			href: '/me/profile/warnings',
			icon: 'flag',
			label: t('profile.warnings'),
			meta: !warnings ? '' : activeWarnings ? t('profile.warnings_active', { n: activeWarnings }) : warnings.length ? '' : t('profile.none')
		},
		{ href: '/me/policies', icon: 'file', label: t('profile.policies'), meta: policiesNew ? t('profile.new_count', { n: policiesNew }) : '' },
		{ href: '/me/profile/assets', icon: 'layers', label: t('profile.assets'), meta: assetsHeld ? t('profile.assets_count', { n: assetsHeld }) : '' },
		{ href: '/me/info', icon: 'megaphone', label: t('profile.announcements'), meta: unread ? t('profile.new_count', { n: unread }) : '' },
		{ onclick: () => ((pwOpen = true), (pwError = null)), icon: 'key', label: t('profile.change_password') }
	]);

	async function setLocale(locale: Locale) {
		i18n.set(locale);
		await patch('/account', { locale }).catch(() => {});
	}
	async function setTheme(pref: ThemePreference) {
		theme.set(pref);
		await patch('/account', { theme: pref }).catch(() => {});
	}

	async function changePassword(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		pwError = null;
		try {
			await post('/account/password', { current, new: next });
			pwOpen = false;
			current = next = '';
			toast.show(t('profile.password_changed'));
		} catch (err) {
			pwError = errorOf(err);
		} finally {
			saving = false;
		}
	}

	async function uploadPhoto(file: File | undefined) {
		if (!file || !emp) return;
		try {
			await upload(`/employees/${emp.id}/photo`, { file });
			await loadEmp(emp.id);
			photoVersion++;
			toast.show(t('profile.photo_saved'));
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
		if (photoInput) photoInput.value = '';
	}

	async function signOut() {
		notifications.stop();
		await session.logout();
		goto('/login');
	}
</script>

<PageHeader title={t('profile.title')} />

<input bind:this={photoInput} type="file" accept="image/jpeg,image/png,image/webp" hidden onchange={(e) => uploadPhoto(e.currentTarget.files?.[0])} />

<div class="phone body">
	{#if loadError}
		<p class="field-error" role="alert">{tError(loadError)}</p>
	{/if}
	<div class="identity">
		<button type="button" class="avatar-btn" aria-label={t('profile.photo_change')} onclick={() => photoInput?.click()}>
			<Avatar name={emp?.name ?? session.user?.name ?? ''} src={photo} size={52} />
			<span class="cam"><Icon name="camera" size={11} /></span>
		</button>
		<div class="id-text">
			<span class="name">{emp?.name ?? session.user?.name}</span>
			{#if emp}<span class="hint">{emp.position} · {emp.location_name}</span>{/if}
		</div>
	</div>

	<ul class="list card menu">
		{#each rows as r (r.label)}
			<li>
				{#if r.href}
					<a class="list-item" href={r.href}>
						<Icon name={r.icon} size={17} /><span class="grow">{r.label}</span>
						{#if r.meta}<span class="hint">{r.meta}</span>{/if}
						<Icon name="chevronRight" size={14} />
					</a>
				{:else}
					<button type="button" class="list-item" onclick={r.onclick}>
						<Icon name={r.icon} size={17} /><span class="grow">{r.label}</span>
						<Icon name="chevronRight" size={14} />
					</button>
				{/if}
			</li>
		{/each}
	</ul>

	{#if emp}
		<section class="card data">
			<h2 class="card-title">{t('profile.personal')}</h2>
			<dl class="kv small-kv">
				<dt>{t('profile.employee_no')}</dt>
				<dd>{emp.employee_no || '–'}</dd>
				<dt>{t('profile.join_date')}</dt>
				<dd>{formatDate(emp.join_date)}</dd>
				<dt>{t('profile.type')}</dt>
				<dd>{contractEnd ? t('profile.contract_until', { date: formatDate(contractEnd) }) : typeLabel(emp.employment_type)}</dd>
				<dt>{t('profile.phone')}</dt>
				<dd>{formatPhone(emp.phone) || emp.email || '–'}</dd>
				<dt>{t('profile.bank')}</dt>
				<dd>{[emp.bank_name, maskAccount(emp.bank_account)].filter(Boolean).join(' ') || '–'}</dd>
			</dl>
			<p class="small muted m0">
				{t('profile.wrong')} <a class="change-link" href="/me/profile/edit">{t('profile.request_change')}<Icon name="chevronRight" size={12} /></a>
			</p>
		</section>
	{/if}

	<section class="card settings">
		<h2 class="card-title">{t('profile.settings')}</h2>
		<div class="setting">
			<Icon name="globe" size={17} />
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
			<Icon name={theme.resolved === 'dark' ? 'moon' : 'sun'} size={17} />
			<span class="grow">{t('theme.label')}</span>
			<select class="theme-select" value={theme.preference} onchange={(e) => setTheme(e.currentTarget.value as ThemePreference)} aria-label={t('theme.label')}>
				<option value="light">{t('theme.light')}</option>
				<option value="dark">{t('theme.dark')}</option>
				<option value="system">{t('theme.system')}</option>
			</select>
		</div>
	</section>

	<span class="spacer"></span>
	<button type="button" class="signout" onclick={signOut}><Icon name="logout" size={18} />{t('profile.sign_out')}</button>
</div>

<Dialog bind:open={pwOpen} title={t('profile.change_password')} width={420}>
	<form id="me-pw-form" class="stack" onsubmit={changePassword}>
		<label class="field">
			<span class="label">{t('profile.current_password')}</span>
			<PasswordInput bind:value={current} autocomplete="current-password" invalid={pwError?.field === 'current'} />
			{#if pwError?.field === 'current'}<span class="field-error">{tError(pwError.code)}</span>{/if}
		</label>
		<label class="field">
			<span class="label">{t('profile.new_password')}</span>
			<PasswordInput bind:value={next} autocomplete="new-password" invalid={pwError?.field === 'new' || pwError?.code === 'auth.password_too_short'} />
			<span class="help">{t('profile.password_hint')}</span>
		</label>
		{#if pwError && pwError.field !== 'current'}<p class="field-error" role="alert">{tError(pwError.code)}</p>{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (pwOpen = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="me-pw-form" size="md" disabled={saving || !current || next.length < 8}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.body {
		flex: 1;
		gap: 12px;
	}
	.identity {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.avatar-btn {
		position: relative;
		padding: 0;
		border: 0;
		background: none;
		border-radius: 50%;
		cursor: pointer;
	}
	.cam {
		position: absolute;
		right: -2px;
		bottom: -2px;
		display: grid;
		place-items: center;
		width: 19px;
		height: 19px;
		border-radius: 50%;
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		color: var(--icon-secondary);
	}
	.id-text {
		display: flex;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}
	.name {
		font-size: var(--text-18);
		line-height: var(--lh-18);
		font-weight: var(--weight-medium);
	}
	.card {
		border-radius: var(--radius-lg);
	}
	.menu .list-item {
		min-height: 50px;
		padding: 0 14px;
		gap: 12px;
		color: var(--text-primary);
		font-size: var(--text-14);
	}
	.menu .list-item :global(.icon:first-child) {
		color: var(--icon-primary);
	}
	.menu .list-item :global(.icon:last-child) {
		color: var(--icon-secondary);
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.data,
	.settings {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
	}
	.small-kv {
		grid-template-columns: 110px 1fr;
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.m0 {
		margin: 0;
	}
	.setting {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 36px;
	}
	.setting :global(.icon) {
		color: var(--icon-primary);
	}
	.theme-select {
		height: 30px;
		padding: 0 8px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--text-primary);
	}
	.signout {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		height: 44px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-button-lg);
		background: var(--bg-surface);
		color: var(--status-red-text);
		font-size: var(--text-14);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
		cursor: pointer;
	}
	.change-link {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		color: var(--link-text);
		font-weight: var(--weight-medium);
		text-decoration: none;
	}
</style>
