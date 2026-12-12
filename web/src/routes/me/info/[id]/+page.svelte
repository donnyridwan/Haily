<!-- Employee · announcement detail (Figma 09.28). Opening it marks it read. -->
<script lang="ts">
	import { page } from '$app/state';
	import { get, ApiError } from '#lib/api/client.js';
	import type { Announcement } from '#lib/announcements/types.js';
	import { detailWhen } from '#lib/announcements/when.js';
	import { Avatar, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const id = $derived(Number(page.params.id));
	let item = $state<Announcement | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		item = null;
		error = null;
		get<Announcement>(`/announcements/${id}`)
			.then((a) => (item = a))
			.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
	});

	/** Its "new announcement" notification is read too. */
	$effect(() => {
		const link = `/me/info/${id}`;
		const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
		if (ids.length) notifications.read(ids);
	});
</script>

<PageHeader title={t('announcements.title')} back="/me/info" bell={false} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !item}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		<h2 class="title">{item.title}</h2>
		<p class="meta">
			<Avatar name={item.author_name ?? '?'} size={22} />
			<span>{item.author_name ?? '–'} · {detailWhen(item.created_at, session.tz)}</span>
		</p>
		<hr />
		<p class="body">{item.body}</p>
		{#if item.attachment_name}
			<a class="attachment" href={`/api/v1/announcements/${item.id}/attachment`} download>
				<Icon name="file" size={16} />
				<span class="name ellipsis">{item.attachment_name}</span>
				<Icon name="download" size={16} />
			</a>
		{/if}
	{/if}
</div>

<style>
	.title {
		margin: 0;
		font-size: 22px;
		line-height: 1.3;
		font-weight: var(--weight-medium);
	}
	.meta {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	hr {
		width: 100%;
		margin: 0;
		border: 0;
		border-top: 1px solid var(--border-subtle);
	}
	.body {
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
	.attachment :global(svg) {
		color: var(--icon-secondary);
		flex: none;
	}
	.name {
		flex: 1;
		min-width: 0;
	}
</style>
