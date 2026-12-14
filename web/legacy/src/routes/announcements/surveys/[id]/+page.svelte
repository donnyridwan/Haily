<!-- 11.10 Survey results: bars for choices and scales, answers for text, who has not answered. -->
<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, get, post } from '#lib/api/client.js';
	import { Badge, Button, Icon, toast } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import type { Results } from '#lib/surveys/types.js';

	const id = $derived(Number(page.params.id));
	let res = $state<Results | null>(null);
	let error = $state<string | null>(null);

	async function load() {
		try {
			res = await get<Results>(`/surveys/${id}/results`);
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	$effect(() => {
		void id;
		load();
	});
	async function close() {
		try {
			await post(`/surveys/${id}/close`, {});
			toast.show(t('surveys.closed_toast'));
			load();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
		}
	}
	const max = (tally: [string, number][]) => Math.max(1, ...tally.map((x) => x[1]));
</script>

<PageHeader title={res?.survey.title ?? t('announcements.tab_surveys')} back="/announcements?tab=surveys" crumb={t('announcements.title')} />

<div class="toolbar">
	{#if res}
		<Badge tone={res.survey.status === 'open' ? 'blue' : 'green'} label={t(`surveys.status_${res.survey.status}`)} />
		<span class="body">
			{t('surveys.answered_of', { n: res.answered, total: res.audience })} · {t(res.survey.anonymous ? 'surveys.anonymous' : 'surveys.named')}
			{#if res.survey.closes_on}· {t('surveys.closes_at', { date: formatDate(res.survey.closes_on) })}{/if}
		</span>
	{/if}
	<span class="spacer"></span>
	<Button variant="secondary" size="md" icon="download" href="/api/v1/surveys/{id}/export">{t('surveys.download')}</Button>
	{#if res?.survey.status === 'open'}<Button size="md" icon="lock" onclick={close}>{t('surveys.close')}</Button>{/if}
</div>

<div class="content results">
	{#if error}
		<p class="note" data-tone="red">{error}</p>
	{:else if !res}
		<p class="hint">{t('common.loading')}</p>
	{:else}
		{#each res.questions as q, i (q.id)}
			<section class="card qcard">
				<h2 class="qtitle">{i + 1}. {q.prompt} <span class="small muted">· {t('surveys.answers_n', { n: q.count })}</span></h2>
				{#if q.kind === 'scale' && q.average != null}
					<p class="avg"><span class="big">{String(q.average).replace('.', ',')}</span> <span class="muted small">{t('surveys.average')}</span></p>
				{/if}
				{#if q.tally}
					{@const m = max(q.tally)}
					{#each q.tally as [label, n] (label)}
						<div class="bar-row">
							<span class="bl">{label}</span>
							<span class="track"><span class="fill" style:width="{(n / m) * 100}%"></span></span>
							<span class="bn small muted">{n}</span>
						</div>
					{/each}
				{:else if q.answers}
					<ul class="answers">
						{#each q.answers as a, j (j)}
							<li>{#if a.name}<span class="muted who">{a.name}</span>{/if}<span>{a.value}</span></li>
						{/each}
					</ul>
				{:else if q.kind === 'text'}
					<p class="small muted">{t('surveys.anon_text_hidden')}</p>
				{/if}
			</section>
		{/each}
		{#if res.pending?.length}
			<p class="small muted"><Icon name="clock" size={13} /> {t('surveys.pending', { names: res.pending.map((p) => p.name).join(', ') })}</p>
		{/if}
	{/if}
</div>

<style>
	.results {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
		align-items: start;
		gap: 16px;
	}
	.qcard {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 16px;
	}
	.qtitle {
		margin: 0;
		font-size: var(--text-14);
		font-weight: var(--weight-medium);
	}
	.avg {
		margin: 0;
	}
	.big {
		font-size: 28px;
		font-weight: var(--weight-medium);
	}
	.bar-row {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.bl {
		width: 48px;
		font-size: var(--text-13);
	}
	.track {
		flex: 1;
		height: 6px;
		border-radius: 3px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.fill {
		display: block;
		height: 100%;
		background: var(--accent-purple);
	}
	.bn {
		width: 24px;
		text-align: right;
	}
	.answers {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.answers li {
		display: flex;
		gap: 16px;
		padding: 8px 0;
		border-bottom: 1px solid var(--border-subtle);
	}
	.who {
		width: 160px;
		flex: none;
	}
</style>
