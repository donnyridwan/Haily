<!--
  Admin home: today's counters, what needs action, pending requests with quick
  approve/reject, 7-day on-time chart and per-location bars. A brand-new
  business sees the setup checklist instead.
-->
<template>
	<PageHeader :title="t('nav.home')" />
	<div class="flex flex-col gap-3 p-4 md:gap-4 md:p-6">
		<div class="flex min-h-7 items-center gap-2">
			<span class="flex-1 text-sm text-ink-gray-5 md:text-base md:text-ink-gray-7">{{ formatDateLong(now, session.tz) }}</span>
			<Select
				v-if="locations.length > 1"
				v-model="locationId"
				class="w-auto"
				:size="viewport.phone ? 'sm' : 'md'"
				:aria-label="t('common.location')"
				:options="locationOptions"
				:empty-text="t('common.no_results')"
				:placeholder="t('common.all')"
			>
				<template #prefix>
					<Icon name="mapPin" :size="14" class="text-ink-gray-5" />
					<span class="ml-1 text-ink-gray-5 max-md:hidden">{{ t('common.location_filter') }}</span>
				</template>
			</Select>
		</div>

		<Alert v-if="failed" theme="red" :title="t('home.load_failed')" />
		<StatCards :stats="stats" />

		<div v-if="isNew" class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_400px]">
			<SetupChecklist :steps="steps" />
			<div class="flex flex-col gap-4 max-md:hidden">
				<section class="flex min-h-64 flex-col items-center justify-center gap-2.5 rounded-lg border border-outline-gray-2 bg-surface-base px-6 py-7 text-center">
					<span class="grid size-11 place-items-center rounded-lg bg-surface-gray-2 text-ink-gray-7"><Icon name="clock" :size="22" /></span>
					<p class="text-base-medium text-ink-gray-8">{{ t('home.empty_clock_title') }}</p>
					<p class="max-w-xs text-p-sm text-ink-gray-5">{{ t('home.empty_clock_text') }}</p>
					<Button variant="outline" route="/employees" :label="t('home.invite_cta')">
						<template #prefix><Icon name="link" :size="14" /></template>
					</Button>
				</section>
				<section class="flex min-h-64 flex-col items-center justify-center gap-2.5 rounded-lg border border-outline-gray-2 bg-surface-base px-6 py-7 text-center">
					<span class="grid size-11 place-items-center rounded-lg bg-surface-gray-2 text-ink-gray-7"><Icon name="inbox" :size="22" /></span>
					<p class="text-base-medium text-ink-gray-8">{{ t('home.empty_requests_title') }}</p>
					<p class="max-w-xs text-p-sm text-ink-gray-5">{{ t('home.empty_requests_text') }}</p>
				</section>
			</div>
		</div>
		<div v-else class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_400px]">
			<div class="flex min-w-0 flex-col gap-4">
				<ActionList :actions="actions" />
				<div class="max-md:hidden"><PendingCard :rows="inbox?.rows ?? []" :total="pendingTotal" @change="changed" /></div>
			</div>
			<div class="flex min-w-0 flex-col max-md:hidden">
				<WeekChart v-if="days" :bars="bars" :summary="weekSummary" :range="range" :locations="locBars" />
				<section v-else-if="!failed" class="rounded-lg border border-outline-gray-2 p-4 text-p-sm text-ink-gray-5">{{ t('common.loading') }}</section>
			</div>
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Alert, Button, Select } from 'frappe-ui';
import { get, qs } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Icon } from '#lib/components/index.js';
import { addDays, formatDate, formatHM, isoDate, parseDate } from '#lib/format.js';
import ActionList from '#lib/home/ActionList.vue';
import PendingCard from '#lib/home/PendingCard.vue';
import SetupChecklist from '#lib/home/SetupChecklist.vue';
import StatCards from '#lib/home/StatCards.vue';
import { byLocation, daysBetween, earliestStart, flagged, onTime, percent } from '#lib/home/stats.js';
import type { Action, Bar, Daily, Expiring, Inbox, Stat, Step } from '#lib/home/types.js';
import WeekChart from '#lib/home/WeekChart.vue';
import { formatDateLong, formatTime, t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { counts } from '#lib/shell/counts.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

type Location = { id: number; name: string; radius_m: number; employee_count: number };
type Biz = { grace_minutes: number; default_leave_days: number };
type Employee = { id: number; has_password: boolean; is_admin: boolean };
type Outstanding = { asset_id: number; name: string; employee_id: number; employee_name: string };
type Probation = { employee_id: number; name: string; probation_end: string };

const STEP_NUMBER: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };

