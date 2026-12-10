<!-- Quick employee search from the sidebar (⌘K / Ctrl+K). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { get, qs } from '#lib/api/client.js';
	import { Avatar, Dialog, Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	type Row = { id: number; name: string; position: string; location_name: string; has_photo: boolean };
	let { open = $bindable(false) }: { open?: boolean } = $props();
	let q = $state('');
	let rows = $state<Row[]>([]);
	let timer: ReturnType<typeof setTimeout>;

	$effect(() => {
		const term = q;
		if (!open) return;
		clearTimeout(timer);
		timer = setTimeout(async () => {
			const r = await get<Row[]>(`/employees${qs({ q: term, status: 'active' })}`).catch(() => []);
			rows = r.slice(0, 8);
		}, 150);
	});

	function pick(id: number) {
		open = false;
		q = '';
		goto(`/employees/${id}`);
	}
</script>

<svelte:window
	onkeydown={(e) => {
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			open = true;
		}
	}}
/>

<Dialog bind:open title={t('sidebar.search_placeholder')} width={480}>
	<div class="search-box">
		<Icon name="search" size={15} />
		<!-- svelte-ignore a11y_autofocus -->
		<input autofocus bind:value={q} placeholder={t('sidebar.search_placeholder')} aria-label={t('sidebar.search_placeholder')}
			onkeydown={(e) => e.key === 'Enter' && rows[0] && pick(rows[0].id)} />
	</div>
	<ul class="list results">
		{#each rows as r (r.id)}
			<li>
				<button type="button" class="list-item" onclick={() => pick(r.id)}>
					<Avatar name={r.name} src={r.has_photo ? `/api/v1/employees/${r.id}/photo` : null} size={28} />
					<span class="list-main"><span>{r.name}</span><span class="hint">{[r.position, r.location_name].filter(Boolean).join(' · ')}</span></span>
				</button>
			</li>
		{:else}
			<li class="hint empty">{t('common.no_results')}</li>
		{/each}
	</ul>
</Dialog>

<style>
	.results {
		margin-top: 12px;
	}
	.results button {
		width: 100%;
		border: 0;
		background: none;
		font: inherit;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}
	.results button:hover {
		background: var(--bg-subtle);
	}
	.empty {
		padding: 16px;
		text-align: center;
	}
</style>
