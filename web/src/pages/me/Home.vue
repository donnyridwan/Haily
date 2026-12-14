<!-- Employee home (09.03–09.05): server clock, today's shift, clock button, leave, latest request, surveys, announcements. -->
<template>
	<PageHeader :title="firstName ? t('me_home.greeting', { name: firstName }) : t('nav.home')" />
	<Page size="narrow">
		<Alert v-if="error" theme="red" :description="tError(error)" :primary-action="{ label: t('common.retry'), onClick: loadToday }" />
		<div v-else-if="!today" class="grid min-h-[200px] place-items-center rounded-6 border border-outline-gray-2 bg-surface-base" aria-busy="true">
			<span class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</span>
		</div>
		<template v-else>
			<section class="flex flex-col gap-3.5 rounded-6 border border-outline-gray-2 bg-surface-base p-4" :aria-label="t('nav.attendance')">
				<div class="flex items-center gap-1.5 text-ink-gray-5">
					<Icon name="calendar" :size="14" />
					<span class="flex-1 text-sm">{{ formatDate(isoDate(clock.now, tz), { weekday: true }) }}</span>
					<StatusBadge v-if="badge" :tone="badge.tone" :label="badge.label" />
				</div>
				<div class="flex items-end gap-2.5">
					<span class="text-9xl font-medium leading-none tracking-tight tabular-nums text-ink-gray-9" aria-live="off">{{
						today.next_action === 'done' && rec?.out_at ? formatClock(rec.out_at, tz) : formatTime(clock.now, tz)
					}}</span>
					<span class="flex min-w-0 flex-col pb-0.5 text-sm">
						<span class="font-medium text-ink-gray-8">{{ shiftLabel(today.plan) }}</span>
						<span v-if="today.plan.schedule" class="text-ink-gray-5">{{ hours(today.plan.schedule, i18n.locale, ' – ') }}</span>
					</span>
				</div>
				<template v-if="today.next_action === 'done' && rec">
					<div class="grid grid-cols-3 divide-x divide-outline-gray-2 rounded-4 border border-outline-gray-2">
						<div v-for="cell in recap" :key="cell.label" class="flex flex-col gap-0.5 px-2.5 py-2">
							<span class="text-xs text-ink-gray-5">{{ cell.label }}</span>
							<span class="text-sm font-medium text-ink-gray-8">{{ cell.value }}</span>
						</div>
					</div>
					<p class="text-p-sm text-ink-gray-5">
						{{ t('me_home.thanks') }}
						<template v-if="tomorrow">{{ tomorrowText(tomorrow) }}</template>
					</p>
				</template>
				<template v-else>
					<div class="flex h-10 items-center gap-2 rounded-4 px-3 text-ink-gray-8" :class="here && !here.inside ? 'bg-surface-amber-2' : 'bg-surface-gray-2'">
						<Icon name="mapPin" :size="16" />
						<span class="min-w-0 flex-1 truncate text-sm">
							{{ here ? t(here.inside ? 'me_home.inside' : 'me_home.outside', { place: today.location.name }) : t('me_home.place', { place: today.location.name }) }}
						</span>
						<span class="font-mono text-xs text-ink-gray-5">{{ here ? formatMeters(here.distance, i18n.locale) : t('me_home.radius', { n: today.location.radius_m }) }}</span>
					</div>
					<Button variant="solid" size="lg" class="w-full" route="/me/clock" :label="t(today.next_action === 'out' ? 'me_home.clock_out' : 'me_home.clock_in')" />
				</template>
			</section>
			<Alert v-if="today.yesterday_missing_out" theme="blue" :description="t('me_home.missing_out')" />
		</template>

		<ul class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li>
				<RouterLink to="/me/requests" :class="ROW">
					<span :class="ICON"><Icon name="calendar" :size="16" /></span>
					<span class="min-w-0 flex-1 text-base text-ink-gray-8">{{ t('me_home.leave_balance') }}</span>
					<span class="text-base font-medium text-ink-gray-9">{{ balance?.balance.remaining ?? '–' }}</span>
					<span class="text-sm text-ink-gray-5">{{ t('me_home.days_unit') }}</span>
					<Icon name="chevronRight" :size="14" class="flex-none text-ink-gray-5" />
				</RouterLink>
			</li>
			<li>
				<RouterLink :to="latest ? `/me/requests/${latest.id}` : '/me/requests'" :class="ROW">
					<span :class="ICON"><Icon name="inbox" :size="16" /></span>
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="text-sm text-ink-gray-5">{{ t('me_home.latest_request') }}</span>
						<span v-if="latest" class="truncate text-base font-medium text-ink-gray-8">{{
							t('me_home.request_title', { kind: t(`request_kind.${latest.kind}`), range: shortRange(latest.start_date, latest.end_date, short) })
						}}</span>
						<span v-else-if="requests || requestsError" class="text-base text-ink-gray-7">{{ t('me_home.no_request') }}</span>
					</span>
					<StatusBadge v-if="latest" :tone="requestTone(latest.status)" :label="t(`status.${latest.status}`)" />
					<Icon name="chevronRight" :size="14" class="flex-none text-ink-gray-5" />
				</RouterLink>
			</li>
			<li v-for="sv in surveys" :key="sv.id">
				<RouterLink :to="`/me/surveys/${sv.id}`" :class="ROW">
					<span :class="ICON"><Icon name="message" :size="16" /></span>
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="truncate text-base font-medium text-ink-gray-8">{{ t('surveys.card_title', { title: sv.title }) }}</span>
						<span class="text-sm text-ink-gray-5">{{ t('surveys.card_sub', { n: sv.question_count }) }}</span>
					</span>
					<span class="text-sm font-medium text-ink-gray-8">{{ t('surveys.card_go') }}</span>
					<Icon name="chevronRight" :size="14" class="flex-none text-ink-gray-5" />
				</RouterLink>
			</li>
		</ul>

		<Section :title="t('me_home.announcements')">
			<template #actions>
				<Badge v-if="news?.unread" theme="blue" :label="t('me_home.new_count', { n: news.unread })" />
				<RouterLink to="/me/info" class="inline-flex items-center gap-0.5 text-sm font-medium text-ink-gray-8">
					{{ t('me_home.all') }}<Icon name="chevronRight" :size="14" />
				</RouterLink>
			</template>
			<ul v-if="news?.rows.length" class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
				<li v-for="a in news.rows.slice(0, 3)" :key="a.id">
					<RouterLink :to="`/me/info/${a.id}`" :class="[ROW, 'items-start']">
						<span :class="ICON"><Icon name="megaphone" :size="14" /></span>
						<span class="flex min-w-0 flex-1 flex-col gap-0.5">
							<span class="flex min-w-0 items-center gap-1.5">
								<span v-if="!a.read" class="size-[7px] flex-none rounded-full bg-surface-blue-6" :title="t('me_home.unread')"></span>
								<span class="min-w-0 flex-1 truncate text-base text-ink-gray-8" :class="!a.read && 'font-medium'">{{ a.title }}</span>
								<span class="flex-none text-sm text-ink-gray-5">{{ formatAge(a.created_at, tz) }}</span>
							</span>
							<span class="line-clamp-2 text-sm text-ink-gray-7">{{ a.body }}</span>
						</span>
					</RouterLink>
				</li>
			</ul>
			<p v-else class="text-p-sm text-ink-gray-5">{{ t(news ? 'me_home.no_announcements' : 'common.loading') }}</p>
		</Section>
	</Page>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import { RouterLink } from 'vue-router';
