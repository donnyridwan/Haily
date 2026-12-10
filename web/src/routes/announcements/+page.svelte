<!-- Announcements · list (Figma 07.1), write panel (07.2), empty state (07.3). -->
<script lang="ts">
	import { get, ApiError } from '#lib/api/client.js';
	import DetailDialog from '#lib/announcements/DetailDialog.svelte';
	import type { Announcement } from '#lib/announcements/types.js';
	import { firstName, listWhen } from '#lib/announcements/when.js';
	import WritePanel from '#lib/announcements/WritePanel.svelte';
	import { Button, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	type Location = { id: number; name: string; employee_count: number };

	let rows = $state<Announcement[] | null>(null);
	let error = $state<string | null>(null);
	let locations = $state<Location[]>([]);
	let writeOpen = $state(false);
	let detailOpen = $state(false);
	let selected = $state<Announcement | null>(null);

	async function load() {
		error = null;
		try {
			rows = (await get<{ rows: Announcement[] }>('/announcements')).rows;
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	load();
	get<Location[]>('/locations')
		.then((l) => (locations = l))
		.catch(() => {});

	function openDetail(a: Announcement) {
		selected = a;
		detailOpen = true;
	}
</script>

<PageHeader title={t('announcements.title')} count={rows?.length || undefined} />

<div class="toolbar">
	<span class="body">{t('announcements.lead')}</span>
	<span class="spacer"></span>
	<Button size="md" icon="edit" onclick={() => (writeOpen = true)}>{t('announcements.write')}</Button>
</div>

{#if error}
	<div class="content"><p class="note" data-tone="red">{error}</p></div>
{:else if !rows}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else if rows.length === 0}
	<div class="empty">
		<span class="tile"><Icon name="megaphone" size={24} /></span>
		<p class="title">{t('announcements.empty_title')}</p>
		<p class="text">{t('announcements.empty_text')}</p>
		<Button size="md" icon="edit" onclick={() => (writeOpen = true)}>{t('announcements.write')}</Button>
	</div>
{:else}
	<table class="table ann">
		<thead>
			<tr>
				<th>{t('announcements.col_title')}</th>
				<th class="aud">{t('announcements.col_audience')}</th>
				<th class="reads">{t('announcements.col_read')}</th>
				<th class="when">{t('announcements.col_published')}</th>
				<th class="act"><span class="sr-only">{t('announcements.more')}</span></th>
			</tr>
		</thead>
		<tbody>
			{#each rows as a (a.id)}
				<tr class="clickable" onclick={() => openDetail(a)}>
					<td class="main">
						<span class="t ellipsis">{a.title}</span>
						<span class="preview ellipsis">{a.body}</span>
					</td>
					<td data-label={t('announcements.col_audience')}>
						<span class="aud-cell">
							<Icon name={a.location_id ? 'building' : 'users'} size={14} />
							{a.location_name ?? t('announcements.all_employees')}
						</span>
					</td>
					<td class="body" data-label={t('announcements.col_read')}>{t('announcements.read_of', { n: a.read_count, total: a.audience })}</td>
					<td class="muted" data-label={t('announcements.col_published')}>{listWhen(a.created_at, session.tz)} · {firstName(a.author_name)}</td>
					<td class="act">
						<button
							type="button"
							class="icon-btn"
							aria-label={`${t('announcements.more')} · ${a.title}`}
							onclick={(e) => (e.stopPropagation(), openDetail(a))}
						>
							<Icon name="more" size={16} />
						</button>
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
{/if}

<WritePanel bind:open={writeOpen} {locations} onpublished={load} />
<DetailDialog bind:open={detailOpen} item={selected} ondeleted={load} />

<style>
	.body {
		color: var(--text-body);
	}
	.ann {
		table-layout: fixed;
	}
	.ann td {
		height: 60px;
	}
	.aud {
		width: 150px;
	}
	.reads {
		width: 160px;
	}
	.when {
		width: 190px;
	}
	.act {
		width: 52px;
		text-align: right;
	}
	.main {
		max-width: 0;
	}
	.t,
	.preview {
		display: block;
	}
	.preview {
		font-size: var(--text-12);
		line-height: 16px;
		color: var(--text-secondary);
	}
	.aud-cell {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--text-body);
	}
	.aud-cell :global(svg) {
		color: var(--icon-secondary);
		flex: none;
	}
	.icon-btn {
		display: inline-grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		border-radius: var(--radius-sm);
		cursor: pointer;
	}
	.icon-btn:hover {
		background: var(--bg-muted);
	}
	.empty {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 12px;
		padding: 80px 20px;
		text-align: center;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 52px;
		height: 52px;
		border-radius: 14px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.title {
		margin: 0;
		font-size: 17px;
		font-weight: var(--weight-medium);
	}
	.text {
		margin: 0;
		max-width: 380px;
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
	@media (max-width: 760px) {
		.ann {
			table-layout: auto;
		}
		.main {
			max-width: none;
		}
		.act {
			display: none !important;
		}
	}
</style>
