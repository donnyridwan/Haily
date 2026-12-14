<!-- 11.15 Employee reads a policy and confirms the current version. -->
<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, get, post } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { formatDate, isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import type { MyPolicy } from '#lib/policies/types.js';
	import { session } from '#lib/session.svelte.js';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const id = $derived(Number(page.params.id));
	let item = $state<MyPolicy | null>(null);
	let error = $state<string | null>(null);
	let busy = $state(false);

	$effect(() => {
		get<MyPolicy>(`/policies/${id}?mine=1`)
			.then((p) => (item = p))
			.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
	});
	$effect(() => {
		const link = `/me/policies/${id}`;
		const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
		if (ids.length) notifications.read(ids);
	});

	async function confirm() {
		busy = true;
		try {
			await post(`/policies/${id}/ack`, {});
			if (item) item.acked = true;
			toast.show(t('policies.confirmed_toast'));
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={t('policies.my_title')} back="/me/policies" bell={false} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !item}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		<h2 class="title">{item.title}</h2>
		<p class="small muted">{t('policies.updated', { date: formatDate(isoDate(new Date(item.updated_at), session.tz)), v: item.version })}</p>
		<hr />
		<p class="text">{item.body}</p>
		{#if item.attachment_name}
			<a class="attachment" href={`/api/v1/policies/${item.id}/attachment`} download>
				<Icon name="file" size={16} />
				<span class="name ellipsis">{item.attachment_name}</span>
				<Icon name="download" size={16} />
			</a>
		{/if}
		<span class="spacer"></span>
		{#if item.acked}
			<p class="done small"><Icon name="circleCheck" size={15} />{t('policies.confirmed')}</p>
		{:else}
			<p class="small muted">{t('policies.confirm_hint')}</p>
			<Button size="lg" full onclick={confirm} disabled={busy}>{t('policies.confirm')}</Button>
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
	hr {
		width: 100%;
		margin: 0;
		border: 0;
		border-top: 1px solid var(--border-subtle);
	}
	.text {
		margin: 0;
		white-space: pre-wrap;
		color: var(--text-body);
	}
	.attachment {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		color: var(--text-primary);
		text-decoration: none;
	}
	.name {
		flex: 1;
	}
	.done {
		display: flex;
		align-items: center;
		gap: 6px;
		justify-content: center;
		color: var(--status-green-text);
	}
</style>
