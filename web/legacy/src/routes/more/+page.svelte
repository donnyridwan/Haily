<!-- 10.6 More (admin, phone): account, payroll / announcements / settings, view switch, language, theme, sign out. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { get, patch } from '#lib/api/client.js';
	import { Avatar, Icon, SegmentedControl, type IconName } from '#lib/components/index.js';
	import { formatMonth } from '#lib/format.js';
	import { i18n, t, type Locale } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import { theme, type ThemePreference } from '#lib/theme/theme.svelte.js';

	let payrollMeta = $state('');
	let announcementsMeta = $state('');

	const user = $derived(session.user);

	onMount(() => {
		get<{ rows: { year: number; month: number; status: string }[] }>('/payroll/periods')
			.then(({ rows }) => {
				const p = rows[0];
				if (p) payrollMeta = t('more.payroll_meta', { month: formatMonth(p.year, p.month), status: t(`status.${p.status}`) });
			})
			.catch(() => {});
		get<{ rows: unknown[] }>('/announcements')
			.then(({ rows }) => (announcementsMeta = t('more.announcements_meta', { n: rows.length })))
			.catch(() => {});
	});

	const items: { href: string; icon: IconName; label: string; meta: () => string }[] = [
		{ href: '/payroll', icon: 'wallet', label: 'nav.payroll', meta: () => payrollMeta },
		{ href: '/announcements', icon: 'megaphone', label: 'nav.announcements', meta: () => announcementsMeta },
		{ href: '/settings', icon: 'settings', label: 'nav.settings', meta: () => '' }
	];

	function switchMode(mode: 'business' | 'personal') {
		session.setMode(mode);
		goto(mode === 'business' ? '/' : '/me');
	}
	async function setLocale(locale: Locale) {
		i18n.set(locale);
		await patch('/account', { locale }).catch(() => {});
	}
	async function setTheme(pref: ThemePreference) {
		theme.set(pref);
		await patch('/account', { theme: pref }).catch(() => {});
	}
	async function logout() {
		notifications.stop();
		await session.logout();
		goto('/login');
	}
</script>

<PageHeader title={t('more.title')} bell={false} />

{#if user}
	<div class="content more">
		<div class="account">
			<Avatar name={user.name} size={40} />
			<span class="list-main">
				<span class="medium ellipsis">{user.name}</span>
				<span class="small muted ellipsis">{t('more.role_line', { business: session.info?.business.name ?? '' })}</span>
			</span>
		</div>

		<ul class="list card">
			{#each items as item (item.href)}
				<li>
					<a class="list-item row52" href={item.href}>
						<Icon name={item.icon} size={16} />
						<span class="list-main">{t(item.label)}</span>
						{#if item.meta()}<span class="meta">{item.meta()}</span>{/if}
						<Icon name="chevronRight" size={16} />
					</a>
				</li>
			{/each}
		</ul>

		{#if user.is_admin && user.employee_id}
			<div class="section">
				<span class="section-label">{t('more.view')}</span>
				<div class="wide-seg">
					<SegmentedControl
						label={t('more.view')}
						options={[
							{ value: 'business', label: t('sidebar.manage_business') },
							{ value: 'personal', label: t('sidebar.my_account') }
						]}
						value={session.mode}
						onchange={(v: string) => switchMode(v as 'business' | 'personal')}
					/>
				</div>
				<span class="help">{t('more.mine_help')}</span>
			</div>
		{/if}

		<ul class="list card">
			<li class="list-item row52">
				<Icon name="globe" size={16} />
				<span class="list-main">{t('language.label')}</span>
				<SegmentedControl
					label={t('language.label')}
					options={[
						{ value: 'id', label: 'ID' },
						{ value: 'en', label: 'EN' }
					]}
					value={i18n.locale}
					onchange={(v: string) => setLocale(v as Locale)}
				/>
			</li>
			<li class="list-item row52">
				<Icon name={theme.resolved === 'dark' ? 'moon' : 'sun'} size={16} />
				<label class="list-main" for="more-theme">{t('theme.label')}</label>
				<select id="more-theme" class="select theme" value={theme.preference} onchange={(e) => setTheme(e.currentTarget.value as ThemePreference)}>
					<option value="light">{t('theme.light')}</option>
					<option value="dark">{t('theme.dark')}</option>
					<option value="system">{t('theme.system')}</option>
				</select>
			</li>
		</ul>

		<span class="spacer"></span>
		<button type="button" class="signout" onclick={logout}><Icon name="logout" size={16} />{t('more.sign_out')}</button>
	</div>
{/if}

<style>
	.more {
		flex: 1;
		gap: 12px;
		max-width: 560px;
		width: 100%;
	}
	.account {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
	}
	.row52 {
		min-height: 52px;
		padding: 0 14px;
		cursor: default;
	}
	a.row52 {
		cursor: pointer;
	}
	.list-item :global(svg) {
		flex: none;
		color: var(--icon-secondary);
	}
	.meta {
		font-size: var(--text-13);
		color: var(--text-secondary);
		white-space: nowrap;
	}
	.section {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.section-label {
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
	}
	.wide-seg :global(.segmented) {
		display: flex;
		width: 100%;
	}
	.wide-seg :global(.segmented button) {
		flex: 1;
		justify-content: center;
		height: 34px;
	}
	.theme {
		width: auto;
		min-height: 32px;
		padding-left: 10px;
	}
	.signout {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		width: 100%;
		height: 44px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--status-red-text);
		font: inherit;
		cursor: pointer;
	}
	.signout :global(svg) {
		color: var(--status-red-text);
	}
</style>
