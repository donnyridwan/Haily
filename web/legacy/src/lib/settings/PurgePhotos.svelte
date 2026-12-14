<!-- "Delete clock-in photos now" with a confirmation (POST /settings/photos/purge). -->
<script lang="ts">
	import { ApiError, post } from '#lib/api/client.js';
	import { Button, Dialog, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';

	let open = $state(false);
	let busy = $state(false);

	async function purge() {
		busy = true;
		try {
			const r = await post<{ deleted: number }>('/settings/photos/purge');
			open = false;
			toast.show(t('settings.purge.done', { n: r.deleted }));
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<span class="purge"><Button variant="danger" size="md" icon="trash" onclick={() => (open = true)}>{t('settings.purge.button')}</Button></span>

<Dialog bind:open title={t('settings.purge.title')} width={440}>
	<p class="text">{t('settings.purge.text')}</p>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button variant="danger" size="md" icon="trash" disabled={busy} onclick={purge}>{t('settings.purge.confirm')}</Button>
	{/snippet}
</Dialog>

<style>
	.purge {
		display: contents;
	}
	.text {
		margin: 0;
		color: var(--text-body);
	}
</style>
