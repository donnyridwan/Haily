<!-- 08.5 Attendance rules: selfie, location check, grace period, GPS accuracy, photo retention. -->
<script lang="ts">
	import { ApiError, get, patch } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import { formatBytes } from '#lib/settings/logic.js';
	import NumberUnit from '#lib/settings/NumberUnit.svelte';
	import PurgePhotos from '#lib/settings/PurgePhotos.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import Toggle from '#lib/settings/Toggle.svelte';
	import type { BusinessSettings } from '#lib/settings/types.js';

	let rules = $state<{
		require_selfie: boolean;
		validate_location: boolean;
		grace_minutes: number;
		gps_accuracy_m: number;
		photo_retention_days: number;
	} | null>(null);
	let photos = $state<{ files: number; bytes: number } | null>(null);
	let loadError = $state<string | null>(null);
	let error = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);

	const RETENTION = [
		{ days: 30, label: 'settings.attendance.keep_30', hint: 'settings.attendance.keep_30_hint' },
		{ days: 90, label: 'settings.attendance.keep_90', hint: 'settings.attendance.keep_90_hint' },
		{ days: 0, label: 'settings.attendance.keep_never', hint: 'settings.attendance.keep_never_hint' }
	];

	function pick(b: BusinessSettings) {
		const { require_selfie, validate_location, grace_minutes, gps_accuracy_m, photo_retention_days } = b;
		return { require_selfie, validate_location, grace_minutes, gps_accuracy_m, photo_retention_days };
	}
	async function load() {
		loadError = null;
		try {
			rules = pick(await get<BusinessSettings>('/settings/business'));
			// Figma 08.5 shows how much the photos take; the backups list already reports it.
			get<{ photos: { files: number; bytes: number } }>('/settings/backups').then((r) => (photos = r.photos), () => {});
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	async function save() {
		if (!rules) return;
		saving = true;
		error = null;
		try {
			const body = { ...rules, grace_minutes: Number(rules.grace_minutes) || 0, gps_accuracy_m: Number(rules.gps_accuracy_m) || 0 };
			rules = pick(await patch<BusinessSettings>('/settings/business', body));
			await session.refresh();
			toast.show(t('common.saved'));
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.attendance')} subtitle={t('settings.attendance.subtitle')}>
	<Button size="md" icon="check" disabled={!rules || saving} onclick={save}>{t('common.save')}</Button>
</SettingsTitle>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !rules}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<section class="s-card">
		<div class="s-row">
			<span class="s-row-text">
				<span class="s-row-title">{t('settings.attendance.selfie')}</span>
				<span class="s-row-desc">{t('settings.attendance.selfie_text')}</span>
			</span>
			<Toggle bind:checked={rules.require_selfie} label={t('settings.attendance.selfie')} />
		</div>
		<div class="s-row">
			<span class="s-row-text">
				<span class="s-row-title">{t('settings.attendance.location_check')}</span>
				<span class="s-row-desc">{t('settings.attendance.location_check_text')}</span>
			</span>
			<Toggle bind:checked={rules.validate_location} label={t('settings.attendance.location_check')} />
		</div>
		<div class="s-row wrap">
			<span class="s-row-text">
				<label class="s-row-title" for="r-grace">{t('settings.attendance.grace')}</label>
				<span class="s-row-desc">{t('settings.attendance.grace_text')}</span>
				{#if error?.field === 'grace_minutes'}<span class="field-error">{tError(error.code)}</span>{/if}
			</span>
			<NumberUnit id="r-grace" bind:value={rules.grace_minutes} unit={t('settings.attendance.minutes')} min={0} max={240} width={130} invalid={error?.field === 'grace_minutes'} />
		</div>
		<div class="s-row wrap">
			<span class="s-row-text">
				<label class="s-row-title" for="r-gps">{t('settings.attendance.gps')}</label>
				<span class="s-row-desc">{t('settings.attendance.gps_text')}</span>
				{#if error?.field === 'gps_accuracy_m'}<span class="field-error">{tError(error.code)}</span>{/if}
			</span>
			<NumberUnit id="r-gps" bind:value={rules.gps_accuracy_m} unit={t('settings.attendance.meters')} min={10} max={5000} width={130} invalid={error?.field === 'gps_accuracy_m'} />
		</div>
	</section>

	<section class="s-card">
		<div class="s-card-head"><Icon name="camera" size={16} /><h2>{t('settings.attendance.photos_title')}</h2></div>
		<fieldset class="radios">
			<legend class="sr-only">{t('settings.attendance.photos_title')}</legend>
			{#each RETENTION as r (r.days)}
				<label class="radio">
					<input class="radio-dot" type="radio" name="retention" value={r.days} bind:group={rules.photo_retention_days} />
					<span class="radio-text"><span>{t(r.label)}</span><span class="s-row-desc">{t(r.hint)}</span></span>
				</label>
			{/each}
		</fieldset>
		<div class="photos-foot">
			<span class="s-row-desc photos-note">{photos ? t('settings.backup.photos_usage', { n: photos.files, size: formatBytes(photos.bytes, i18n.locale) }) : t('settings.attendance.photos_note')}</span>
			<PurgePhotos />
		</div>
	</section>
	{#if error && !['grace_minutes', 'gps_accuracy_m'].includes(error.field ?? '')}
		<p class="field-error" role="alert">{tError(error.code)}</p>
	{/if}
{/if}

<style>
	.radios {
		display: flex;
		flex-direction: column;
		gap: 10px;
		margin: 0;
		padding: 14px 16px;
		border: 0;
	}
	.radio {
		display: flex;
		align-items: center;
		gap: 10px;
		cursor: pointer;
	}
	.radio-text {
		flex: 1;
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: baseline;
		column-gap: 10px;
	}
	.photos-foot {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		margin: 0 16px;
		padding: 10px 0 14px;
		border-top: 1px solid var(--border-subtle);
	}
	.photos-note {
		flex: 1 1 240px;
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
</style>
