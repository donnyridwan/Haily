<!-- 09.12 one day of my attendance: status, clock-in and clock-out with selfie and place. -->
<template>
	<PageHeader :title="date ? formatDate(date, { weekday: true }) : t('attendance.title')" :back="back" :bell="false" />
	<Page size="narrow" class="min-h-full md:min-h-0">
		<Alert v-if="error" theme="red" :description="tError(error)" />
		<p v-else-if="day === undefined" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<p v-else-if="day === null" class="text-p-sm text-ink-gray-5">{{ t('attendance.me.day_not_found') }}</p>
		<template v-else>
			<div class="flex flex-wrap items-center gap-2">
				<StatusBadge :tone="badge.tone" :label="badge.label" />
				<StatusBadge v-if="day.missing_out" tone="blue" :label="t('status.not_clocked_out')" />
				<span class="flex-1"></span>
				<span class="text-p-sm text-ink-gray-5">{{ shiftLine || day.plan.holiday || t('attendance.me.not_scheduled') }}</span>
			</div>

			<ul class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
				<li v-for="p in punches" :key="p.side" class="flex gap-3 py-3">
					<PhotoThumb v-if="day.record && p.at" :src="`/api/v1/attendance/records/${day.record.id}/photo/${p.side}`" :has="p.hasPhoto" :alt="p.label" compact />
					<span v-else class="grid h-[74px] w-[72px] flex-none place-items-center rounded-4 bg-surface-gray-2 text-ink-gray-5"><Icon name="camera" :size="18" /></span>
					<span class="flex min-w-0 flex-col gap-1">
						<span class="text-p-sm text-ink-gray-5">{{ p.label }}</span>
						<span class="font-mono text-3xl tabular-nums text-ink-gray-9">{{ p.at ? formatClock(p.at, session.tz) : '–' }}</span>
						<span v-if="p.state !== 'empty'" class="inline-flex items-center gap-1.5 text-sm text-ink-gray-7">
							<Icon :name="p.state === 'none' ? 'mapPinOff' : 'mapPin'" :size="13" class="flex-none" :class="PLACE_TONE[p.state]" />
							<span>{{ p.place }}</span>
						</span>
						<span v-else class="text-sm text-ink-gray-5">{{ t('attendance.me.not_punched') }}</span>
					</span>
				</li>
			</ul>

			<Alert v-if="day.record?.corrected" :description="t('attendance.me.corrected')" />
			<Alert :description="canCorrect ? t('requests.correction.hint') : t('attendance.me.retention', { n: today?.rules.photo_retention_days ?? 90 })" />
			<template v-if="canCorrect">
				<span class="flex-1 md:hidden"></span>
				<Button variant="solid" size="lg" class="w-full md:w-auto md:self-start" :route="`/me/attendance/${date}/correct`" :label="t('requests.correction.button')" />
			</template>
		</template>
	</Page>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { Alert, Button } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import PhotoThumb from '#lib/attendance/PhotoThumb.vue';
import { formatMeters, placeState, type PlaceState } from '#lib/attendance/clock.js';
import type { MonthView, Today } from '#lib/attendance/types.js';
import { hours } from '#lib/attendance/week.js';
import { Icon, StatusBadge, dayStatus, type BadgeTone } from '#lib/components/index.js';
import { addDays, formatClock, formatDate, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const PLACE_TONE: Record<PlaceState, string> = { ok: 'text-ink-green-7', outside: 'text-ink-amber-7', none: 'text-ink-red-7', empty: '' };

const route = useRoute();
const date = computed(() => String(route.params.date ?? ''));
const valid = computed(() => /^\d{4}-\d{2}-\d{2}$/.test(date.value));
const { data: month, error } = useGet<MonthView>(() => (valid.value ? `/me/attendance?month=${date.value.slice(0, 7)}` : null));
const { data: today } = useGet<Today>('/me/today');

/** undefined while loading, null when the day is not in the month. */
const day = computed(() => {
	if (!valid.value) return null;
	if (!month.value) return undefined;
	return month.value.days.find((x) => x.date === date.value) ?? null;
});

const badge = computed<{ tone: BadgeTone; label: string }>(() => {
	const d = day.value!;
	if (d.status === 'late' && d.record) return { tone: 'amber', label: t('attendance.detail.late_n', { n: d.record.late_minutes }) };
	const s = dayStatus(d.status);
	return { tone: s.tone, label: t(s.key) };
});
const shiftLine = computed(() => {
	const d = day.value;
	if (!d || !d.plan.schedule) return '';
	const name = d.plan.kind === 'shift' ? (d.plan.shift_name ?? '') : t('attendance.shift.default');
	return t('attendance.me.shift_line', { name, hours: hours(d.plan.schedule, i18n.locale) });
});
const punches = computed(() =>
	(['in', 'out'] as const).map((side) => {
		const rec = day.value?.record;
		const inn = side === 'in';
		const at = (inn ? rec?.in_at : rec?.out_at) ?? null;
		const state = placeState(at, (inn ? rec?.in_flags : rec?.out_flags) ?? '', (inn ? rec?.in_lat : rec?.out_lat) ?? null);
		const distance = formatMeters(inn ? rec?.in_distance_m : rec?.out_distance_m, i18n.locale);
		const place =
			state === 'none'
				? t('attendance.place.none')
				: state === 'outside'
					? t('attendance.place.outside', { distance })
					: t('attendance.place.ok', { place: today.value?.location.name ?? '', distance });
		return { side, at, state, place, label: t(inn ? 'attendance.me.clock_in' : 'attendance.me.clock_out'), hasPhoto: !!(inn ? rec?.has_in_photo : rec?.has_out_photo) };
	})
);
const back = computed(() => `/me/attendance?month=${date.value.slice(0, 7)}`);
// The server has the last word (it checks the same 7-day window with its own clock).
const canCorrect = computed(() => {
	const now = isoDate(new Date(), session.tz);
	return date.value < now && date.value >= addDays(now, -7);
});
</script>
