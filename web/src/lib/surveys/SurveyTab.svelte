<!-- 11.8 / 11.9 Announcements · Surveys tab: list and the builder panel. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError, get, post, put } from '#lib/api/client.js';
	import { Badge, Button, DateInput, Dialog, Icon, toast } from '#lib/components/index.js';
	import type { BadgeTone } from '#lib/components/Badge.svelte';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { toBody } from './logic.js';
	import type { AdminSurvey, Draft, QuestionKind, SurveyDetail } from './types.js';

	let { locations, writeOpen = $bindable(false) }: { locations: { id: number; name: string }[]; writeOpen?: boolean } = $props();

	let rows = $state<AdminSurvey[] | null>(null);
	let error = $state<string | null>(null);
	let draft = $state<Draft | null>(null);
	let editId = $state<number | null>(null);
	let formError = $state<ApiError | null>(null);
	let busy = $state(false);

	async function load() {
		try {
			rows = await get<AdminSurvey[]>('/surveys');
			error = null;
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	load();

	const blank = (): Draft => ({ title: '', description: '', location_id: '', anonymous: false, closes_on: '', questions: [{ kind: 'choice', prompt: '', options: '', required: true }] });
	$effect(() => {
		if (writeOpen && !draft) {
			draft = blank();
			editId = null;
		}
		if (!writeOpen) draft = null;
	});

	async function openRow(s: AdminSurvey) {
		if (s.status !== 'draft') return goto(`/announcements/surveys/${s.id}`);
		const d = await get<SurveyDetail<AdminSurvey>>(`/surveys/${s.id}`);
		draft = {
			title: d.title,
			description: d.description,
			location_id: d.location_id ? String(d.location_id) : '',
			anonymous: d.anonymous,
			closes_on: d.closes_on ?? '',
			questions: d.questions.map((q) => ({ kind: q.kind, prompt: q.prompt, options: q.options.join('\n'), required: q.required }))
		};
		editId = s.id;
		writeOpen = true;
	}

	function addQuestion() {
		draft?.questions.push({ kind: 'text', prompt: '', options: '', required: true });
	}
	function move(i: number, by: number) {
		if (!draft) return;
		const q = draft.questions;
		const j = i + by;
		if (j < 0 || j >= q.length) return;
		[q[i], q[j]] = [q[j], q[i]];
	}

	async function save(publish: boolean) {
		if (!draft) return;
		busy = true;
		formError = null;
		try {
			let id = editId;
			if (id) await put(`/surveys/${id}`, toBody(draft));
			else id = (await post<{ id: number }>('/surveys', toBody(draft))).id;
			if (publish) await post(`/surveys/${id}/open`, {});
			toast.show(t(publish ? 'surveys.opened' : 'surveys.saved'));
			writeOpen = false;
			load();
		} catch (err) {
			formError = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}

	const TONE: Record<AdminSurvey['status'], BadgeTone> = { draft: 'gray', open: 'blue', closed: 'green' };
	const KINDS: QuestionKind[] = ['choice', 'text', 'scale'];
	function statusLabel(s: AdminSurvey) {
		if (s.status === 'open' && s.closes_on) return t('surveys.status_open_until', { date: formatDate(s.closes_on, { year: false }) });
		return t(`surveys.status_${s.status}`);
	}
</script>

{#if error}
	<div class="content"><p class="note" data-tone="red">{error}</p></div>
{:else if !rows}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else if rows.length === 0}
	<div class="content empty-s">
		<Icon name="message" size={24} />
		<p class="medium">{t('surveys.empty_title')}</p>
		<p class="hint">{t('surveys.empty_text')}</p>
		<Button size="md" icon="plus" onclick={() => (writeOpen = true)}>{t('surveys.create')}</Button>
	</div>
{:else}
	<table class="table">
		<thead>
			<tr>
				<th>{t('surveys.col_title')}</th>
				<th style:width="170px">{t('surveys.col_audience')}</th>
				<th style:width="130px">{t('surveys.col_answers')}</th>
				<th style:width="190px">{t('surveys.col_status')}</th>
			</tr>
		</thead>
		<tbody>
			{#each rows as s (s.id)}
				<tr class="clickable" onclick={() => openRow(s)}>
					<td>
						<span class="medium">{s.title}</span>
						<span class="small muted block">{t('surveys.meta', { n: s.question_count })} · {t(s.anonymous ? 'surveys.anonymous' : 'surveys.named')}</span>
					</td>
					<td data-label={t('surveys.col_audience')}>
						<span class="aud"><Icon name={s.location_id ? 'building' : 'users'} size={14} />{s.location_name ?? t('policies.everyone')}</span>
					</td>
					<td data-label={t('surveys.col_answers')}>{s.status === 'draft' ? '–' : t('policies.acked_of', { n: s.answered, total: s.audience })}</td>
					<td data-label={t('surveys.col_status')}><Badge tone={TONE[s.status]} label={statusLabel(s)} /></td>
				</tr>
			{/each}
		</tbody>
	</table>
{/if}

<Dialog bind:open={writeOpen} panel width={560} title={t(editId ? 'surveys.edit_title' : 'surveys.create')}>
	{#if draft}
		<div class="stack builder">
			<label class="field">
				<span class="label">{t('surveys.f_title')}</span>
				<input class="input" bind:value={draft.title} maxlength="120" aria-invalid={formError?.field === 'title'} />
			</label>
			<div class="field">
				<span class="label">{t('surveys.questions', { n: draft.questions.length })}</span>
				{#each draft.questions as q, i (i)}
					<div class="q">
						<div class="q-head">
							<span class="mono small muted">{i + 1}</span>
							<select class="select q-kind" bind:value={q.kind} aria-label={t('surveys.q_kind')}>
								{#each KINDS as k (k)}<option value={k}>{t(`surveys.kind_${k}`)}</option>{/each}
							</select>
							<label class="req small"><input type="checkbox" bind:checked={q.required} />{t('surveys.required')}</label>
							<span class="spacer"></span>
							<button type="button" class="ib" onclick={() => move(i, -1)} aria-label={t('surveys.move_up')}><Icon name="arrowUp" size={14} /></button>
							<button type="button" class="ib" onclick={() => move(i, 1)} aria-label={t('surveys.move_down')}><Icon name="arrowDown" size={14} /></button>
							<button type="button" class="ib" onclick={() => draft?.questions.splice(i, 1)} aria-label={t('common.delete')} disabled={draft.questions.length === 1}><Icon name="trash" size={14} /></button>
						</div>
						<input class="input" bind:value={q.prompt} maxlength="300" placeholder={t('surveys.q_prompt')} aria-label={t('surveys.q_prompt')} />
						{#if q.kind === 'choice'}
							<textarea class="textarea" rows="3" bind:value={q.options} placeholder={t('surveys.q_options')} aria-label={t('surveys.q_options')}></textarea>
						{:else if q.kind === 'scale'}
							<span class="small muted">{t('surveys.scale_hint')}</span>
						{/if}
					</div>
				{/each}
				<Button variant="secondary" size="sm" icon="plus" onclick={addQuestion}>{t('surveys.add_question')}</Button>
			</div>
			<label class="field">
				<span class="label">{t('surveys.col_audience')}</span>
				<select class="select" bind:value={draft.location_id}>
					<option value="">{t('policies.everyone')}</option>
					{#each locations as l (l.id)}<option value={String(l.id)}>{l.name}</option>{/each}
				</select>
			</label>
			<label class="opt-row">
				<input type="checkbox" bind:checked={draft.anonymous} />
				<span><span class="medium">{t('surveys.anonymous')}</span><span class="small muted block">{t('surveys.anonymous_hint')}</span></span>
			</label>
			<div class="field">
				<span class="label">{t('surveys.closes_on')} <span class="muted">{t('common.optional')}</span></span>
				<DateInput bind:value={draft.closes_on} label={t('surveys.closes_on')} />
				<span class="help">{t('surveys.closes_hint')}</span>
			</div>
			{#if formError}<p class="field-error" role="alert">{tError(formError.code)}</p>{/if}
		</div>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => save(false)} disabled={busy}>{t('surveys.save_draft')}</Button>
		<Button size="md" icon="send" onclick={() => save(true)} disabled={busy}>{t('surveys.publish')}</Button>
	{/snippet}
</Dialog>

<style>
	.block {
		display: block;
	}
	.aud {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}
	.builder {
		gap: 16px;
	}
	.q {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.q-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.q-kind {
		width: auto;
		min-height: 30px;
	}
	.req,
	.opt-row {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.opt-row {
		align-items: flex-start;
		gap: 10px;
	}
	.ib {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.ib:disabled {
		opacity: 0.4;
		cursor: default;
	}
	.empty-s {
		align-items: center;
		text-align: center;
		padding: 64px 20px;
		color: var(--icon-secondary);
	}
	.empty-s p {
		margin: 0;
	}
</style>
