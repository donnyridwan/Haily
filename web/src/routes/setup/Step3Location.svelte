<!-- 01.4 Setup 3 · location. Creates (or updates, when resuming) the first location. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiError, get, patch, post } from '#lib/api/client.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import LocationForm from '#lib/settings/LocationForm.svelte';
	import type { Location, LocationInput } from '#lib/settings/types.js';
	import { ensureOwnEmployee } from './own-employee.js';

	let { busy = $bindable(false), ondone }: { busy?: boolean; ondone: () => void } = $props();

	let value = $state<LocationInput | null>(null);
	let existing = $state<number | null>(null);
	let loadError = $state<string | null>(null);
	let error = $state<{ code: string; field?: string } | null>(null);

	async function load() {
		loadError = null;
		try {
			const rows = await get<Location[]>('/locations');
			const first = rows[0];
			existing = first?.id ?? null;
			value = first
				? { name: first.name, address: first.address, lat: first.lat, lng: first.lng, radius_m: first.radius_m }
				: { name: '', address: '', lat: null, lng: null, radius_m: 100 };
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	onMount(load);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!value) return;
		busy = true;
		error = null;
		try {
			const body = { ...value, radius_m: Number(value.radius_m) || 100 };
			let id = existing;
			if (id) await patch(`/settings/locations/${id}`, body);
			else id = (await post<{ id: number }>('/settings/locations', body)).id;
			existing = id;
			await ensureOwnEmployee(id);
			await session.refresh();
			ondone();
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			busy = false;
		}
	}
</script>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !value}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<form id="step-form" onsubmit={submit}>
		<LocationForm bind:value variant="wizard" {error} id="setup-loc" />
		{#if error && !['name', 'lat', 'lng', 'radius_m'].includes(error.field ?? '')}
			<p class="field-error" role="alert">{tError(error.code)}</p>
		{/if}
	</form>
{/if}
