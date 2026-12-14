<!-- Employee · assets I hold (records kept by the admin). -->
<script lang="ts">
	import { get } from '#lib/api/client.js';
	import { Badge, Empty, Icon } from '#lib/components/index.js';
	import { errorOf } from '#lib/employees/labels.js';
	import type { Asset } from '#lib/employees/types.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let rows = $state<Asset[] | null>(null);
	let loadError = $state<string | null>(null);
	$effect(() => {
		get<Asset[]>('/me/assets')
			.then((a) => (rows = a))
			.catch((err) => (loadError = errorOf(err).code));
	});
</script>

<PageHeader title={t('profile.assets')} back="/me/profile" bell={false} />

<div class="phone">
	{#if loadError}
		<p class="field-error" role="alert">{tError(loadError)}</p>
	{:else if !rows}
		<p class="hint">{t('common.loading')}</p>
	{:else if rows.length === 0}
		<Empty icon="layers" title={t('profile.assets_empty')} />
	{:else}
		<ul class="list card">
			{#each rows as a (a.id)}
				<li class="list-item">
					<Icon name="layers" size={16} />
					<span class="list-main">
						<span class="ellipsis">{a.name}</span>
						<span class="small muted ellipsis">{[a.note, t('employees.assets.col_handed') + ' ' + formatDate(a.handed_on)].filter(Boolean).join(' · ')}</span>
					</span>
					{#if a.returned_on}
						<Badge tone="gray" label={t('employees.assets.returned_on', { date: formatDate(a.returned_on) })} />
					{:else}
						<Badge tone="green" label={t('employees.assets.held')} />
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</div>
