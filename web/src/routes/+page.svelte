<!--
  Admin home (Figma 02.1; phone 10.1): today's counters, what needs action,
  pending requests with quick approve/reject, 7-day on-time chart, and
  per-location bars. A brand-new business sees the setup checklist (02.2).
-->
<script lang="ts">
	import { get, qs } from '#lib/api/client.js';
	import { Button, Icon } from '#lib/components/index.js';
	import { addDays, formatDate, formatHM, isoDate, parseDate } from '#lib/format.js';
	import ActionList from '#lib/home/ActionList.svelte';
	import PendingCard from '#lib/home/PendingCard.svelte';
	import SetupChecklist from '#lib/home/SetupChecklist.svelte';
	import StatCards from '#lib/home/StatCards.svelte';
	import { byLocation, daysBetween, earliestStart, flagged, onTime, percent } from '#lib/home/stats.js';
	import type { Action, Bar, Daily, Expiring, Inbox, Stat, Step } from '#lib/home/types.js';
	import WeekChart from '#lib/home/WeekChart.svelte';
	import { formatDateLong, formatTime, t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { counts } from '#lib/shell/counts.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	type Location = { id: number; name: string; radius_m: number; employee_count: number };
	type Biz = { grace_minutes: number; default_leave_days: number };
	type Employee = { id: number; has_password: boolean; is_admin: boolean };

	const STEP_NUMBER: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };

	const now = new Date();
	const today = $derived(isoDate(now, session.tz));
	const dates = $derived(Array.from({ length: 7 }, (_, i) => addDays(today, i - 6)));

	let days = $state<Daily[] | null>(null);
	let failed = $state(false);
	let inbox = $state<Inbox | null>(null);
	let expiring = $state<Expiring[]>([]);
	let locations = $state<Location[]>([]);
	let biz = $state<Biz | null>(null);
	let employees = $state<Employee[] | null>(null);
	let locationId = $state('');

	$effect(() => {
		const loc = locationId;
		const list = dates;
		failed = false;
		Promise.all(list.map((date) => get<Daily>(`/attendance/daily${qs({ date, location_id: loc })}`)))
			.then((d) => (days = d))
			.catch(() => (failed = true));
	});

	async function loadInbox() {
		inbox = await get<Inbox>('/requests?status=pending&limit=8').catch(() => null);
	}
	loadInbox();
	get<Expiring[]>('/contracts/expiring?days=30')
		.then((e) => (expiring = e))
		.catch(() => {});
	let outstanding = $state<{ asset_id: number; name: string; employee_id: number; employee_name: string }[]>([]);
	get<typeof outstanding>('/assets/outstanding')
		.then((o) => (outstanding = o))
		.catch(() => {});
	let probation = $state<{ employee_id: number; name: string; probation_end: string }[]>([]);
	get<typeof probation>('/employees/probation-ending?days=14')
		.then((p) => (probation = p))
		.catch(() => {});
	get<Location[]>('/locations')
		.then((l) => (locations = l))
		.catch(() => {});
	get<Biz>('/settings/business')
		.then((b) => (biz = b))
		.catch(() => {});
	$effect(() => {
		if (session.info && !session.info.setup.complete && employees === null)
			get<Employee[]>('/employees')
				.then((e) => (employees = e))
				.catch(() => (employees = []));
	});

	const day = $derived(days?.[days.length - 1] ?? null);
	const pendingTotal = $derived(inbox ? Object.values(inbox.pending).reduce((a, b) => a + b, 0) : 0);
	const setup = $derived(session.info?.setup);
	const isNew = $derived(!!setup && !setup.complete && !!days && !!inbox && pendingTotal === 0 && days.every((d) => d.summary.clocked_in === 0));

	const capitalize = (s: string) => s.charAt(0).toLocaleUpperCase() + s.slice(1);
	const weekday = (iso: string) => t(`weekday_short.${((parseDate(iso).getUTCDay() + 6) % 7) + 1}`);

	const stats = $derived.by((): Stat[] => {
		const s = day?.summary;
		const rows = day?.rows ?? [];
		const start = earliestStart(rows);
		const flags = [...new Set(flagged(rows).flatMap((f) => f.flags))].map((f) => t(`flag.${f}`));
		return [
			{
				label: t('home.clocked_in'),
				value: s ? String(s.clocked_in) : '–',
				total: s ? String(s.total) : undefined,
				caption: s?.clocked_in ? t('home.as_of', { time: formatTime(now, session.tz) }) : t('home.nobody_in'),
				icon: 'circleCheck',
				tone: 'green'
			},
			{
				label: t('home.late'),
				value: s ? String(s.late) : '–',
				caption: s?.late && biz ? t('home.past_grace', { n: biz.grace_minutes }) : '–',
				icon: 'clock',
				tone: 'yellow'
			},
			{
				label: t('home.not_in'),
				value: s ? String(s.not_in) : '–',
				caption: start
					? start.shift
						? t('home.shift_starts', { shift: start.shift, time: formatHM(start.min) })
						: t('home.starts_at', { time: formatHM(start.min) })
					: s?.not_in
						? '–'
						: t('home.after_start'),
				icon: 'circleDash',
				tone: 'red'
			},
			{
				label: t('home.attention'),
				value: s ? String(s.flagged) : '–',
				caption: flags.length ? flags.join(' · ') : '–',
				icon: 'flag',
				tone: 'gray'
			}
		];
	});

	const actions = $derived.by((): Action[] => {
		const out: Action[] = [];
		if (pendingTotal && inbox) {
			const names = [...new Set(inbox.rows.map((r) => r.employee_name.split(' ')[0]))];
			const first = names.slice(0, 3).join(', ');
			const others = pendingTotal - Math.min(3, inbox.rows.length);
			out.push({
				key: 'pending',
				icon: 'inbox',
				title: t('home.pending_title'),
				sub: others > 0 ? t('home.names_more', { names: first, n: others }) : first,
				count: String(pendingTotal),
				href: '/requests',
				phoneOnly: true
			});
		}
		const people = flagged(day?.rows ?? []);
		if (people.length) {
			const parts = people.slice(0, 2).map((p) => `${p.name.split(' ')[0]} ${t(`flag.${p.flags[0]}`)}`);
			if (people.length > 2) parts.push(t('home.n_more', { n: people.length - 2 }));
			out.push({ key: 'flagged', icon: 'flag', title: t('home.flagged'), sub: parts.join(' · '), count: String(people.length), href: '/attendance' });
		}
		if (expiring.length) {
			const c = expiring[0];
			const n = daysBetween(today, c.contract_end);
			const date = formatDate(c.contract_end);
			const sub =
				n < 0
					? t('home.contract_ended', { name: c.name, date })
					: n === 0
						? t('home.contract_today', { name: c.name })
						: t('home.contract_ends', { name: c.name, date, n });
			out.push({ key: 'contract', icon: 'file', title: t('home.contract_title'), sub, count: String(expiring.length), href: `/employees/${c.employee_id}` });
		}
		if (outstanding.length) {
			const first = outstanding[0];
			const items = outstanding.filter((o) => o.employee_id === first.employee_id).map((o) => o.name);
			out.push({ key: 'assets', icon: 'layers', title: t('home.assets_title'), sub: t('home.assets_sub', { name: first.employee_name, items: items.join(', ') }), count: String(outstanding.length), href: `/employees/${first.employee_id}?tab=assets` });
		}
		if (probation.length) {
			const p = probation[0];
			const n = daysBetween(today, p.probation_end);
			const sub = n === 0 ? t('home.probation_today', { name: p.name }) : t('home.probation_ends', { name: p.name, date: formatDate(p.probation_end), n });
			out.push({ key: 'probation', icon: 'timer', title: t('home.probation_title'), sub, count: String(probation.length), href: `/employees/${p.employee_id}` });
		}
		if (setup && !setup.complete) {
			const todo = setup.steps.filter((s) => s.state !== 'done');
			out.push({
				key: 'setup',
				icon: 'settings',
				title: t('home.continue_setup'),
				sub: capitalize(t('home.setup_sub', { steps: todo.map((s) => t(`home.step_${s.key}`)).join(t('home.and')) })),
				count: `${setup.done}/${setup.total}`,
				href: todo[0] ? `/setup?step=${STEP_NUMBER[todo[0].key] ?? 3}` : '/setup'
			});
		}
		return out;
	});

	const bars = $derived(
		(days ?? []).map((d): Bar => {
			const r = onTime(d.rows);
			return { date: d.date, weekday: weekday(d.date), pct: percent(r.onTime, r.expected), today: d.date === today };
		})
	);
	const weekSummary = $derived.by(() => {
		const sum = (days ?? []).map((d) => onTime(d.rows)).reduce((a, b) => ({ onTime: a.onTime + b.onTime, expected: a.expected + b.expected }), { onTime: 0, expected: 0 });
		return percent(sum.onTime, sum.expected);
	});
	const range = $derived(`${weekday(dates[0])} – ${weekday(dates[6])}`);
	const locBars = $derived(locationId ? [] : byLocation(day?.rows ?? []));

	const steps = $derived.by((): Step[] => {
		if (!setup || !session.info) return [];
		const first = locations[0];
		const staff = (employees ?? []).filter((e) => !e.is_admin);
		const invited = staff.filter((e) => !e.has_password).length;
		const sub: Record<string, string> = {
			business: session.info.business.name,
			admin: session.info.user.name,
			location: first ? t('home.location_sub', { name: first.name, m: first.radius_m }) : t('home.location_todo'),
			hours: t('home.hours_default'),
			leave: t('home.leave_default', { n: biz?.default_leave_days ?? 12 }),
			employees: staff.length ? t('home.employees_sub', { n: staff.length, m: invited }) : t('home.employees_todo')
		};
		return setup.steps.map((s) => ({
			key: s.key,
			done: s.state === 'done',
			title: t(`home.step_title_${s.key}`),
			sub: s.state === 'done' && (s.key === 'hours' || s.key === 'leave') ? t('home.step_set') : sub[s.key],
			href: s.key === 'employees' ? '/employees' : STEP_NUMBER[s.key] ? `/setup?step=${STEP_NUMBER[s.key]}` : undefined
		}));
	});

	function changed() {
		loadInbox();
		counts.load();
	}
