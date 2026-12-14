<!-- Announcements · list (Figma 07.1), write panel (07.2), empty state (07.3); policies tab (11.7). -->
<script lang="ts">
	import { page } from '$app/state';
	import PolicyTab from '#lib/policies/PolicyTab.svelte';
	import SurveyTab from '#lib/surveys/SurveyTab.svelte';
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
	let policyWrite = $state(false);
	let surveyWrite = $state(false);
	const TABS = ['announcements', 'policies', 'surveys'] as const;
	const tab = $derived(TABS.find((x) => x === page.url.searchParams.get('tab')) ?? 'announcements');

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
	<nav class="segments" aria-label={t('announcements.title')}>
		{#each TABS as k (k)}
			<a class="segment" href={k === 'announcements' ? '/announcements' : `/announcements?tab=${k}`} aria-current={tab === k ? 'page' : undefined}>{t(`announcements.tab_${k}`)}</a>
		{/each}
	</nav>
	<span class="body hide-phone">{t(tab === 'policies' ? 'policies.lead' : tab === 'surveys' ? 'surveys.lead' : 'announcements.lead')}</span>
	<span class="spacer"></span>
	{#if tab === 'policies'}
		<Button size="md" icon="edit" onclick={() => (policyWrite = true)}>{t('policies.write')}</Button>
	{:else if tab === 'surveys'}
		<Button size="md" icon="plus" onclick={() => (surveyWrite = true)}>{t('surveys.create')}</Button>
	{:else}
		<Button size="md" icon="edit" onclick={() => (writeOpen = true)}>{t('announcements.write')}</Button>
	{/if}
</div>

{#if tab === 'policies'}
	<PolicyTab {locations} bind:writeOpen={policyWrite} />
{:else if tab === 'surveys'}
	<SurveyTab {locations} bind:writeOpen={surveyWrite} />
{:else if error}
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
	<table class="table cols ann hide-phone">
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
	<ul class="phone-list card hide-laptop">
		{#each rows as a (a.id)}
			<li>
				<button type="button" class="item" onclick={() => openDetail(a)}>
					<span class="top"><span class="t ellipsis">{a.title}</span><span class="small muted">{listWhen(a.created_at, session.tz)}</span></span>
					<span class="preview ellipsis">{a.body}</span>
					<span class="aud-cell small">
						<Icon name={a.location_id ? 'building' : 'users'} size={12} />
						{a.location_name ?? t('announcements.all_employees')} · {t('announcements.reads_title', { n: a.read_count, total: a.audience })}
					</span>
				</button>
			</li>
		{/each}
	</ul>
{/if}

<WritePanel bind:open={writeOpen} {locations} onpublished={load} />
<DetailDialog bind:open={detailOpen} item={selected} ondeleted={load} />

<style>
	.body {
		color: var(--text-body);
	}
	.ann td {
		height: 60px;
	}
	/* Figma 07.1 column widths (text width + 16px gap). */
	.aud {
		width: 166px;
	}
	.reads {
		width: 176px;
	}
	.when {
		width: 186px;
	}
	.act {
		width: 36px;
		text-align: right;
	}
	.act .icon-btn {
		margin: 0 -6px;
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
		/* Figma 07.3 sits 40px above centre. */
		padding: 0 20px 80px;
		text-align: center;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 52px;
		height: 52px;
		border-radius: 14px;
		background: var(--bg-muted);
		color: var(--icon-secondary);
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
	.aud-cell {
		white-space: nowrap;
	}
	.phone-list {
		list-style: none;
		margin: 16px;
		padding: 0;
		overflow: hidden;
		border-radius: var(--radius-lg);
	}
	.phone-list li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.item {
		display: flex;
		flex-direction: column;
		gap: 4px;
		width: 100%;
		padding: 12px 14px;
		border: 0;
		background: none;
		text-align: left;
		color: inherit;
		cursor: pointer;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
	}
	.top .t {
		flex: 1;
		min-width: 0;
		font-weight: var(--weight-medium);
	}
	.item .preview {
		width: 100%;
		font-size: var(--text-13);
		line-height: 18px;
		color: var(--text-body);
	}
	.item .aud-cell {
		gap: 5px;
		color: var(--text-secondary);
	}
</style>
