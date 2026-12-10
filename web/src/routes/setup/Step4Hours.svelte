<!-- 01.5 Setup 4 · work hours: same hours on the chosen days, plus the late grace period. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiError, get, patch, put } from '#lib/api/client.js';
	import { Icon } from '#lib/components/index.js';
	import { formatHM, parseHM, toTimeInput } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import NumberUnit from '#lib/settings/NumberUnit.svelte';
	import { weekFrom } from '#lib/settings/logic.js';
	import type { BusinessSettings, WorkDay } from '#lib/settings/types.js';

	let { busy = $bindable(false), ondone }: { busy?: boolean; ondone: () => void } = $props();

	let base = $state<WorkDay[] | null>(null);
	let selected = $state<number[]>([]);
	let start = $state(480);
	let end = $state(1020);
	let grace = $state(10);
	let loadError = $state<string | null>(null);
	let error = $state<string | null>(null);

	async function load() {
		loadError = null;
		try {
			const [days, biz] = await Promise.all([get<WorkDay[]>('/work-hours'), get<BusinessSettings>('/settings/business')]);
			const first = days.find((d) => d.is_workday);
			selected = days.filter((d) => d.is_workday).map((d) => d.weekday);
			start = first?.start_min ?? 480;
			end = first?.end_min ?? 1020;
			grace = biz.grace_minutes;
			base = days;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	onMount(load);

	function toggle(d: number) {
		selected = selected.includes(d) ? selected.filter((x) => x !== d) : [...selected, d];
	}

	const span = $derived(end > start ? end - start : end + 1440 - start);
	const gracePct = $derived(Math.min(100, ((Number(grace) || 0) / Math.max(span, 1)) * 100));

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = null;
		if (selected.length === 0) {
			error = 'no_days';
			return;
		}
		if (start === end) {
			error = 'work_hours.same_start_end';
			return;
		}
		busy = true;
		try {
			await put('/settings/work-hours', weekFrom(selected, start, end, base ?? []));
			await patch('/settings/business', { grace_minutes: Number(grace) || 0 });
			await session.refresh();
			ondone();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
</script>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !base}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<form id="step-form" class="fields" onsubmit={submit}>
		<fieldset class="field days">
			<legend class="label">{t('setup.work_days')}</legend>
			<div class="chips">
				{#each [1, 2, 3, 4, 5, 6, 7] as d (d)}
					<button type="button" class="day" aria-pressed={selected.includes(d)} aria-label={t(`weekday.${d}`)} onclick={() => toggle(d)}>
						{t(`weekday_short.${d}`)}
					</button>
				{/each}
			</div>
		</fieldset>
		<div class="grid-2">
			<label class="field">
				<span class="label">{t('setup.start')}</span>
				<span class="input time">
					<Icon name="clock" size={15} />
					<input type="time" value={toTimeInput(start)} required onchange={(e) => (start = parseHM(e.currentTarget.value) ?? start)} />
				</span>
			</label>
			<label class="field">
				<span class="label">{t('setup.end')}</span>
				<span class="input time">
					<Icon name="clock" size={15} />
					<input type="time" value={toTimeInput(end)} required onchange={(e) => (end = parseHM(e.currentTarget.value) ?? end)} />
				</span>
			</label>
		</div>
		<div class="field">
			<label class="label" for="setup-grace">{t('setup.grace')}</label>
			<NumberUnit id="setup-grace" bind:value={grace} unit={t('setup.minutes')} min={0} max={240} />
		</div>
		<div class="summary" aria-hidden="true">
			<div class="bar"><span class="grace" style:width="{gracePct}%"></span><span class="work"></span></div>
			<div class="labels">
				<span>{t('setup.summary_start', { time: formatHM(start) })}</span>
				<span>{t('setup.summary_late', { time: formatHM(start + (Number(grace) || 0)) })}</span>
				<span>{t('setup.summary_end', { time: formatHM(end) })}</span>
			</div>
		</div>
		{#if error}<p class="field-error" role="alert">{error === 'no_days' ? t('setup.no_days') : tError(error)}</p>{/if}
	</form>
{/if}

<style>
	.days {
		margin: 0;
		padding: 0;
		border: 0;
	}
	.days legend {
		padding: 0;
		margin-bottom: 6px;
	}
	.chips {
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		gap: 6px;
	}
	.day {
		height: 36px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--text-secondary);
		font: inherit;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		cursor: pointer;
	}
	.day[aria-pressed='true'] {
		border-color: var(--action-primary-bg);
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
	}
	.time {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--icon-secondary);
	}
	.time:focus-within {
		border-color: var(--icon-primary);
	}
	.time input {
		flex: 1;
		min-width: 0;
		height: 36px;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
	}
	.summary {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px 14px 12px;
		border-radius: 10px;
		background: var(--bg-subtle);
	}
	.bar {
		display: flex;
		height: 10px;
		border-radius: 5px;
		overflow: hidden;
		background: var(--bg-active);
	}
	.grace {
		min-width: 6px;
		background: var(--status-yellow-text);
	}
	.work {
		flex: 1;
		background: var(--action-primary-bg);
	}
	.labels {
		display: flex;
		justify-content: space-between;
		gap: 8px;
		font-family: var(--font-mono);
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
</style>