</script>

<PageHeader title={t('nav.home')} />

<div class="toolbar">
	<span class="date">{formatDateLong(now, session.tz)}</span>
	<span class="spacer"></span>
	{#if locations.length > 1}
		<label class="chip">
			<Icon name="mapPin" size={14} />
			<span class="hide-phone">{t('common.location_filter')}</span>
			<select bind:value={locationId} aria-label={t('common.location')}>
				<option value="">{t('common.all')}</option>
				{#each locations as l (l.id)}<option value={String(l.id)}>{l.name}</option>{/each}
			</select>
		</label>
	{/if}
</div>

<div class="content">
	{#if failed}
		<p class="note" data-tone="red">{t('home.load_failed')}</p>
	{/if}
	<StatCards {stats} />

	{#if isNew}
		<div class="cols">
			<SetupChecklist {steps} />
			<div class="side hide-phone">
				<section class="card empty-card">
					<span class="tile"><Icon name="clock" size={22} /></span>
					<p class="medium">{t('home.empty_clock_title')}</p>
					<p class="text">{t('home.empty_clock_text')}</p>
					<Button variant="secondary" size="md" icon="link" href="/employees">{t('home.invite_cta')}</Button>
				</section>
				<section class="card empty-card">
					<span class="tile"><Icon name="inbox" size={22} /></span>
					<p class="medium">{t('home.empty_requests_title')}</p>
					<p class="text">{t('home.empty_requests_text')}</p>
				</section>
			</div>
		</div>
	{:else}
		<div class="cols">
			<div class="main-col">
				<ActionList {actions} />
				<div class="hide-phone">
					<PendingCard rows={inbox?.rows ?? []} total={pendingTotal} onchange={changed} />
				</div>
			</div>
			<div class="side hide-phone">
				{#if days}
					<WeekChart {bars} summary={weekSummary} {range} locations={locBars} />
				{:else if !failed}
					<section class="card card-pad"><p class="hint">{t('common.loading')}</p></section>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	.date {
		color: var(--text-body);
	}
	.cols {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 420px;
		gap: 16px;
		align-items: stretch;
	}
	.main-col,
	.side {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
	}
	.empty-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		min-height: 260px;
		padding: 28px 24px;
		text-align: center;
	}
	.empty-card p {
		margin: 0;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 44px;
		height: 44px;
		border-radius: 12px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.text {
		font-size: var(--text-13);
		color: var(--text-secondary);
		max-width: 320px;
	}
	@media (max-width: 1100px) {
		.cols {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	@media (max-width: 760px) {
		.toolbar {
			min-height: 0;
			border-bottom: 0;
			padding-bottom: 0;
		}
		.date {
			font-size: var(--text-13);
			color: var(--text-secondary);
		}
		/* Figma 10.1: small "Semua" location chip. */
		.toolbar .chip {
			height: 22px;
			padding: 0 7px;
			font-size: var(--text-12);
		}
		.toolbar .chip :global(svg) {
			width: 12px;
			height: 12px;
		}
		.content {
			gap: 12px;
		}
	}
</style>
