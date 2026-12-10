<!-- 04.3 Correct a day's clock-in/out times. A reason is required; it goes to the activity log. -->
<script lang="ts">
	import { ApiError, post } from '#lib/api/client.js';
	import { Button, Dialog, toast } from '#lib/components/index.js';
	import { formatClock, parseDate, toTimeInput } from '#lib/format.js';
	import { formatDateLong, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { tsMinutes } from './clock.js';
	import { hours } from './week.js';
	import type { AttendanceRecord, Plan } from './types.js';

	export type CorrectTarget = { employee_id: number; name: string; date: string; plan: Plan; record: AttendanceRecord | null };

	let { open = $bindable(false), target, tz, onsaved }: { open?: boolean; target: CorrectTarget | null; tz: string; onsaved: () => void } = $props();

	let inTime = $state('');
	let outTime = $state('');
	let reason = $state('');
	let error = $state<ApiError | null>(null);
	let reasonMissing = $state(false);
	let busy = $state(false);

	$effect(() => {
		if (open && target) {
			const r = target.record;
			inTime = r?.in_at ? toTimeInput(tsMinutes(r.in_at, tz)) : toTimeInput(target.plan.schedule?.start_min);
			outTime = r?.out_at ? toTimeInput(tsMinutes(r.out_at, tz)) : '';
			reason = '';
			error = null;
			reasonMissing = false;
		}
	});

	const shift = $derived.by(() => {
		if (!target) return '';
		const p = target.plan;
		if (p.kind === 'off') return t('attendance.shift.off');
		const name = p.kind === 'shift' ? (p.shift_name ?? '') : t('attendance.shift.default');
		return `${name} ${hours(p.schedule, i18n.locale)}`;
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!target) return;
		reasonMissing = !reason.trim();
		if (reasonMissing) return;
		busy = true;
		error = null;
		try {
			await post('/attendance/correct', { employee_id: target.employee_id, work_date: target.date, in_time: inTime || null, out_time: outTime || null, reason });
			toast.show(t('attendance.correct.saved'), 'ok');
			open = false;
			onsaved();
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={target ? t('attendance.correct.title', { name: target.name }) : ''} width={480}>
	{#if target}
		<form id="correct-form" class="form" onsubmit={save}>
			<p class="hint sub">{t('attendance.correct.sub', { date: formatDateLong(parseDate(target.date), 'UTC'), shift })}</p>
			<div class="recorded">
				<div>
					<span class="small muted">{t('attendance.correct.recorded_in')}</span>
					<span class="medium">{target.record?.in_at ? formatClock(target.record.in_at, tz) : t('attendance.correct.none')}</span>
				</div>
				<div>
					<span class="small muted">{t('attendance.correct.recorded_out')}</span>
					<span class="medium">{target.record?.out_at ? formatClock(target.record.out_at, tz) : t('attendance.correct.none')}</span>
				</div>
			</div>
			<div class="grid-2 times">
				<label class="field">
					<span class="label">{t('attendance.correct.in')}</span>
					<input class="input" type="time" bind:value={inTime} aria-invalid={error?.field === 'in_time'} />
					{#if error?.field === 'in_time'}<span class="field-error">{tError(error.code)}</span>{/if}
				</label>
				<label class="field">
					<span class="label">{t('attendance.correct.out')}</span>
					<input class="input" type="time" bind:value={outTime} aria-invalid={error?.field === 'out_time'} />
					{#if error?.field === 'out_time'}<span class="field-error">{tError(error.code)}</span>{/if}
				</label>
			</div>
			<label class="field">
				<span class="label">{t('attendance.correct.reason')}</span>
				<textarea class="textarea" bind:value={reason} maxlength="300" aria-invalid={reasonMissing || error?.field === 'reason'} aria-required="true"></textarea>
				{#if reasonMissing}
					<span class="field-error">{t('attendance.correct.reason_required')}</span>
				{:else if error?.field === 'reason'}
					<span class="field-error">{tError(error.code)}</span>
				{:else}
					<span class="help">{t('attendance.correct.reason_help')}</span>
				{/if}
			</label>
			{#if error && !['in_time', 'out_time', 'reason'].includes(error.field ?? '')}
				<p class="field-error" role="alert">{tError(error.code)}</p>
			{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="check" type="submit" form="correct-form" disabled={busy}>{t('attendance.correct.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.sub {
		margin: -6px 0 0;
	}
	.recorded {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 16px;
		padding: 10px 12px;
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
	}
	.recorded div {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.times {
		grid-template-columns: 1fr 1fr;
	}
</style>
