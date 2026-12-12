<!-- 08.2 Locations (cards with map preview) and 08.3 add/edit dialog. -->
<script lang="ts">
	import { ApiError, del, get, patch, post } from '#lib/api/client.js';
	import { Button, Dialog, Empty, Icon, MapView, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import LocationForm from '#lib/settings/LocationForm.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import { zoomFor } from '#lib/settings/logic.js';
	import type { Location, LocationInput } from '#lib/settings/types.js';

	let rows = $state<Location[] | null>(null);
	let loadError = $state<string | null>(null);

	let open = $state(false);
	let editing = $state<Location | null>(null);
	let form = $state<LocationInput>({ name: '', address: '', lat: null, lng: null, radius_m: 100 });
	let formKey = $state(0);
	let error = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);
	let confirmDelete = $state(false);

	async function load() {
		loadError = null;
		try {
			rows = await get<Location[]>('/locations');
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	function openForm(loc: Location | null) {
		editing = loc;
		form = loc
			? { name: loc.name, address: loc.address, lat: loc.lat, lng: loc.lng, radius_m: loc.radius_m }
			: { name: '', address: '', lat: null, lng: null, radius_m: 100 };
		error = null;
		confirmDelete = false;
		formKey++;
		open = true;
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		error = null;
		const body = { ...form, radius_m: Number(form.radius_m) || 100 };
		try {
			if (editing) await patch(`/settings/locations/${editing.id}`, body);
			else await post('/settings/locations', body);
			open = false;
			toast.show(t('common.saved'));
			await Promise.all([load(), session.refresh()]);
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!editing) return;
		saving = true;
		try {
			await del(`/settings/locations/${editing.id}`);
			open = false;
			await Promise.all([load(), session.refresh()]);
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
			confirmDelete = false;
		} finally {
			saving = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.locations')} subtitle={t('settings.locations.subtitle')}>
	<Button size="md" icon="plus" onclick={() => openForm(null)}>{t('settings.locations.add')}</Button>
</SettingsTitle>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !rows}
	<p class="hint">{t('common.loading')}</p>
{:else if rows.length === 0}
	<div class="card">
		<Empty icon="mapPin" title={t('settings.locations.empty_title')} text={t('settings.locations.empty_text')}>
			<Button size="md" icon="plus" onclick={() => openForm(null)}>{t('settings.locations.add')}</Button>
		</Empty>
	</div>
{:else}
	<div class="grid">
		{#each rows as loc (loc.id)}
			<article class="loc">
				{#if loc.lat !== null && loc.lng !== null}
					<MapView lat={loc.lat} lng={loc.lng} radius={loc.radius_m} height={170} zoom={zoomFor(loc.radius_m, loc.lat, 170)} />
				{:else}
					<div class="no-map"><Icon name="mapPinOff" size={18} /><span class="hint">{t('settings.location.no_point')}</span></div>
				{/if}
				<div class="info">
					<div class="top">
						<h3 class="ellipsis">{loc.name}</h3>
						<Button variant="secondary" icon="edit" onclick={() => openForm(loc)}>{t('common.edit')}</Button>
					</div>
					{#if loc.address}<p class="addr">{loc.address}</p>{/if}
					<div class="meta">
						<span><Icon name="circleDash" size={14} />{t('settings.locations.radius', { n: loc.radius_m })}</span>
						<span><Icon name="users" size={14} />{t('settings.locations.employees', { n: loc.employee_count })}</span>
					</div>
				</div>
			</article>
		{/each}
	</div>
	<p class="s-note"><Icon name="info" size={15} /><span>{t('settings.locations.note')}</span></p>
{/if}

<Dialog bind:open title={editing ? t('settings.locations.edit_title') : t('settings.locations.add')} width={560}>
	{#key formKey}
		<form id="loc-form" onsubmit={save}>
			<LocationForm bind:value={form} {error} id="loc-dialog" />
		</form>
	{/key}
	{#if error && !['name', 'lat', 'lng', 'radius_m'].includes(error.field ?? '')}
		<p class="field-error" role="alert">{tError(error.code)}</p>
	{/if}
	{#snippet footer()}
		{#if editing}
			{#if confirmDelete}
				<span class="confirm hint">{t('settings.locations.delete_confirm', { name: editing.name })}</span>
				<Button variant="danger" size="md" disabled={saving} onclick={remove}>{t('common.delete')}</Button>
			{:else}
				<Button variant="ghost" size="md" icon="trash" onclick={() => (confirmDelete = true)}>{t('settings.locations.delete')}</Button>
			{/if}
			<span class="spacer"></span>
		{/if}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="loc-form" size="md" icon="check" disabled={saving}>{t('settings.location.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
		gap: 16px;
		max-width: 820px;
	}
	.loc {
		display: flex;
		flex-direction: column;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		overflow: hidden;
		background: var(--bg-surface);
	}
	.loc :global(.map) {
		border: 0;
		border-radius: 0;
		border-bottom: 1px solid var(--border-default);
	}
	.no-map {
		height: 170px;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		background: var(--bg-subtle);
		border-bottom: 1px solid var(--border-default);
		color: var(--icon-secondary);
	}
	.info {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px 16px;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	h3 {
		flex: 1;
		margin: 0;
		font-size: 16px;
		line-height: 20px;
		font-weight: var(--weight-medium);
	}
	.addr {
		margin: 0;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-secondary);
	}
	.meta {
		display: flex;
		flex-wrap: wrap;
		gap: 14px;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-body);
	}
	.meta span {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}
	.meta :global(svg) {
		color: var(--icon-secondary);
	}
	.confirm {
		align-self: center;
	}
</style>