const now = new Date();
const today = computed(() => isoDate(now, session.tz));
const dates = computed(() => Array.from({ length: 7 }, (_, i) => addDays(today.value, i - 6)));
const locationId = ref('');

// The extra lists are optional: a failed load just leaves their action row out.
const { data: inbox, reload: loadInbox } = useGet<Inbox>('/requests?status=pending&limit=8');
const expiring = useGet<Expiring[]>('/contracts/expiring?days=30').data;
const outstanding = useGet<Outstanding[]>('/assets/outstanding').data;
const probation = useGet<Probation[]>('/employees/probation-ending?days=14').data;
const locationsData = useGet<Location[]>('/locations').data;
const biz = useGet<Biz>('/settings/business').data;
const setup = computed(() => session.info?.setup);
const employees = useGet<Employee[]>(() => (setup.value && !setup.value.complete ? '/employees' : null)).data;
const locations = computed(() => locationsData.value ?? []);
const locationOptions = computed(() => [{ label: t('common.all'), value: '' }, ...locations.value.map((l) => ({ label: l.name, value: String(l.id) }))]);

const days = ref<Daily[] | null>(null);
const failed = ref(false);
let seq = 0;
watch(
	[dates, locationId],
	([list, loc]) => {
		const mine = ++seq;
		failed.value = false;
		Promise.all(list.map((date) => get<Daily>(`/attendance/daily${qs({ date, location_id: loc })}`)))
			.then((d) => mine === seq && (days.value = d))
			.catch(() => mine === seq && (failed.value = true));
	},
	{ immediate: true }
);

const day = computed(() => days.value?.[days.value.length - 1] ?? null);
const pendingTotal = computed(() => (inbox.value ? Object.values(inbox.value.pending).reduce((a, b) => a + b, 0) : 0));
const isNew = computed(() => !!setup.value && !setup.value.complete && !!days.value && !!inbox.value && pendingTotal.value === 0 && days.value.every((d) => d.summary.clocked_in === 0));

const capitalize = (s: string) => s.charAt(0).toLocaleUpperCase() + s.slice(1);
const weekday = (iso: string) => t(`weekday_short.${((parseDate(iso).getUTCDay() + 6) % 7) + 1}`);

