<!-- Employee · my warning letters (09.32). -->
<script lang="ts">
	import { get } from '#lib/api/client.js';
	import { Empty, Icon } from '#lib/components/index.js';
	import { errorOf } from '#lib/employees/labels.js';
	import type { WarningRow } from '#lib/employees/types.js';
	import WarningCard from '#lib/employees/WarningCard.svelte';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let warnings = $state<WarningRow[] | null>(null);
	let loadError = $state<string | null>(null);

	$effect(() => {
		const id = session.user?.employee_id;
		if (!id) return;
		get<WarningRow[]>(`/employees/${id}/warnings`)
			.then((w) => ((warnings = w), (loadError = null)))
			.catch((err) => (loadError = errorOf(err).code));
	});
</script>

<PageHeader title={t('profile.warnings')} back="/me/profile" bell={false} />

<div class="phone">
	{#if loadError}
		<p class="field-error" role="alert">{tError(loadError)}</p>
	{:else if !warnings}
		<p class="hint">{t('common.loading')}</p>
	{:else if warnings.length === 0}
		<Empty icon="flag" title={t('profile.warnings_empty')} text={t('profile.warnings_empty_text')} />
	{:else}
		{#each warnings as w (w.id)}<WarningCard {w} phone />{/each}
	{/if}
	<p class="note"><Icon name="info" size={15} /><span>{t('profile.warnings_note')}</span></p>
</div>

<style>
	.phone {
		gap: 12px;
	}
	.note {
		margin: 0;
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
	}
	.note :global(.icon) {
		flex: none;
		margin-top: 1px;
		color: var(--icon-secondary);
	}
</style>
