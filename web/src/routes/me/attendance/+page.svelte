<!-- Employee attendance: history by month (09.11) and my shift schedule (09.13). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError, get } from '#lib/api/client.js';
	import { Badge, Button, Empty, Icon, SegmentedControl, dayStatus } from '#lib/components/index.js';
	import { addDays, formatClock, formatDate, formatMonth, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { hours, shiftMonth, shortRange, swatch, weekday } from '#lib/attendance/week.js';
	import type { MonthView, MyWeek, Shift } from '#lib/attendance/types.js';

	const tab = $derived(page.url.searchParams.get('tab') === 'schedule' ? 'schedule' : 'history');
	const thisMonth = $derived(isoDate(new Date(), session.tz).slice(0, 7));
	const month = $derived(page.url.searchParams.get('month') ?? thisMonth);
	const todayIso = $derived(isoDate(new Date(), session.tz));

	let view = $state<MonthView | null>(null);
	let weeks = $state<MyWeek[] | null>(null);
	let shiftIds = $state<number[]>([]);
	let error = $state<string | null>(null);

	function nav(params: Record<string, string | null>) {
		const url = new URL(page.url.href);
		for (const [k, v] of Object.entries(params)) {
			if (v === null) url.searchParams.delete(k);
			else url.searchParams.set(k, v);
		}
		goto(url.pathname + url.search, { replace: true, reset: false });
	}

	async function loadMonth(m: string) {
		error = null;
		view = null;
		try {
			view = await get<MonthView>(`/me/attendance?month=${m}`);
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}

	async function loadWeeks() {
		error = null;
		try {
			const first = await get<MyWeek>('/me/schedule');
			const second = await get<MyWeek>(`/me/schedule?start=${addDays(first.start, 7)}`);
			weeks = [first, second];
			shiftIds = (await get<Shift[]>('/shifts').catch(() => [])).map((s) => s.id);
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}

	$effect(() => {
		if (tab === 'history') loadMonth(month);
		else if (!weeks) loadWeeks();
	});

	const short = (iso: string) => formatDate(iso, { year: false });
	const leave = $derived(view ? view.counts.leave + view.counts.permit + view.counts.sick : 0);
</script>

<PageHeader title={t('attendance.title')} />

<div class="content stack page">
	<div class="tabs">
		<SegmentedControl
			label={t('attendance.me.tabs')}
			value={tab}
			options={[
				{ value: 'history', label: t('attendance.me.history') },
				{ value: 'schedule', label: t('attendance.me.schedule') }
			]}
			onchange={(v) => nav({ tab: v === 'schedule' ? 'schedule' : null })}
		/>
	</div>

	{#if error}
		<div class="note" data-tone="red" role="alert">
			<Icon name="alert" size={16} /><span class="spacer">{tError(error)}</span>
			<Button variant="secondary" onclick={() => (tab === 'history' ? loadMonth(month) : loadWeeks())}>{t('common.retry')}</Button>
		</div>
	{/if}

	{#if tab === 'history'}
		<div class="month-nav">
			<Button variant="secondary" size="md" icon="chevronLeft" aria-label={t('attendance.nav.prev_month')} onclick={() => nav({ month: shiftMonth(month, -1) })} />
			<span class="medium month">{formatMonth(month)}</span>
			<Button
				variant="secondary"
				size="md"
				icon="chevronRight"
				aria-label={t('attendance.nav.next_month')}
				disabled={month >= thisMonth}
				onclick={() => nav({ month: shiftMonth(month, 1) })}
			/>
		</div>

		{#if view}
			<div class="summary">
				<div><b>{view.counts.present + view.counts.late}</b><span>{t('attendance.me.sum_present')}</span></div>
				<div><b>{view.counts.late}</b><span>{t('attendance.me.sum_late')}</span></div>
				<div><b>{leave}</b><span>{t('attendance.me.sum_leave')}</span></div>
				<div><b>{view.counts.alfa}</b><span>{t('attendance.me.sum_alfa')}</span></div>
			</div>
			{#if view.days.length}
				<ul class="card list">
					{#each view.days as day (day.date)}
						{@const s = dayStatus(day.status)}
						<li>
							<a class="day" href="/me/attendance/{day.date}">
								<span class="list-main">
									<span class="medium">{formatDate(day.date, { weekday: true, year: false })}</span>
									{#if day.record?.in_at || day.plan.schedule}
										<span class="times">{formatClock(day.record?.in_at, session.tz)} – {formatClock(day.record?.out_at, session.tz)}</span>
									{:else}
										<span class="small muted">{t('attendance.me.not_scheduled')}</span>
									{/if}
								</span>
								{#if day.missing_out}
									<Badge tone="blue" label={t('status.not_clocked_out')} />
								{:else}
									<Badge tone={s.tone} label={t(s.key)} />
								{/if}
								<Icon name="chevronRight" size={14} />
							</a>
						</li>
					{/each}
				</ul>
			{:else}
				<div class="card"><Empty icon="calendar" title={t('attendance.me.empty_month')} /></div>
			{/if}
		{:else if !error}
			<p class="hint">{t('common.loading')}</p>
		{/if}
	{:else if weeks}
		{#each weeks as week, w (week.start)}
			<p class="caption">
				{t(w === 0 ? 'attendance.me.this_week' : 'attendance.me.next_week', { range: shortRange(week.start, addDays(week.start, 6), short) })}
			</p>
			<ul class="card list">
				{#each week.days as day (day.date)}
					<li class="sched" class:today={day.date === todayIso}>
						<span class="d">{t(`weekday_short.${weekday(day.date)}`)} {Number(day.date.slice(8, 10))}</span>
						<span class="chip-cell">
							<span class="shift-chip" style:background={swatch(day.plan, shiftIds)}>
								{day.plan.kind === 'shift' ? day.plan.shift_name : day.plan.kind === 'holiday' ? day.plan.holiday : day.plan.kind === 'off' ? t('attendance.schedule.off') : t('attendance.schedule.default')}
							</span>
						</span>
						<span class="h">{hours(day.plan.schedule, i18n.locale, ' – ')}</span>
					</li>
				{/each}
			</ul>
		{/each}
	{:else if !error}
		<p class="hint">{t('common.loading')}</p>
	{/if}
</div>

<style>
	.page {
		padding: 16px;
		gap: 12px;
	}
	.tabs :global(.segmented) {
		display: flex;
		width: 100%;
	}
	.tabs :global(.segmented button) {
		flex: 1;
		justify-content: center;
		height: 30px;
		font-size: var(--text-14);
	}
	.month-nav {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.month-nav .month {
		flex: 1;
		text-align: center;
	}
	.summary {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-card);
	}
	.summary div {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 10px;
	}
	.summary div + div {
		border-left: 1px solid var(--border-default);
	}
	.summary b {
		font-size: 18px;
		font-weight: var(--weight-medium);
	}
	.summary span {
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.day {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 54px;
		padding: 6px 14px;
		color: inherit;
		text-decoration: none;
	}
	.day :global(svg) {
		color: var(--icon-secondary);
	}
	.times {
		font-family: var(--font-mono);
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
	.caption {
		margin: 0;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
	}
	.sched {
		display: grid;
		grid-template-columns: 1fr 1fr 1fr;
		align-items: center;
		gap: 8px;
		min-height: 38px;
		padding: 0 14px;
	}
	.sched.today {
		background: var(--bg-subtle);
	}
	.sched.today .d {
		font-weight: var(--weight-medium);
		color: var(--text-primary);
	}
	.d {
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.chip-cell {
		text-align: center;
	}
	.shift-chip {
		display: inline-block;
		padding: 2px 8px;
		border-radius: 5px;
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
		color: var(--text-primary);
	}
	.h {
		text-align: right;
		font-family: var(--font-mono);
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
</style>