import { Alert, Badge, Button } from 'frappe-ui';
import { ApiError, get } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { flagList, formatMeters, getPosition, placeCheck } from '#lib/attendance/clock.js';
import { ServerClock } from '#lib/attendance/server-clock.js';
import type { MyWeek, Plan, Today } from '#lib/attendance/types.js';
import { hours, shortRange } from '#lib/attendance/week.js';
import { Icon, StatusBadge, dayStatus, requestTone, type BadgeTone } from '#lib/components/index.js';
import { addDays, formatAge, formatClock, formatDate, isoDate } from '#lib/format.js';
import { formatTime, i18n, t, tError } from '#lib/i18n/index.js';
import { Page, Section } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import type { MySurvey } from '#lib/surveys/types.js';

type Req = { id: number; kind: string; status: string; start_date: string; end_date: string; created_at: string };
// Rows bleed 8px past the column so the hover background does not touch the text.
const ROW = '-mx-2 flex items-center gap-3 rounded-4 px-2 py-3 hover:bg-surface-gray-1';
const ICON = 'grid size-7 flex-none place-items-center rounded-4 bg-surface-gray-2 text-ink-gray-7';

type Announcement = { id: number; title: string; body: string; created_at: string; read: boolean };

const clock = reactive(new ServerClock());
const today = ref<Today | null>(null);
const error = ref<string | null>(null);
const tomorrow = ref<Plan | null>(null);
const here = ref<{ distance: number; inside: boolean } | null>(null);

