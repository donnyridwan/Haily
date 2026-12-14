<!--
  Small OpenStreetMap view without a map library: a 3x3 block of tiles around
  the center, a radius circle for the work location and pins for points.
-->
<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';

	type Pin = { lat: number; lng: number; tone?: 'blue' | 'green' | 'red' | 'yellow' };
	let {
		lat,
		lng,
		radius,
		pins = [],
		height = 180,
		zoom = 17
	}: { lat: number; lng: number; radius?: number; pins?: Pin[]; height?: number; zoom?: number } = $props();

	let width = $state(320);
	const n = $derived(2 ** zoom);
	const tx = (lo: number) => ((lo + 180) / 360) * n;
	const ty = (la: number) => {
		const r = (la * Math.PI) / 180;
		return ((1 - Math.log(Math.tan(r) + 1 / Math.cos(r)) / Math.PI) / 2) * n;
	};
	const cx = $derived(tx(lng));
	const cy = $derived(ty(lat));
	const tiles = $derived.by(() => {
		const out: { x: number; y: number; left: number; top: number }[] = [];
		const span = Math.ceil(width / 512) + 1;
		for (let dx = -span; dx <= span; dx++)
			for (let dy = -1; dy <= 1; dy++) {
				const x = Math.floor(cx) + dx;
				const y = Math.floor(cy) + dy;
				out.push({ x, y, left: (x - cx) * 256 + width / 2, top: (y - cy) * 256 + height / 2 });
			}
		return out;
	});
	const metersPerPx = $derived((156543.03 * Math.cos((lat * Math.PI) / 180)) / n);
	const place = (p: { lat: number; lng: number }) => ({
		left: (tx(p.lng) - cx) * 256 + width / 2,
		top: (ty(p.lat) - cy) * 256 + height / 2
	});
</script>

<div class="map" bind:clientWidth={width} style:height="{height}px" role="img" aria-label={t('map.label')}>
	{#each tiles as tile (`${tile.x}/${tile.y}`)}
		<img
			class="map-tile"
			alt=""
			src="https://tile.openstreetmap.org/{zoom}/{tile.x}/{tile.y}.png"
			style:left="{tile.left}px"
			style:top="{tile.top}px"
			loading="lazy"
			referrerpolicy="strict-origin-when-cross-origin"
		/>
	{/each}
	{#if radius}
		{@const r = radius / metersPerPx}
		<span class="radius" style:left="{width / 2 - r}px" style:top="{height / 2 - r}px" style:width="{r * 2}px" style:height="{r * 2}px"></span>
		<span class="center"><Icon name="mapPin" size={16} /></span>
	{/if}
	{#each pins as pin, i (i)}
		{@const pos = place(pin)}
		<span class="pin" data-tone={pin.tone ?? 'blue'} style:left="{pos.left}px" style:top="{pos.top}px"></span>
	{/each}
	<span class="credit">© OpenStreetMap</span>
</div>

<style>
	.map {
		position: relative;
		overflow: hidden;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		border: 1px solid var(--border-default);
	}
	.map-tile {
		position: absolute;
		width: 256px;
		height: 256px;
		user-select: none;
		pointer-events: none;
	}
	.radius {
		position: absolute;
		border-radius: 50%;
		border: 1.5px dashed var(--accent-brand);
		background: color-mix(in srgb, var(--accent-brand) 8%, transparent);
	}
	/* Work location: brand pin in the middle of the radius (Figma "Peta"). */
	.center {
		position: absolute;
		left: 50%;
		top: 50%;
		display: grid;
		margin: -8px 0 0 -8px;
		color: var(--accent-brand);
	}
	.pin {
		position: absolute;
		width: 14px;
		height: 14px;
		margin: -7px 0 0 -7px;
		border-radius: 50%;
		border: 2px solid var(--bg-surface);
		background: var(--accent-blue);
		box-shadow: var(--shadow-xs);
	}
	.pin[data-tone='green'] {
		background: var(--accent-green);
	}
	.pin[data-tone='red'] {
		background: var(--accent-red);
	}
	.pin[data-tone='yellow'] {
		background: var(--accent-yellow);
	}
	.credit {
		position: absolute;
		right: 4px;
		bottom: 2px;
		font-size: var(--text-11);
		color: var(--text-secondary);
		background: var(--bg-surface);
		padding: 0 4px;
		border-radius: var(--radius-sm);
	}
</style>
