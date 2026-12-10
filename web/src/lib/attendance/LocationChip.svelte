<!-- "Lokasi: Semua" filter chip (hidden when the business has a single location). -->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Location } from './types.js';

	let { locations, value, onchange, all = true }: { locations: Location[]; value: string; onchange: (v: string) => void; all?: boolean } =
		$props();
</script>

{#if locations.length > 1}
	<label class="chip">
		<Icon name="mapPin" size={14} />
		<span>{t('common.location_filter')}</span>
		<select {value} onchange={(e) => onchange(e.currentTarget.value)}>
			{#if all}<option value="">{t('common.all')}</option>{/if}
			{#each locations as l (l.id)}<option value={String(l.id)}>{l.name}</option>{/each}
		</select>
	</label>
{/if}
