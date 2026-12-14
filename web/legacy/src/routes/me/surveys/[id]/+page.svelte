<!-- 11.16 Employee answers a survey: segmented choices and scales, short text. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError, get, post } from '#lib/api/client.js';
	import { Button, SegmentedControl, toast } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { notifications } from '#lib/shell/notifications.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { missingRequired } from '#lib/surveys/logic.js';
	import type { MySurvey, SurveyDetail } from '#lib/surveys/types.js';

	const id = $derived(Number(page.params.id));
	let s = $state<SurveyDetail<MySurvey> | null>(null);
	let answers = $state<Record<number, string>>({});
	let error = $state<string | null>(null);
	let busy = $state(false);

	$effect(() => {
		get<SurveyDetail<MySurvey>>(`/surveys/${id}?mine=1`)
			.then((v) => (s = v))
			.catch((e) => (error = tError(e instanceof ApiError ? e.code : null)));
	});
	$effect(() => {
		const link = `/me/surveys/${id}`;
		const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
		if (ids.length) notifications.read(ids);
	});

	const missing = $derived(s ? missingRequired(s.questions, answers) : []);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			await post(`/surveys/${id}/responses`, { answers: Object.entries(answers).map(([q, v]) => ({ question_id: Number(q), value: v })) });
			toast.show(t('surveys.thanks'));
			goto('/me', { replace: true });
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : null), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={s?.title ?? t('announcements.tab_surveys')} back="/me" close bell={false} />

{#if error}
	<div class="content"><p class="note" data-tone="red">{error}</p></div>
{:else if !s}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else if s.answered}
	<div class="content"><p class="note">{t('surveys.already')}</p></div>
{:else}
	<form class="content form" onsubmit={submit}>
		<p class="small muted m0">
			{t('surveys.meta', { n: s.questions.length })} · {t(s.anonymous ? 'surveys.my_anonymous' : 'surveys.my_named')}{#if s.closes_on}{' · '}{t('surveys.closes_at', { date: formatDate(s.closes_on, { year: false }) })}{/if}
		</p>
		{#if s.description}<p class="m0">{s.description}</p>{/if}
		{#each s.questions as q, i (q.id)}
			<div class="field">
				<span class="label">{i + 1}. {q.prompt}{#if !q.required}{' '}<span class="muted">{t('common.optional')}</span>{/if}</span>
				{#if q.kind === 'text'}
					<input class="input" maxlength="300" bind:value={answers[q.id]} aria-label={q.prompt} />
				{:else}
					<SegmentedControl
						label={q.prompt}
						options={(q.kind === 'scale' ? ['1', '2', '3', '4', '5'] : q.options).map((o) => ({ value: o, label: o }))}
						value={answers[q.id] ?? ''}
						onchange={(v) => (answers[q.id] = v)}
					/>
					{#if q.kind === 'scale'}<span class="help">{t('surveys.scale_hint')}</span>{/if}
				{/if}
			</div>
		{/each}
		<span class="spacer"></span>
		<Button size="lg" full type="submit" disabled={busy || missing.length > 0}>{t('surveys.send')}</Button>
	</form>
{/if}

<style>
	.form {
		flex: 1;
		gap: 18px;
	}
	.m0 {
		margin: 0;
	}
</style>