const { data: balance } = useGet<{ balance: { remaining: number } }>('/me/leave-balance');
const { data: requests, error: requestsError } = useGet<Req[]>('/me/requests?limit=20');
const { data: news } = useGet<{ rows: Announcement[]; unread: number }>('/announcements');
const { data: allSurveys } = useGet<MySurvey[]>('/surveys?mine=1');

const tz = computed(() => today.value?.timezone ?? session.tz);
const rec = computed(() => today.value?.record ?? null);
const firstName = computed(() => (session.user?.name ?? '').split(' ')[0]);
const latest = computed(() => [...(requests.value ?? [])].sort((a, b) => b.created_at.localeCompare(a.created_at) || b.id - a.id)[0] ?? null);
const surveys = computed(() => (allSurveys.value ?? []).filter((s) => !s.answered));

async function loadToday() {
	error.value = null;
	try {
		const sent = Date.now();
		const data = await get<Today>('/me/today');
		clock.sync(data.server_time, sent);
		today.value = data;
		if (data.next_action === 'done') loadTomorrow(data);
		else checkPlace(data);
	} catch (e) {
		error.value = e instanceof ApiError ? e.code : 'unknown';
	}
}

async function loadTomorrow(data: Today) {
	const day = addDays(isoDate(clock.now, data.timezone), 1);
	try {
		const week = await get<MyWeek>(`/me/schedule?start=${day}`);
		tomorrow.value = week.days.find((d) => d.date === day)?.plan ?? null;
	} catch {
		tomorrow.value = null;
	}
}

/** Show the distance only when location access was already given: never prompt on the home screen. */
async function checkPlace(data: Today) {
	try {
		const perm = await navigator.permissions?.query({ name: 'geolocation' });
		if (perm?.state !== 'granted') return;
		const pos = await getPosition(10000);
		if (pos.ok) here.value = placeCheck(pos.fix, data.location);
	} catch {
		// Permissions API not available: keep the plain location strip.
	}
}

// Re-sync when the phone wakes up: timers pause in the background.
const onVisible = () => document.visibilityState === 'visible' && loadToday();
let stop = () => {};
onMounted(() => {
	loadToday();
	stop = clock.start();
	document.addEventListener('visibilitychange', onVisible);
});
onBeforeUnmount(() => {
	stop();
	document.removeEventListener('visibilitychange', onVisible);
});

const badge = computed<{ tone: BadgeTone; label: string } | null>(() => {
	const d = today.value;
	if (!d) return null;
	if (d.next_action === 'done') return { tone: 'green', label: t('me_home.done') };
	if (d.next_action === 'out' && d.record?.in_at) {
		const time = formatClock(d.record.in_at, tz.value);
		return d.record.late_minutes > 0 ? { tone: 'amber', label: t('me_home.late_in', { time }) } : { tone: 'green', label: t('me_home.present_in', { time }) };
	}
	const s = dayStatus(d.status);
	return { tone: s.tone, label: t(s.key) };
});

const placeFlag = computed(() => {
	const r = rec.value;
	if (!r) return 'no_location';
	const flags = [...flagList(r.in_flags), ...flagList(r.out_flags)];
	if (flags.includes('no_location')) return 'no_location';
	return flags.includes('outside') ? 'off_site' : 'on_site';
});

const recap = computed(() => [
	{ label: t('me_home.recap_in'), value: formatClock(rec.value?.in_at, tz.value) },
	{ label: t('me_home.recap_out'), value: formatClock(rec.value?.out_at, tz.value) },
	{ label: t('me_home.recap_place'), value: t(`me_home.${placeFlag.value}`) }
]);

const shiftLabel = (plan: Plan) =>
	plan.kind === 'shift' ? t('me_home.shift_named', { name: plan.shift_name ?? '' }) : plan.kind === 'default' ? t('me_home.work_hours') : (plan.holiday ?? t('me_home.day_off'));
const tomorrowText = (p: Plan) =>
	p.kind === 'off'
		? t('me_home.tomorrow_off')
		: t('me_home.tomorrow_shift', { shift: `${p.kind === 'shift' ? (p.shift_name ?? '') : t('me_home.work_hours')} ${hours(p.schedule, i18n.locale)}` });
const short = (iso: string) => formatDate(iso, { year: false });
</script>
