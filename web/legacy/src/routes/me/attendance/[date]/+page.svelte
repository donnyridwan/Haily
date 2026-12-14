<!-- 09.12 one day of my attendance: status, clock-in and clock-out with selfie and place. -->
<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, get } from '#lib/api/client.js';
	import { Badge, Button, Icon, dayStatus } from '#lib/components/index.js';
	import { addDays, formatClock, formatDate, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import PhotoThumb from '#lib/attendance/PhotoThumb.svelte';
	import { formatMeters, placeState } from '#lib/attendance/clock.js';
	import { hours } from '#lib/attendance/week.js';
	import type { MonthDay, MonthView, Today } from '#lib/attendance/types.js';

	const date = $derived(page.params.date ?? '');
	let day = $state<MonthDay | null | undefined>(undefined);
	let today = $state<Today | null>(null);
	let error = $state<string | null>(null);

	$effect(() => {
		const d = date;
		day = undefined;
		error = null;
		if (!/^\d{4}-\d{2}-\d{2}$/.test(d)) {
			day = null;
			return;
		}
		get<MonthView>(`/me/attendance?month=${d.slice(0, 7)}`)
			.then((v) => (day = v.days.find((x) => x.date === d) ?? null))
			.catch((e) => (error = e instanceof ApiError ? e.code : 'unknown'));
	});
	$effect(() => {
		get<Today>('/me/today')
			.then((v) => (today = v))
			.catch(() => (today = null));
	});

	const badge = $derived.by(() => {
		if (!day) return null;
		if (day.status === 'late' && day.record) return { tone: 'yellow' as const, label: t('attendance.detail.late_n', { n: day.record.late_minutes }) };
		const s = dayStatus(day.status);
		return { tone: s.tone, label: t(s.key) };
	});
	const shiftLine = $derived.by(() => {
		if (!day || !day.plan.schedule) return '';
		const name = day.plan.kind === 'shift' ? (day.plan.shift_name ?? '') : t('attendance.shift.default');
		return t('attendance.me.shift_line', { name, hours: hours(day.plan.schedule, i18n.locale) });
	});
	const back = $derived(`/me/attendance?month=${date.slice(0, 7)}`);
	// The server has the last word (it checks the same 7-day window with its own clock).
	const canCorrect = $derived.by(() => {
		const today = isoDate(new Date(), session.tz);
		return date < today && date >= addDays(today, -7);
	});
</script>

<PageHeader title={date ? formatDate(date, { weekday: true }) : t('attendance.title')} {back} bell={false} />

<div class="content stack page">
	{#if error}
		<div class="note" data-tone="red" role="alert"><Icon name="alert" size={16} /><span>{tError(error)}</span></div>
	{:else if day === undefined}
		<p class="hint">{t('common.loading')}</p>
	{:else if day === null}
		<p class="hint">{t('attendance.me.day_not_found')}</p>
	{:else}
		<div class="status-row">
			{#if badge}<Badge tone={badge.tone} label={badge.label} />{/if}
			{#if day.missing_out}<Badge tone="blue" label={t('status.not_clocked_out')} />{/if}
			<span class="spacer"></span>
			<span class="hint">{shiftLine || day?.plan.holiday || t('attendance.me.not_scheduled')}</span>
		</div>

		{#each ['in', 'out'] as const as side (side)}
			{@const rec = day.record}
			{@const at = side === 'in' ? rec?.in_at : rec?.out_at}
			{@const state = placeState(at ?? null, (side === 'in' ? rec?.in_flags : rec?.out_flags) ?? '', (side === 'in' ? rec?.in_lat : rec?.out_lat) ?? null)}
			{@const dist = side === 'in' ? rec?.in_distance_m : rec?.out_distance_m}
			<div class="card punch">
				{#if rec && at}
					<PhotoThumb
						src="/api/v1/attendance/records/{rec.id}/photo/{side}"
						has={side === 'in' ? rec.has_in_photo : rec.has_out_photo}
						alt={t(side === 'in' ? 'attendance.me.clock_in' : 'attendance.me.clock_out')}
						compact
					/>
				{:else}
					<span class="empty-thumb"><Icon name="camera" size={18} /></span>
				{/if}
				<span class="punch-main">
					<span class="hint">{t(side === 'in' ? 'attendance.me.clock_in' : 'attendance.me.clock_out')}</span>
					<span class="time">{at ? formatClock(at, session.tz) : '–'}</span>
					{#if state !== 'empty'}
						<span class="place" data-state={state}>
							<Icon name={state === 'none' ? 'mapPinOff' : 'mapPin'} size={13} />
							<span>
								{#if state === 'none'}
									{t('attendance.place.none')}
								{:else if state === 'outside'}
									{t('attendance.place.outside', { distance: formatMeters(dist, i18n.locale) })}
								{:else}
									{t('attendance.place.ok', { place: today?.location.name ?? '', distance: formatMeters(dist, i18n.locale) })}
								{/if}
							</span>
						</span>
					{:else}
						<span class="small muted">{t('attendance.me.not_punched')}</span>
					{/if}
				</span>
			</div>
		{/each}

		{#if day.record?.corrected}
			<div class="note"><Icon name="edit" size={16} /><span>{t('attendance.me.corrected')}</span></div>
		{/if}
		<div class="note">
			<Icon name="info" size={16} />
			<span>{canCorrect ? t('requests.correction.hint') : t('attendance.me.retention', { n: today?.rules.photo_retention_days ?? 90 })}</span>
		</div>
		{#if canCorrect}
			<span class="spacer"></span>
			<Button size="lg" full href="/me/attendance/{date}/correct">{t('requests.correction.button')}</Button>
		{/if}
	{/if}
</div>

<style>
	.page {
		padding: 16px;
		gap: 12px;
	}
	.status-row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.punch {
		display: flex;
		gap: 12px;
		padding: 12px;
	}
	.empty-thumb {
		display: grid;
		place-items: center;
		width: 72px;
		height: 74px;
		flex: none;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.punch-main {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}
	.time {
		font-family: var(--font-mono);
		font-size: 22px;
		line-height: 1.2;
	}
	.place {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.place :global(svg) {
		flex: none;
		color: var(--status-green-text);
	}
	.place[data-state='outside'] :global(svg) {
		color: var(--status-yellow-text);
	}
	.place[data-state='none'] :global(svg) {
		color: var(--status-red-text);
	}
</style>
