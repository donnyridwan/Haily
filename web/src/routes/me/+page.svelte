<!-- Employee home (09.03–09.05): server clock, today's shift, clock button, leave, latest request, announcements. -->
<script lang="ts">
	import type { MySurvey } from '#lib/surveys/types.js';
	let surveys = $state<MySurvey[]>([]);
	import { onMount } from 'svelte';
	import { ApiError, get } from '#lib/api/client.js';
	import { Badge, Button, Icon, dayStatus, requestTone } from '#lib/components/index.js';
	import { addDays, formatAge, formatClock, formatDate, isoDate } from '#lib/format.js';
	import { formatTime, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import { flagList, formatMeters, getPosition, placeCheck } from '#lib/attendance/clock.js';
	import { ServerClock } from '#lib/attendance/server-clock.svelte.js';
	import { hours, shortRange } from '#lib/attendance/week.js';
	import type { MyWeek, Plan, Today } from '#lib/attendance/types.js';

	type Req = { id: number; kind: string; status: string; start_date: string; end_date: string; created_at: string };
	type Announcement = { id: number; title: string; body: string; created_at: string; read: boolean };

	const clock = new ServerClock();
	let today = $state<Today | null>(null);
	let error = $state<string | null>(null);
	let balance = $state<number | null>(null);
	let latest = $state<Req | null | undefined>(undefined);
	let news = $state<{ rows: Announcement[]; unread: number } | null>(null);
	let tomorrow = $state<Plan | null>(null);
	let here = $state<{ distance: number; inside: boolean } | null>(null);

	const tz = $derived(today?.timezone ?? session.tz);
	const firstName = $derived((session.user?.name ?? '').split(' ')[0]);

	async function loadToday() {
		error = null;
		try {
			const sent = Date.now();
			const data = await get<Today>('/me/today');
			clock.sync(data.server_time, sent);
			today = data;
			if (data.next_action === 'done') loadTomorrow(data);
			else checkPlace(data);
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}

	async function loadTomorrow(data: Today) {
		const day = addDays(isoDate(clock.now, data.timezone), 1);
		try {
			const week = await get<MyWeek>(`/me/schedule?start=${day}`);
			tomorrow = week.days.find((d) => d.date === day)?.plan ?? null;
		} catch {
			tomorrow = null;
		}
	}

	/** Show the distance only when location access was already given: never prompt on the home screen. */
	async function checkPlace(data: Today) {
		try {
			const perm = await navigator.permissions?.query({ name: 'geolocation' });
			if (perm?.state !== 'granted') return;
			const pos = await getPosition(10000);
			if (pos.ok) here = placeCheck(pos.fix, data.location);
		} catch {
			// Permissions API not available: keep the plain location strip.
		}
	}

	onMount(() => {
		loadToday();
		get<{ balance: { remaining: number } }>('/me/leave-balance')
			.then((r) => (balance = r.balance.remaining))
			.catch(() => (balance = null));
		get<Req[]>('/me/requests?limit=20')
			.then((rows) => (latest = rows.slice().sort((a, b) => b.created_at.localeCompare(a.created_at) || b.id - a.id)[0] ?? null))
			.catch(() => (latest = null));
		get<{ rows: Announcement[]; unread: number }>('/announcements')
			.then((r) => (news = r))
			.catch(() => (news = null));
		get<MySurvey[]>('/surveys?mine=1')
			.then((r) => (surveys = r.filter((x) => !x.answered)))
			.catch(() => (surveys = []));
		const stop = clock.start();
		// Re-sync when the phone wakes up: timers pause in the background.
		const onVisible = () => document.visibilityState === 'visible' && loadToday();
		document.addEventListener('visibilitychange', onVisible);
		return () => {
			stop();
			document.removeEventListener('visibilitychange', onVisible);
		};
	});

	const badge = $derived.by(() => {
		if (!today) return null;
		const rec = today.record;
		if (today.next_action === 'done') return { tone: 'green' as const, label: t('me_home.done') };
		if (today.next_action === 'out' && rec?.in_at) {
			const time = formatClock(rec.in_at, tz);
			return rec.late_minutes > 0
				? { tone: 'yellow' as const, label: t('me_home.late_in', { time }) }
				: { tone: 'green' as const, label: t('me_home.present_in', { time }) };
		}
		const s = dayStatus(today.status);
		return { tone: s.tone, label: t(s.key) };
	});

	const placeFlag = $derived.by(() => {
		const rec = today?.record;
		if (!rec) return 'no_location';
		const flags = [...flagList(rec.in_flags), ...flagList(rec.out_flags)];
		if (flags.includes('no_location')) return 'no_location';
		return flags.includes('outside') ? 'off_site' : 'on_site';
	});

	const shiftLabel = (plan: Plan) =>
		plan.kind === 'shift' ? t('me_home.shift_named', { name: plan.shift_name ?? '' }) : plan.kind === 'default' ? t('me_home.work_hours') : (plan.holiday ?? t('me_home.day_off'));
	const short = (iso: string) => formatDate(iso, { year: false });
</script>

<PageHeader title={firstName ? t('me_home.greeting', { name: firstName }) : t('nav.home')} />

<div class="content stack home">
	{#if error}
		<div class="note" data-tone="red" role="alert">
			<Icon name="alert" size={16} />
			<span class="spacer">{tError(error)}</span>
			<Button variant="secondary" onclick={loadToday}>{t('common.retry')}</Button>
		</div>
	{:else if !today}
		<div class="card att skeleton" aria-busy="true"><span class="hint">{t('common.loading')}</span></div>
	{:else}
		{@const plan = today.plan}
		{@const rec = today.record}
		<section class="card att" aria-label={t('nav.attendance')}>
			<div class="top">
				<Icon name="calendar" size={14} />
				<span class="hint">{formatDate(isoDate(clock.now, tz), { weekday: true })}</span>
				<span class="spacer"></span>
				{#if badge}<Badge tone={badge.tone} label={badge.label} />{/if}
			</div>
			<div class="clock-row">
				<span class="big" aria-live="off">{today.next_action === 'done' && rec?.out_at ? formatClock(rec.out_at, tz) : formatTime(clock.now, tz)}</span>
				<span class="shift">
					<span class="medium">{shiftLabel(plan)}</span>
					{#if plan.schedule}<span class="muted">{hours(plan.schedule, i18n.locale, ' – ')}</span>{/if}
				</span>
			</div>
			{#if today.next_action === 'done' && rec}
				<div class="recap">
					<div><span>{t('me_home.recap_in')}</span><b>{formatClock(rec.in_at, tz)}</b></div>
					<div><span>{t('me_home.recap_out')}</span><b>{formatClock(rec.out_at, tz)}</b></div>
					<div><span>{t('me_home.recap_place')}</span><b>{t(`me_home.${placeFlag}`)}</b></div>
				</div>
				<p class="hint thanks">
					{t('me_home.thanks')}
					{#if tomorrow}
						{tomorrow.kind === 'off'
							? t('me_home.tomorrow_off')
							: t('me_home.tomorrow_shift', {
									shift: `${tomorrow.kind === 'shift' ? (tomorrow.shift_name ?? '') : t('me_home.work_hours')} ${hours(tomorrow.schedule, i18n.locale)}`
								})}
					{/if}
				</p>
			{:else}
				<div class="strip" data-out={here && !here.inside ? 'true' : undefined}>
					<Icon name="mapPin" size={16} />
					<span class="ellipsis spacer">
						{#if here}
							{t(here.inside ? 'me_home.inside' : 'me_home.outside', { place: today.location.name })}
						{:else}
							{t('me_home.place', { place: today.location.name })}
						{/if}
					</span>
					<span class="mono">{here ? formatMeters(here.distance, i18n.locale) : t('me_home.radius', { n: today.location.radius_m })}</span>
				</div>
				<Button size="lg" full href="/me/clock">{t(today.next_action === 'out' ? 'me_home.clock_out' : 'me_home.clock_in')}</Button>
			{/if}
		</section>
		{#if today.yesterday_missing_out}
			<div class="note" data-tone="blue"><Icon name="info" size={16} /><span>{t('me_home.missing_out')}</span></div>
		{/if}
	{/if}

	<div class="summary">
		<a class="card mini" href="/me/requests">
			<span class="hint">{t('me_home.leave_balance')}</span>
			<span class="value-row"><span class="value">{balance ?? '–'}</span><span class="hint">{t('me_home.days_unit')}</span></span>
		</a>
		<a class="card mini" href={latest ? `/me/requests/${latest.id}` : '/me/requests'}>
			<span class="hint">{t('me_home.latest_request')}</span>
			{#if latest}
				<span class="medium small-13 ellipsis"
					>{t('me_home.request_title', { kind: t(`request_kind.${latest.kind}`), range: shortRange(latest.start_date, latest.end_date, short) })}</span
				>
				<Badge tone={requestTone(latest.status)} label={t(`status.${latest.status}`)} />
			{:else if latest === null}
				<span class="small-13 muted">{t('me_home.no_request')}</span>
			{/if}
		</a>
	</div>

	{#each surveys as sv (sv.id)}
		<a class="card survey" href="/me/surveys/{sv.id}">
			<span class="sv-icon"><Icon name="message" size={16} /></span>
			<span class="sv-main">
				<span class="medium ellipsis">{t('surveys.card_title', { title: sv.title })}</span>
				<span class="small muted">{t('surveys.card_sub', { n: sv.question_count })}</span>
			</span>
			<span class="small medium">{t('surveys.card_go')}</span>
			<Icon name="chevronRight" size={14} />
		</a>
	{/each}

	<div class="section-title">
		<h2>{t('me_home.announcements')}</h2>
		{#if news?.unread}<span class="count">{t('me_home.new_count', { n: news.unread })}</span>{/if}
		<span class="spacer"></span>
		<a class="see-all" href="/me/info">{t('me_home.all')}<Icon name="chevronRight" size={14} /></a>
	</div>
	<div class="card">
		{#if news && news.rows.length}
			<ul class="list">
				{#each news.rows.slice(0, 3) as a (a.id)}
					<li>
						<a class="ann" href="/me/info/{a.id}">
							<span class="ann-icon"><Icon name="megaphone" size={14} /></span>
							<span class="list-main">
								<span class="ann-top">
									{#if !a.read}<span class="unread" title={t('me_home.unread')}></span>{/if}
									<span class="ellipsis spacer" class:medium={!a.read}>{a.title}</span>
									<span class="small muted">{formatAge(a.created_at, tz)}</span>
								</span>
								<span class="ann-body">{a.body}</span>
							</span>
						</a>
					</li>
				{/each}
			</ul>
		{:else if news}
			<p class="hint pad">{t('me_home.no_announcements')}</p>
		{:else}
			<p class="hint pad">{t('common.loading')}</p>
		{/if}
	</div>
</div>

<style>
	.home {
		padding: 16px;
		gap: 12px;
	}
	.att {
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 14px;
		box-shadow: var(--shadow-xs);
	}
	.skeleton {
		min-height: 200px;
		align-items: center;
		justify-content: center;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--icon-secondary);
	}
	.clock-row {
		display: flex;
		align-items: flex-end;
		gap: 10px;
	}
	.big {
		font-size: 44px;
		line-height: 1;
		font-weight: var(--weight-medium);
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
	}
	.shift {
		display: flex;
		flex-direction: column;
		padding-bottom: 2px;
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.strip {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 40px;
		padding: 0 12px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.strip[data-out] {
		background: var(--status-yellow-bg);
	}
	.strip span {
		color: var(--text-primary);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-secondary) !important;
	}
	.recap {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.recap div {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 8px 10px;
	}
	.recap div + div {
		border-left: 1px solid var(--border-default);
	}
	.recap span {
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.recap b {
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
	}
	.thanks {
		margin: 0;
	}
	.summary {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.mini {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px;
		color: inherit;
		text-decoration: none;
		min-width: 0;
	}
	.value-row {
		display: flex;
		align-items: baseline;
		gap: 4px;
	}
	.value {
		font-size: var(--text-24);
		line-height: var(--lh-24);
		font-weight: var(--weight-medium);
	}
	.small-13 {
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.section-title {
		display: flex;
		align-items: center;
		gap: 6px;
		padding-top: 4px;
	}
	.section-title h2 {
		margin: 0;
		font-size: 16px;
		font-weight: var(--weight-medium);
	}
	.see-all {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-primary);
		text-decoration: none;
	}
	.ann {
		display: flex;
		gap: 10px;
		padding: 12px;
		color: inherit;
		text-decoration: none;
	}
	.ann-icon {
		display: grid;
		place-items: center;
		flex: none;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.ann-top {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}
	.unread {
		flex: none;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--chart-line);
	}
	.ann-body {
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-body);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pad {
		margin: 0;
		padding: 14px;
	}
	.survey {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		color: inherit;
		text-decoration: none;
	}
	.sv-icon {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		flex: none;
		border-radius: var(--radius-sm);
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.sv-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
</style>
