<!-- Employee attendance: history by month (09.11) and my shift schedule (09.13). -->
<template>
	<PageHeader :title="t('attendance.title')" />
	<div class="flex flex-col gap-3 p-4">
		<TabButtons :model-value="tab" :options="tabs" fluid :aria-label="t('attendance.me.tabs')" @update:model-value="nav({ tab: $event === 'schedule' ? 'schedule' : undefined })" />

		<Alert v-if="error" theme="red" :description="tError(error)" :primary-action="{ label: t('common.retry'), onClick: retry }" />

		<template v-if="tab === 'history'">
			<div class="flex items-center gap-2">
				<Button variant="subtle" size="md" :aria-label="t('attendance.nav.prev_month')" @click="nav({ month: shiftMonth(month, -1) })">
					<template #icon><Icon name="chevronLeft" /></template>
				</Button>
				<span class="flex-1 text-center text-base font-medium text-ink-gray-8">{{ formatMonth(month) }}</span>
				<Button variant="subtle" size="md" :aria-label="t('attendance.nav.next_month')" :disabled="month >= thisMonth" @click="nav({ month: shiftMonth(month, 1) })">
					<template #icon><Icon name="chevronRight" /></template>
				</Button>
			</div>

			<template v-if="view">
				<div class="grid grid-cols-4 divide-x divide-outline-gray-2 rounded-6 border border-outline-gray-2 bg-surface-base">
					<div v-for="s in summary" :key="s.label" class="flex min-w-0 flex-col gap-0.5 p-2.5">
						<span class="text-lg font-medium text-ink-gray-9">{{ s.value }}</span>
						<span class="text-xs text-ink-gray-5">{{ s.label }}</span>
					</div>
				</div>
				<ul v-if="view.days.length" class="divide-y divide-outline-gray-1 overflow-hidden rounded-6 border border-outline-gray-2 bg-surface-base">
					<li v-for="day in view.days" :key="day.date">
						<RouterLink :to="`/me/attendance/${day.date}`" class="flex min-h-[54px] items-center gap-2.5 px-3.5 py-1.5 hover:bg-surface-gray-1">
							<span class="flex min-w-0 flex-1 flex-col">
								<span class="text-base font-medium text-ink-gray-8">{{ formatDate(day.date, { weekday: true, year: false }) }}</span>
								<span v-if="day.record?.in_at || day.plan.schedule" class="font-mono text-xs tabular-nums text-ink-gray-5">
									{{ formatClock(day.record?.in_at, session.tz) }} – {{ formatClock(day.record?.out_at, session.tz) }}
								</span>
								<span v-else class="text-sm text-ink-gray-5">{{ t('attendance.me.not_scheduled') }}</span>
							</span>
							<StatusBadge v-if="day.missing_out" tone="blue" :label="t('status.not_clocked_out')" />
							<StatusBadge v-else :tone="dayStatus(day.status).tone" :label="t(dayStatus(day.status).key)" />
							<Icon name="chevronRight" :size="14" class="text-ink-gray-5" />
						</RouterLink>
					</li>
				</ul>
				<div v-else class="rounded-6 border border-outline-gray-2 bg-surface-base"><Empty icon="calendar" :title="t('attendance.me.empty_month')" /></div>
			</template>
			<p v-else-if="!error" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		</template>

		<template v-else-if="weeks">
			<template v-for="(week, w) in weeks" :key="week.start">
				<p class="text-sm font-medium text-ink-gray-5">
					{{ t(w === 0 ? 'attendance.me.this_week' : 'attendance.me.next_week', { range: shortRange(week.start, addDays(week.start, 6), short) }) }}
				</p>
				<ul class="divide-y divide-outline-gray-1 overflow-hidden rounded-6 border border-outline-gray-2 bg-surface-base">
					<li
						v-for="day in week.days"
						:key="day.date"
						class="grid min-h-[38px] grid-cols-3 items-center gap-2 px-3.5"
						:class="day.date === todayIso ? 'bg-surface-gray-1 font-medium text-ink-gray-8' : 'text-ink-gray-7'"
					>
						<span class="text-sm">{{ t(`weekday_short.${weekday(day.date)}`) }} {{ Number(day.date.slice(8, 10)) }}</span>
						<span class="text-center">
							<span class="inline-block max-w-full truncate rounded-4 px-2 py-0.5 align-middle text-xs font-medium text-ink-gray-8" :class="chip(day.plan)">{{ planName(day.plan) }}</span>
						</span>
						<span class="text-right font-mono text-xs tabular-nums text-ink-gray-5">{{ hours(day.plan.schedule, i18n.locale, ' – ') }}</span>
					</li>
				</ul>
			</template>
		</template>
		<p v-else-if="!error" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	</div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { RouterLink, useRoute, useRouter } from 'vue-router';
