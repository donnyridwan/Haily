<!--
  Clock-in location: name, address, point (typed, pasted from a maps link, or
  the device's current position), radius, and a map preview of the radius.
  Used by setup step 3 (variant "wizard", slider) and the settings dialog.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button, Icon, MapView } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { parseCoords, roundCoord } from './logic.js';
	import NumberUnit from './NumberUnit.svelte';
	import type { LocationInput } from './types.js';

	let {
		value = $bindable(),
		variant = 'dialog',
		error = null,
		id = 'loc'
	}: {
		value: LocationInput;
		variant?: 'wizard' | 'dialog';
		/** Server error: `{ code, field }`. */
		error?: { code: string; field?: string } | null;
		id?: string;
	} = $props();

	let latText = $state(untrack(() => (value.lat ?? '').toString()));
	let lngText = $state(untrack(() => (value.lng ?? '').toString()));
	let link = $state('');
	let locating = $state(false);
	let geoError = $state<string | null>(null);

	const hasPoint = $derived(value.lat !== null && value.lng !== null);
	const mapHeight = $derived(variant === 'wizard' ? 190 : 220);
	/** Largest zoom at which the radius circle still fits the map. */
	const zoom = $derived.by(() => {
		const lat = value.lat ?? 0;
		for (let z = 18; z > 10; z--) {
			const mpp = (156543.03 * Math.cos((lat * Math.PI) / 180)) / 2 ** z;
			if (value.radius_m / mpp <= mapHeight * 0.38) return z;
		}
		return 10;
	});
	const fieldError = (f: string) => (error?.field === f ? tError(error.code) : null);

	function setPoint(lat: number, lng: number) {
		value.lat = roundCoord(lat);
		value.lng = roundCoord(lng);
		latText = String(value.lat);
		lngText = String(value.lng);
	}
	function typed(which: 'lat' | 'lng', text: string) {
		const n = Number(text.replace(',', '.'));
		value[which] = text.trim() === '' || !Number.isFinite(n) ? null : n;
	}
	function pasteIntoLat(e: ClipboardEvent) {
		const p = parseCoords(e.clipboardData?.getData('text') ?? '');
		if (p) {
			e.preventDefault();
			setPoint(p.lat, p.lng);
		}
	}
	const linkPoint = $derived(link.trim() ? parseCoords(link) : null);
	$effect(() => {
		if (linkPoint) untrack(() => setPoint(linkPoint.lat, linkPoint.lng));
	});

	function useCurrent() {
		geoError = null;
		if (!('geolocation' in navigator)) {
			geoError = 'location_unavailable';
			return;
		}
		locating = true;
		navigator.geolocation.getCurrentPosition(
			(pos) => {
				locating = false;
				setPoint(pos.coords.latitude, pos.coords.longitude);
			},
			(err) => {
				locating = false;
				geoError = err.code === err.PERMISSION_DENIED ? 'location_denied' : 'location_unavailable';
			},
			{ enableHighAccuracy: true, timeout: 15000, maximumAge: 0 }
		);
	}
</script>

<div class="loc-form">
	<div class="grid-2">
		<label class="field">
			<span class="label">{t('settings.location.name')}</span>
			<input class="input" bind:value={value.name} required maxlength="80" aria-invalid={!!fieldError('name')} />
			{#if fieldError('name')}<span class="field-error">{fieldError('name')}</span>{/if}
		</label>
		<label class="field">
			<span class="label">{t('settings.location.address')}</span>
			<input class="input" bind:value={value.address} maxlength="300" autocomplete="street-address" />
		</label>
	</div>

	{#if hasPoint}
		<MapView lat={value.lat!} lng={value.lng!} radius={value.radius_m} height={mapHeight} {zoom} />
	{:else}
		<div class="map-empty" style:height="{mapHeight}px">
			<Icon name="mapPin" size={20} />
			<span class="hint">{t('settings.location.no_point')}</span>
		</div>
	{/if}

	<div class="point">
		<label class="field">
			<span class="label">{t('settings.location.lat')}</span>
			<input
				class="input mono"
				inputmode="decimal"
				placeholder="-6.2383"
				bind:value={latText}
				oninput={() => typed('lat', latText)}
				onpaste={pasteIntoLat}
				aria-invalid={!!fieldError('lat')}
			/>
		</label>
		<label class="field">
			<span class="label">{t('settings.location.lng')}</span>
			<input
				class="input mono"
				inputmode="decimal"
				placeholder="106.9756"
				bind:value={lngText}
				oninput={() => typed('lng', lngText)}
				aria-invalid={!!fieldError('lng')}
			/>
		</label>
		<Button variant="secondary" size="md" icon="mapPin" disabled={locating} onclick={useCurrent}>
			{locating ? t('settings.location.locating') : t('settings.location.use_current')}
		</Button>
	</div>
	{#if geoError}<span class="field-error" role="alert">{tError(geoError)}</span>{/if}
	{#if fieldError('lat') || fieldError('lng')}<span class="field-error">{fieldError('lat') ?? fieldError('lng')}</span>{/if}

	<label class="field">
		<span class="label">{t('settings.location.paste_link')}</span>
		<span class="input with-icon">
			<Icon name="link" size={15} />
			<input bind:value={link} placeholder="https://maps.google.com/…" inputmode="url" />
		</span>
		{#if link.trim() && !linkPoint}
			<span class="field-error">{t('settings.location.link_not_found')}</span>
		{:else}
			<span class="help">{t('settings.location.paste_link_hint')}</span>
		{/if}
	</label>

	{#if variant === 'wizard'}
		<div class="field">
			<div class="radius-head">
				<label class="label" for="{id}-radius">{t('settings.location.radius')}</label>
				<span class="mono radius-value">{value.radius_m} m</span>
			</div>
			<input id="{id}-radius" class="slider" type="range" min="10" max="500" step="10" bind:value={value.radius_m} />
			<span class="help">{t('settings.location.radius_hint')}</span>
		</div>
	{:else}
		<div class="field">
			<label class="label" for="{id}-radius">{t('settings.location.radius')}</label>
			<NumberUnit id="{id}-radius" bind:value={value.radius_m} unit={t('settings.location.meters')} min={10} max={10000} width={240} invalid={!!fieldError('radius_m')} />
			{#if fieldError('radius_m')}<span class="field-error">{fieldError('radius_m')}</span>{:else}<span class="help">{t('settings.location.radius_hint')}</span>{/if}
		</div>
	{/if}
</div>

<style>
	.loc-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.map-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		background-color: var(--bg-subtle);
		background-image: radial-gradient(var(--border-default) 1px, transparent 1px);
		background-size: 16px 16px;
		color: var(--icon-secondary);
	}
	.point {
		display: grid;
		grid-template-columns: 1fr 1fr auto;
		align-items: end;
		gap: 12px;
	}
	.point :global(.btn) {
		height: 38px;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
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
		height: 36px;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
	}
	.radius-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.radius-value {
		color: var(--text-primary);
	}
	.slider {
		width: 100%;
		accent-color: var(--icon-primary);
	}
	@media (max-width: 760px) {
		.point {
			grid-template-columns: 1fr 1fr;
		}
		.point :global(.btn) {
			grid-column: 1 / -1;
		}
	}
</style>
