<!-- Employee · announcements (Figma 09.27). Unread items have a dot, a tint and a hidden "Unread" label. -->
<script lang="ts">
	import { get, ApiError } from '#lib/api/client.js';
	import type { Announcement } from '#lib/announcements/types.js';
	import { Empty, Icon } from '#lib/components/index.js';
	import { formatAge } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let rows = $state<Announcement[] | null>(null);
	let error = $state<string | null>(null);

	get<{ rows: Announcement[] }>('/announcements')
		.then((r) => (rows = r.rows))
		.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
</script>

<PageHeader title={t('announcements.title')} back="/me" bell={false} />

<div class="phone">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !rows}
		<p class="hint">{t('common.loading')}</p>
	{:else if rows.length === 0}
		<Empty icon="megaphone" title={t('announcements.empty_title')} text={t('announcements.empty_employee')} />
	{:else}
		<ul class="list card">
			{#each rows as a (a.id)}
				<li class:unread={!a.read}>
					<a class="item" href={`/me/info/${a.id}`}>
						<span class="top">
							{#if !a.read}<span class="dot" aria-hidden="true"></span><span class="sr-only">{t('announcements.unread')}</span>{/if}
							<span class="title ellipsis">{a.title}</span>
							<span class="time">{formatAge(a.created_at, session.tz)}</span>
						</span>
						<span class="preview">{a.body}</span>
						<span class="aud">
							<Icon name={a.location_id ? 'building' : 'users'} size={12} />
							{a.location_name ?? t('announcements.all_employees')}
							{#if a.attachment_name}<Icon name="paperclip" size={12} />{/if}
						</span>
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.list {
		overflow: hidden;
		border-radius: var(--radius-lg);
	}
	li.unread {
		background: var(--bg-subtle);
	}
	.item {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
		color: inherit;
		text-decoration: none;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.dot {
		width: 7px;
		height: 7px;
		flex: none;
		border-radius: 4px;
		background: var(--chart-line);
	}
	.title {
		flex: 1;
		min-width: 0;
	}
	.unread .title {
		font-weight: var(--weight-medium);
	}
	.time {
		font-size: var(--text-12);
		color: var(--text-secondary);
		flex: none;
	}
	.preview {
		font-size: var(--text-13);
		line-height: 18px;
		color: var(--text-body);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.aud {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
