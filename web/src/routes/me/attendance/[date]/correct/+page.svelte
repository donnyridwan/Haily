<!-- 11.12 Employee asks to correct a past day's clock-in or clock-out. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError, get, upload } from '#lib/api/client.js';
	import { Button, Icon, SegmentedControl, TimeInput } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import AttachmentField from '#lib/requests/AttachmentField.svelte';
	import { correctionSummary } from '#lib/requests/logic.js';
	import { tsMinutes } from '#lib/attendance/clock.js';
	import type { MonthDay, MonthView } from '#lib/attendance/types.js';

	const date = $derived(page.params.date ?? '');
	let day = $state<MonthDay | null | undefined>(undefined);
	let which = $state<'in' | 'out'>('out');
	let time = $state('');
	let reason = $state('');
	let file = $state<File | null>(null);
	let error = $state<ApiError | null>(null);
	let busy = $state(false);

	$effect(() => {
		const d = date;
		get<MonthView>(`/me/attendance?month=${d.slice(0, 7)}`)
			.then((v) => {
				day = v.days.find((x) => x.date === d) ?? null;
				// Forgot to clock out is the common case; with no clock-in, start there.
				which = day?.record?.in_at ? 'out' : 'in';
			})
			.catch(() => (day = null));
	});

	const recorded = $derived(
		correctionSummary({
			start_min: null,
			end_min: null,
			payload: {
				which,
				recorded: {
					in_min: day?.record?.in_at ? tsMinutes(day.record.in_at, session.tz) : null,
					out_min: day?.record?.out_at ? tsMinutes(day.record.out_at, session.tz) : null
				}
			}
		}).recorded
	);
	const errFor = (f: string) => (error && error.field === f ? tError(error.code) : '');
	const generalError = $derived(error && !['time', 'reason'].includes(error.field ?? '') ? tError(error.code) : '');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		try {
			const r = await upload<{ id: number }>('/me/requests', { kind: 'correction', work_date: date, which, time, reason: reason.trim(), file });
			goto(`/me/requests/new/sent?id=${r.id}`, { replace: true });
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={t('requests.correction.title')} back="/me/attendance/{date}" close bell={false} />

{#if day === undefined}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else}
	<form class="content form" onsubmit={submit}>
		<div class="field">
			<span class="label">{t('requests.correction.which')}</span>
			<SegmentedControl
				label={t('requests.correction.which')}
				options={[
					{ value: 'out', label: t('requests.correction.which_out') },
					{ value: 'in', label: t('requests.correction.which_in') }
				]}
				value={which}
				onchange={(v) => (which = v)}
			/>
		</div>
		<div class="two">
			<div class="field">
				<span class="label">{t('requests.form.date')}</span>
				<span class="input fixed"><Icon name="calendar" size={14} />{formatDate(date, { weekday: true, year: false })}</span>
			</div>
			<div class="field">
				<label class="label" for="corr-time">{t(which === 'in' ? 'requests.correction.time_in' : 'requests.correction.time_out')}</label>
				<TimeInput id="corr-time" value={time} required invalid={!!errFor('time')} label={t(which === 'in' ? 'requests.correction.time_in' : 'requests.correction.time_out')} onchange={(v) => (time = v)} />
				{#if errFor('time')}<span class="field-error">{errFor('time')}</span>{/if}
			</div>
		</div>
		<div class="field">
			<label class="label" for="corr-reason">{t('common.reason')}</label>
			<textarea id="corr-reason" class="textarea" maxlength="1000" bind:value={reason} aria-invalid={!!errFor('reason')}></textarea>
			{#if errFor('reason')}<span class="field-error">{errFor('reason')}</span>{/if}
		</div>
		<AttachmentField bind:file label={t('requests.correction.proof')} />
		<div class="note"><Icon name="info" size={15} /><span>{t('requests.correction.now', { text: recorded })}</span></div>
		{#if generalError}<p class="field-error" role="alert">{generalError}</p>{/if}
		<span class="spacer"></span>
		<Button size="lg" full type="submit" disabled={busy || !time || !reason.trim()}>{t('requests.form.submit')}</Button>
	</form>
{/if}

<style>
	.form {
		flex: 1;
		gap: 16px;
	}
	.two {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.fixed {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--text-primary);
		background: var(--bg-subtle);
	}
</style>
