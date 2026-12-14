<!-- Employee · company policies; unconfirmed versions first. -->
<script lang="ts">
	import { ApiError, get } from '#lib/api/client.js';
	import { Badge, Empty, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import type { MyPolicy } from '#lib/policies/types.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let rows = $state<MyPolicy[] | null>(null);
	let error = $state<string | null>(null);
	$effect(() => {
		get<MyPolicy[]>('/policies?mine=1')
			.then((p) => (rows = [...p].sort((a, b) => Number(a.acked) - Number(b.acked))))
			.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
	});
</script>

<PageHeader title={t('policies.my_title')} back="/me/profile" bell={false} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !rows}
		<p class="hint">{t('common.loading')}</p>
	{:else if rows.length === 0}
		<Empty icon="file" title={t('policies.my_empty')} />
	{:else}
		<ul class="list card">
			{#each rows as p (p.id)}
				<li>
					<a class="list-item" href="/me/policies/{p.id}">
						<Icon name="file" size={16} />
						<span class="list-main">
							<span class="ellipsis">{p.title}</span>
							<span class="small muted ellipsis">{p.body}</span>
						</span>
						{#if p.acked}<Badge tone="gray" label={t('policies.confirmed')} />{:else}<Badge tone="blue" label={t('policies.new')} />{/if}
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</div>
