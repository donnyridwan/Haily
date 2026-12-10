<!-- 08.1 Business profile: name, logo, time zone, app address (read-only). -->
<script lang="ts">
	import { ApiError, del, get, patch, upload } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import LogoField from '#lib/settings/LogoField.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import { TIMEZONES, tzLabelKey } from '#lib/settings/logic.js';
	import type { BusinessSettings } from '#lib/settings/types.js';

	let biz = $state<BusinessSettings | null>(null);
	let name = $state('');
	let timezone = $state('Asia/Jakarta');
	let loadError = $state<string | null>(null);
	let error = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);
	let logoBusy = $state(false);
	let logoName = $state<string | null>(null);

	async function load() {
		loadError = null;
		try {
			biz = await get<BusinessSettings>('/settings/business');
			name = biz.name;
			timezone = biz.timezone;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		error = null;
		try {
			biz = await patch<BusinessSettings>('/settings/business', { name, timezone });
			await session.refresh();
			toast.show(t('common.saved'));
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}

	async function setLogo(file: File) {
		logoBusy = true;
		try {
			biz = await upload<BusinessSettings>('/settings/business/logo', { file });
			logoName = file.name;
			await session.refresh();
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			logoBusy = false;
		}
	}
	async function removeLogo() {
		logoBusy = true;
		try {
			biz = await del<BusinessSettings>('/settings/business/logo');
			logoName = null;
			await session.refresh();
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			logoBusy = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.business')} subtitle={t('settings.business.subtitle')}>
	<Button type="submit" form="biz-form" size="md" icon="check" disabled={!biz || saving}>{t('common.save')}</Button>
</SettingsTitle>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !biz}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<form id="biz-form" class="s-form" onsubmit={save}>
		<label class="field">
			<span class="label">{t('settings.business.name')}</span>
			<input class="input" bind:value={name} required maxlength="100" aria-invalid={error?.field === 'name'} />
			{#if error?.field === 'name'}<span class="field-error">{tError(error.code)}</span>{/if}
		</label>
		<div class="field">
			<span class="label">{t('settings.business.logo')}</span>
			<LogoField src={biz.logo_url} name={name} filename={logoName} busy={logoBusy} onfile={setLogo} onremove={removeLogo} />
		</div>
		<label class="field">
			<span class="label">{t('settings.business.timezone')}</span>
			<select class="select s-select" bind:value={timezone}>
				{#each TIMEZONES as tz (tz)}<option value={tz}>{t(tzLabelKey(tz))}</option>{/each}
			</select>
			<span class="help">{t('settings.business.timezone_help')}</span>
		</label>
		<label class="field">
			<span class="label">{t('settings.business.app_address')}</span>
			<span class="input readonly">
				<Icon name="lock" size={15} />
				<input value={location.host} readonly />
			</span>
			<span class="help">{t('settings.business.app_address_hint')}</span>
		</label>
		{#if error && error.field !== 'name'}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
	</form>
{/if}

<style>
	.readonly {
		display: flex;
		align-items: center;
		gap: 8px;
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.readonly input {
		flex: 1;
		min-width: 0;
		height: 36px;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-secondary);
		font: inherit;
	}
</style>
