<!-- 08.4 Work hours per weekday (reference for lateness when there is no shift). -->
<script lang="ts">
	import { ApiError, get, put } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import WorkHoursTable from '#lib/settings/WorkHoursTable.svelte';
	import type { WorkDay } from '#lib/settings/types.js';

	let days = $state<WorkDay[] | null>(null);
	let loadError = $state<string | null>(null);
	let error = $state<string | null>(null);
	let saving = $state(false);

	async function load() {
		loadError = null;
		try {
			days = await get<WorkDay[]>('/work-hours');
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	async function save() {
		if (!days) return;
		saving = true;
		error = null;
		try {
			days = await put<WorkDay[]>('/settings/work-hours', days);
			await session.refresh();
			toast.show(t('common.saved'));
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			saving = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.hours')} subtitle={t('settings.hours.subtitle')}>
	<Button size="md" icon="check" disabled={!days || saving} onclick={save}>{t('common.save')}</Button>
</SettingsTitle>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !days}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<WorkHoursTable bind:days />
	{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
	<p class="s-note note-620"><Icon name="info" size={15} /><span>{t('settings.hours.note')}</span></p>
{/if}

<style>
	.note-620 {
		max-width: 620px;
	}
</style>
