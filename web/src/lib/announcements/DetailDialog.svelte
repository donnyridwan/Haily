<!-- Admin view of one announcement: full text, attachment, who has read it, delete. -->
<script lang="ts">
	import { del, get, ApiError } from '#lib/api/client.js';
	import { Badge, Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import type { Announcement, Read } from './types.js';
	import { detailWhen } from './when.js';

	let {
		open = $bindable(false),
		item,
		ondeleted
	}: { open?: boolean; item: Announcement | null; ondeleted: () => void } = $props();

	let reads = $state<Read[] | null>(null);
	let confirming = $state(false);
	let busy = $state(false);

	$effect(() => {
		if (!open || !item) return;
		reads = null;
		confirming = false;
		get<Read[]>(`/announcements/${item.id}/reads`)
			.then((r) => (reads = r))
			.catch(() => (reads = []));
	});

	const readCount = $derived(reads?.filter((r) => r.read_at).length ?? 0);

	async function remove() {
		if (!item) return;
		busy = true;
		try {
			await del(`/announcements/${item.id}`);
			toast.show(t('announcements.deleted'), 'ok');
			open = false;
			ondeleted();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open width={520} title={item?.title ?? ''}>
	{#if item}
		<p class="meta">
			<Icon name={item.location_id ? 'building' : 'users'} size={14} />
			{item.location_name ?? t('announcements.all_employees')} · {item.author_name ?? '–'} · {detailWhen(item.created_at, session.tz)}
		</p>
		<p class="text">{item.body}</p>
		{#if item.attachment_name}
			<a class="attachment" href={`/api/v1/announcements/${item.id}/attachment`} download>
				<Icon name="file" size={16} />
				<span class="ellipsis grow">{item.attachment_name}</span>
				<Icon name="download" size={16} />
			</a>
		{/if}
		<section class="reads">
			<h3 class="label">{t('announcements.reads_title', { n: readCount, total: reads?.length ?? item.audience })}</h3>
			{#if !reads}
				<p class="hint">{t('common.loading')}</p>
			{:else if reads.length === 0}
				<p class="hint">{t('announcements.reads_none')}</p>
			{:else}
				<ul class="list">
					{#each reads as r (r.employee_id)}
						<li class="read-row">
							<span class="ellipsis grow">{r.name}</span>
							<Badge tone={r.read_at ? 'green' : 'gray'} label={r.read_at ? t('announcements.read') : t('announcements.unread')} />
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/if}
	{#snippet footer()}
		{#if confirming}
			<span class="hint confirm">{t('announcements.delete_confirm')}</span>
			<Button variant="secondary" size="md" onclick={() => (confirming = false)}>{t('common.cancel')}</Button>
			<Button variant="danger" size="md" icon="trash" disabled={busy} onclick={remove}>{t('common.delete')}</Button>
		{:else}
			<Button variant="danger" size="md" icon="trash" onclick={() => (confirming = true)}>{t('common.delete')}</Button>
			<span class="spacer"></span>
			<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.close')}</Button>
		{/if}
	{/snippet}
</Dialog>

<style>
	.meta {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--text-13);
	}
	.text {
		margin: 0;
		white-space: pre-line;
		color: var(--text-body);
	}
	.attachment {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		text-decoration: none;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.reads h3 {
		margin: 0 0 6px;
	}
	.read-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 0;
	}
	.confirm {
		flex: 1;
		align-self: center;
	}
	.spacer {
		flex: 1;
	}
</style>
