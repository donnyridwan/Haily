<!-- Employee · my documents (09.31). Tapping a row downloads the file. -->
<script lang="ts">
	import { get } from '#lib/api/client.js';
	import { Empty, Icon } from '#lib/components/index.js';
	import { docTypeLabel, errorOf, today, tsDate } from '#lib/employees/labels.js';
	import { contractState, latestContractEnd } from '#lib/employees/logic.js';
	import type { DocumentRow } from '#lib/employees/types.js';
	import { formatDate, formatRange } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let docs = $state<DocumentRow[] | null>(null);
	let loadError = $state<string | null>(null);

	$effect(() => {
		const id = session.user?.employee_id;
		if (!id) return;
		get<DocumentRow[]>(`/employees/${id}/documents`)
			.then((d) => ((docs = d), (loadError = null)))
			.catch((err) => (loadError = errorOf(err).code));
	});

	const contractEnd = $derived(docs ? latestContractEnd(docs) : null);
	const contract = $derived(contractState(contractEnd, today()));

	function meta(d: DocumentRow): string {
		const type = docTypeLabel(d.doc_type);
		if (d.contract_start && d.contract_end) return t('profile.docs_meta_range', { type, range: formatRange(d.contract_start, d.contract_end) });
		return t('profile.docs_meta_uploaded', { type, date: formatDate(tsDate(d.created_at)) });
	}
</script>

<PageHeader title={t('profile.my_documents')} back="/me/profile" bell={false} />

<div class="phone">
	{#if contract && (contract.soon || contract.ended)}
		<p class="note" data-tone="yellow">
			<Icon name="triangle" size={15} />
			<span>{t(contract.ended ? 'profile.docs_contract_ended' : 'profile.docs_contract_notice', { date: formatDate(contractEnd) })}</span>
		</p>
	{/if}
	{#if loadError}
		<p class="field-error" role="alert">{tError(loadError)}</p>
	{:else if !docs}
		<p class="hint">{t('common.loading')}</p>
	{:else if docs.length === 0}
		<Empty icon="folder" title={t('profile.docs_empty')} text={t('profile.docs_empty_text')} />
	{:else}
		<ul class="list card">
			{#each docs as d (d.id)}
				{@const image = d.mime.startsWith('image/')}
				<li>
					<a class="list-item" href="/api/v1/documents/{d.id}/file" download>
						<span class="tile" class:pdf={!image}><Icon name={image ? 'image' : 'file'} size={16} /></span>
						<span class="list-main">
							<span class="ellipsis">{d.title || d.file_name}</span>
							<span class="small muted ellipsis">{meta(d)}</span>
						</span>
						<Icon name="download" size={16} label={t('common.download')} />
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.phone {
		gap: 12px;
	}
	.note {
		margin: 0;
	}
	.note :global(.icon) {
		flex: none;
		margin-top: 1px;
	}
	.card {
		border-radius: var(--radius-lg);
	}
	.list-item {
		min-height: 60px;
		padding: 0 14px;
		color: var(--text-primary);
	}
	.list-item > :global(.icon) {
		flex: none;
		color: var(--icon-secondary);
	}
	.tile {
		display: grid;
		place-items: center;
		flex: none;
		width: 32px;
		height: 32px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.tile.pdf {
		color: var(--status-red-text);
	}
</style>