const stats = computed((): Stat[] => {
	const s = day.value?.summary;
	const rows = day.value?.rows ?? [];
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
			caption: s?.late && biz.value ? t('home.past_grace', { n: biz.value.grace_minutes }) : '–',
			icon: 'clock',
			tone: 'amber'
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

const actions = computed((): Action[] => {
	const out: Action[] = [];
	const box = inbox.value;
	if (pendingTotal.value && box) {
		const names = [...new Set(box.rows.map((r) => r.employee_name.split(' ')[0]))];
		const first = names.slice(0, 3).join(', ');
		const others = pendingTotal.value - Math.min(3, box.rows.length);
		out.push({
			key: 'pending',
			icon: 'inbox',
			title: t('home.pending_title'),
			sub: others > 0 ? t('home.names_more', { names: first, n: others }) : first,
			count: String(pendingTotal.value),
			href: '/requests',
			phoneOnly: true
		});
	}
	const people = flagged(day.value?.rows ?? []);
	if (people.length) {
		const parts = people.slice(0, 2).map((p) => `${p.name.split(' ')[0]} ${t(`flag.${p.flags[0]}`)}`);
		if (people.length > 2) parts.push(t('home.n_more', { n: people.length - 2 }));
		out.push({ key: 'flagged', icon: 'flag', title: t('home.flagged'), sub: parts.join(' · '), count: String(people.length), href: '/attendance' });
	}
	const contracts = expiring.value ?? [];
	if (contracts.length) {
		const c = contracts[0];
		const n = daysBetween(today.value, c.contract_end);
		const date = formatDate(c.contract_end);
		const sub = n < 0 ? t('home.contract_ended', { name: c.name, date }) : n === 0 ? t('home.contract_today', { name: c.name }) : t('home.contract_ends', { name: c.name, date, n });
		out.push({ key: 'contract', icon: 'file', title: t('home.contract_title'), sub, count: String(contracts.length), href: `/employees/${c.employee_id}` });
	}
	const assets = outstanding.value ?? [];
	if (assets.length) {
		const first = assets[0];
		const items = assets.filter((o) => o.employee_id === first.employee_id).map((o) => o.name);
		out.push({
			key: 'assets',
			icon: 'layers',
			title: t('home.assets_title'),
			sub: t('home.assets_sub', { name: first.employee_name, items: items.join(', ') }),
			count: String(assets.length),
			href: `/employees/${first.employee_id}?tab=assets`
		});
	}
	const ending = probation.value ?? [];
	if (ending.length) {
		const p = ending[0];
		const n = daysBetween(today.value, p.probation_end);
		const sub = n === 0 ? t('home.probation_today', { name: p.name }) : t('home.probation_ends', { name: p.name, date: formatDate(p.probation_end), n });
		out.push({ key: 'probation', icon: 'timer', title: t('home.probation_title'), sub, count: String(ending.length), href: `/employees/${p.employee_id}` });
	}
	const s = setup.value;
	if (s && !s.complete) {
		const todo = s.steps.filter((x) => x.state !== 'done');
		out.push({
			key: 'setup',
			icon: 'settings',
			title: t('home.continue_setup'),
			sub: capitalize(t('home.setup_sub', { steps: todo.map((x) => t(`home.step_${x.key}`)).join(t('home.and')) })),
			count: `${s.done}/${s.total}`,
			href: todo[0] ? `/setup?step=${STEP_NUMBER[todo[0].key] ?? 3}` : '/setup'
		});
	}
	return out;
});

const bars = computed(() =>
	(days.value ?? []).map((d): Bar => {
		const r = onTime(d.rows);
		return { date: d.date, weekday: weekday(d.date), pct: percent(r.onTime, r.expected), today: d.date === today.value };
	})
);
const weekSummary = computed(() => {
	const sum = (days.value ?? []).map((d) => onTime(d.rows)).reduce((a, b) => ({ onTime: a.onTime + b.onTime, expected: a.expected + b.expected }), { onTime: 0, expected: 0 });
	return percent(sum.onTime, sum.expected);
});
const range = computed(() => `${weekday(dates.value[0])} – ${weekday(dates.value[6])}`);
const locBars = computed(() => (locationId.value ? [] : byLocation(day.value?.rows ?? [])));

const steps = computed((): Step[] => {
	const s = setup.value;
	const info = session.info;
	if (!s || !info) return [];
	const first = locations.value[0];
	const staff = (employees.value ?? []).filter((e) => !e.is_admin);
	const invited = staff.filter((e) => !e.has_password).length;
	const sub: Record<string, string> = {
		business: info.business.name,
		admin: info.user.name,
		location: first ? t('home.location_sub', { name: first.name, m: first.radius_m }) : t('home.location_todo'),
		hours: t('home.hours_default'),
		leave: t('home.leave_default', { n: biz.value?.default_leave_days ?? 12 }),
		employees: staff.length ? t('home.employees_sub', { n: staff.length, m: invited }) : t('home.employees_todo')
	};
	return s.steps.map((x) => ({
		key: x.key,
		done: x.state === 'done',
		title: t(`home.step_title_${x.key}`),
		sub: x.state === 'done' && (x.key === 'hours' || x.key === 'leave') ? t('home.step_set') : sub[x.key],
		href: x.key === 'employees' ? '/employees' : STEP_NUMBER[x.key] ? `/setup?step=${STEP_NUMBER[x.key]}` : undefined
	}));
});

function changed() {
	loadInbox();
	counts.load();
}
</script>