import { Alert, Button, TabButtons } from 'frappe-ui';
import { ApiError, get } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import type { MonthView, MyWeek, Plan, Shift } from '#lib/attendance/types.js';
import { hours, shiftMonth, shortRange, weekday } from '#lib/attendance/week.js';
import { Empty, Icon, StatusBadge, dayStatus } from '#lib/components/index.js';
import { addDays, formatClock, formatDate, formatMonth, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
const router = useRouter();
const tab = computed(() => (route.query.tab === 'schedule' ? 'schedule' : 'history'));
const thisMonth = computed(() => isoDate(new Date(), session.tz).slice(0, 7));
const month = computed(() => (typeof route.query.month === 'string' ? route.query.month : thisMonth.value));
const todayIso = computed(() => isoDate(new Date(), session.tz));
const tabs = computed(() => [
	{ value: 'history', label: t('attendance.me.history') },
	{ value: 'schedule', label: t('attendance.me.schedule') }
]);

function nav(params: Record<string, string | undefined>) {
	router.replace({ query: { ...route.query, ...params } });
}

const { data: view, error: monthError, reload } = useGet<MonthView>(() => (tab.value === 'history' ? `/me/attendance?month=${month.value}` : null));

const weeks = ref<MyWeek[] | null>(null);
const shiftIds = ref<number[]>([]);
const weeksError = ref<string | null>(null);
async function loadWeeks() {
	weeksError.value = null;
	try {
		const first = await get<MyWeek>('/me/schedule');
		const second = await get<MyWeek>(`/me/schedule?start=${addDays(first.start, 7)}`);
		weeks.value = [first, second];
		shiftIds.value = (await get<Shift[]>('/shifts').catch(() => [])).map((s) => s.id);
	} catch (e) {
		weeksError.value = e instanceof ApiError ? e.code : 'unknown';
	}
}
watch(tab, (v) => v === 'schedule' && !weeks.value && loadWeeks(), { immediate: true });

const error = computed(() => (tab.value === 'history' ? monthError.value : weeksError.value));
const retry = () => (tab.value === 'history' ? reload() : loadWeeks());

const summary = computed(() => {
	const c = view.value?.counts;
	if (!c) return [];
	return [
		{ value: c.present + c.late, label: t('attendance.me.sum_present') },
		{ value: c.late, label: t('attendance.me.sum_late') },
		{ value: c.leave + c.permit + c.sick, label: t('attendance.me.sum_leave') },
		{ value: c.alfa, label: t('attendance.me.sum_alfa') }
	];
});

const short = (iso: string) => formatDate(iso, { year: false });
const planName = (p: Plan) =>
	p.kind === 'shift' ? p.shift_name : p.kind === 'holiday' ? p.holiday : p.kind === 'off' ? t('attendance.schedule.off') : t('attendance.schedule.default');

/** Shift chip background (decoration only: the chip always shows the name). */
const TINTS = ['bg-surface-violet-2', 'bg-surface-blue-2', 'bg-surface-amber-2', 'bg-surface-green-2', 'bg-surface-red-2', 'bg-surface-teal-2', 'bg-surface-purple-2'];
function chip(p: Plan): string {
	if (p.kind === 'off' || p.kind === 'holiday') return 'bg-surface-gray-2';
	if (p.kind !== 'shift' || p.shift_id === null) return 'bg-surface-gray-1';
	const i = shiftIds.value.indexOf(p.shift_id);
	return TINTS[(i < 0 ? p.shift_id : i) % TINTS.length];
}
</script>
