<!--
  04.2 One employee's day. Laptop: right-hand pane beside the list (`inline`, with a close
  button); phone: the body of a Modal opened by the daily view.
-->
<template>
	<section class="flex min-w-0 flex-col" :aria-label="`${entry.row.name} · ${formatDate(entry.date, { weekday: true })}`">
		<header :class="['flex flex-wrap items-center gap-2.5', inline && 'min-h-16 border-b border-outline-gray-2 px-6 py-3']">
			<div class="flex min-w-0 flex-1 items-center gap-2.5" :class="!inline && 'basis-full'">
				<Avatar :name="entry.row.name" :src="photo(entry.row)" size="lg" />
				<span class="flex min-w-0 flex-col">
					<span class="truncate text-base-medium text-ink-gray-8">{{ entry.row.name }}{{ entry.row.position ? ` · ${entry.row.position}` : '' }}</span>
					<span class="truncate text-p-sm text-ink-gray-5">{{ t('attendance.detail.sub', { place: entry.row.location_name, shift: planLabel(entry.plan, true) }) }}</span>
				</span>
			</div>
			<Button :route="`/employees/${entry.row.employee_id}`" :label="t('attendance.detail.profile')">
				<template #prefix><Icon name="user" :size="14" /></template>
			</Button>
			<Button variant="solid" :label="t('attendance.menu.correct')" @click="emit('correct')">
				<template #prefix><Icon name="edit" :size="14" /></template>
			</Button>
			<Button v-if="canMark" variant="solid" theme="red" :label="t('attendance.menu.mark_alfa')" @click="emit('alfa', false)">
				<template #prefix><Icon name="flag" :size="14" /></template>
			</Button>
			<Button v-else-if="rec?.unexcused" :label="t('attendance.menu.unmark_alfa')" @click="emit('alfa', true)">
				<template #prefix><Icon name="flag" :size="14" /></template>
			</Button>
			<Button v-if="inline" variant="ghost" :aria-label="t('common.close')" @click="emit('close')">
				<template #icon><Icon name="x" /></template>
			</Button>
		</header>

		<div :class="['flex flex-col gap-4', inline ? 'px-6 pb-6 pt-5' : 'pt-4']">
			<div class="flex flex-wrap items-center gap-2">
				<StatusBadge :tone="status.tone" :label="status.label" />
				<StatusBadge v-if="rec?.corrected" :label="t('attendance.filter.corrected')" />
				<StatusBadge v-if="rec && rec.early_minutes > 0" tone="amber" :label="t('attendance.detail.early_n', { n: rec.early_minutes })" />
				<StatusBadge
					v-for="f in flags"
					:key="f"
					:tone="f === 'no_location' || f === 'mock' ? 'red' : 'amber'"
					:label="f === 'outside' ? t('attendance.place.outside_short') : t(`flag.${f}`)"
				/>
				<span class="flex-1"></span>
				<span v-if="rec?.in_at" class="text-p-sm text-ink-gray-5">
					{{ rec.out_at ? t('attendance.detail.out_at', { time: formatClock(rec.out_at, tz) }) : t('attendance.detail.out_none') }}
				</span>
			</div>

			<template v-if="rec?.in_at">
				<div :class="['flex gap-3', inline ? 'flex-row' : 'flex-col']">
					<div :class="inline ? 'flex gap-3' : 'grid grid-cols-2 gap-3'">
						<PhotoThumb
							v-for="p in photos"
							:key="p.kind"
							:src="`/api/v1/attendance/records/${rec.id}/photo/${p.kind}`"
							:has="p.has"
							:alt="p.caption"
							:width="inline ? 210 : '100%'"
							:height="inline ? 250 : 220"
						>
							<span class="absolute bottom-2 left-2 rounded bg-surface-base px-2 py-1 text-xs font-medium text-ink-gray-8">{{ p.caption }}</span>
						</PhotoThumb>
					</div>
					<div v-if="map" class="relative min-w-0 flex-1">
						<MapView :lat="map.lat" :lng="map.lng" :radius="map.radius" :height="inline ? 250 : 200" :zoom="(rec.in_distance_m ?? 0) > 250 ? 15 : 16" :pins="map.pins" />
						<span
							v-if="rec.in_distance_m !== null"
							class="absolute left-2.5 top-2.5 inline-flex items-center gap-1.5 rounded border border-outline-gray-2 bg-surface-base px-2 py-1 text-xs font-medium text-ink-gray-8"
						>
							<i :class="['size-[7px] rounded-sm', outside ? 'bg-surface-red-6' : 'bg-surface-green-6']"></i>
							{{ t('attendance.detail.map_label', { distance: formatMeters(rec.in_distance_m, i18n.locale), place: map.name }) }}
						</span>
					</div>
				</div>
				<dl :class="['grid gap-x-4 gap-y-2.5 text-base', inline ? 'grid-cols-[150px_1fr]' : 'grid-cols-[120px_1fr]']">
					<template v-for="row in kv" :key="row.label">
						<dt class="text-ink-gray-5">{{ row.label }}</dt>
						<dd class="min-w-0 break-words text-ink-gray-8">{{ row.value }}</dd>
					</template>
				</dl>
			</template>
			<p v-else class="text-p-sm text-ink-gray-5">{{ t('attendance.detail.no_record') }}</p>

			<section v-if="detail?.corrections.length" class="flex flex-col gap-2">
				<h3 class="text-base-medium text-ink-gray-8">{{ t('attendance.detail.corrections') }}</h3>
				<ul class="divide-y divide-outline-gray-1 rounded-lg border border-outline-gray-2">
					<li v-for="c in detail.corrections" :key="c.id" class="flex flex-col gap-0.5 px-3 py-2.5">
						<span class="text-sm text-ink-gray-5">{{ t('attendance.detail.correction_by', { name: c.by_name ?? '–', date: `${formatDate(c.at.slice(0, 10))} ${formatClock(c.at, tz)}` }) }}</span>
						<span class="text-base text-ink-gray-8">{{ c.reason || '–' }}</span>
					</li>
				</ul>
			</section>
		</div>
	</section>
</template>

<script lang="ts">
import type { AttendanceRecord, DailyRow, DayStatus, Plan } from './types.js';
export type PanelEntry = { row: DailyRow; date: string; record: AttendanceRecord | null; plan: Plan; status: DayStatus; previous: boolean };
</script>

<script setup lang="ts">
import { computed } from 'vue';
import { Button } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Icon, MapView, StatusBadge, dayStatus, type BadgeTone } from '#lib/components/index.js';
import { formatClock, formatDate, formatHM } from '#lib/format.js';
import { i18n, t } from '#lib/i18n/index.js';
import PhotoThumb from './PhotoThumb.vue';
import { flagList, formatMeters } from './clock.js';
import { planLabel } from './week.js';
import type { Location, RecordDetail } from './types.js';

const props = withDefaults(defineProps<{ entry: PanelEntry; tz: string; today: string; locations: Location[]; inline?: boolean }>(), { inline: false });
const emit = defineEmits<{ correct: []; alfa: [unmark: boolean]; close: [] }>();

const id = computed(() => props.entry.record?.id ?? null);
const { data } = useGet<RecordDetail>(() => (id.value ? `/attendance/records/${id.value}` : null));
// useGet keeps the last answer while the next one loads: only use it for this record.
const detail = computed(() => (data.value && data.value.record.id === id.value ? data.value : null));

const rec = computed(() => detail.value?.record ?? props.entry.record);
const loc = computed(() => detail.value?.location ?? props.locations.find((l) => l.id === props.entry.row.location_id) ?? null);
const photo = (r: { has_photo: boolean; employee_id: number }) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);

const status = computed((): { tone: BadgeTone; label: string } => {
	const e = props.entry;
	if (e.previous) return { tone: 'blue', label: t('attendance.not_out_yet') };
	if (e.status === 'late' && rec.value) return { tone: 'amber', label: t('attendance.detail.late_n', { n: rec.value.late_minutes }) };
	const s = dayStatus(e.status);
	return { tone: s.tone, label: t(s.key) };
});
const flags = computed(() => [...new Set([...flagList(rec.value?.in_flags), ...flagList(rec.value?.out_flags)])]);
const outside = computed(() => flagList(rec.value?.in_flags).includes('outside'));
const canMark = computed(
	() => !rec.value?.in_at && !rec.value?.unexcused && props.entry.date <= props.today && (props.entry.status === 'absent' || props.entry.status === 'not_yet')
);

const photos = computed(() => {
	const r = rec.value;
	if (!r?.in_at) return [];
	const list = [{ kind: 'in', has: r.has_in_photo, caption: t('attendance.detail.selfie_in', { time: formatClock(r.in_at, props.tz) }) }];
	if (r.out_at) list.push({ kind: 'out', has: r.has_out_photo, caption: t('attendance.detail.selfie_out', { time: formatClock(r.out_at, props.tz) }) });
	return list;
});

const map = computed(() => {
	const r = rec.value;
	const l = loc.value;
	if (!r || !l || l.lat === null || l.lng === null || r.in_lat === null || r.in_lng === null) return null;
	const pins: { lat: number; lng: number; tone: 'red' | 'green' | 'blue' }[] = [{ lat: r.in_lat, lng: r.in_lng, tone: outside.value ? 'red' : 'green' }];
	if (r.out_lat !== null && r.out_lng !== null) pins.push({ lat: r.out_lat, lng: r.out_lng, tone: 'blue' });
	return { lat: l.lat, lng: l.lng, radius: l.radius_m, name: l.name, pins };
});

const timeText = (at: string | null, sched: number | null | undefined) =>
	!at
		? '–'
		: sched !== null && sched !== undefined
			? t('attendance.detail.time_sched', { time: formatClock(at, props.tz), sched: formatHM(sched) })
			: t('attendance.detail.time_value', { time: formatClock(at, props.tz) });
const placeText = (lat: number | null, dist: number | null, fl: string) => {
	if (lat === null || flagList(fl).includes('no_location')) return t('attendance.place.none');
	if (!loc.value || dist === null) return '–';
	return t('attendance.detail.place_value', { distance: formatMeters(dist, i18n.locale), place: loc.value.name, radius: `${loc.value.radius_m} m` });
};
const kv = computed(() => {
	const r = rec.value;
	if (!r) return [];
	const rows = [
		{ label: t('attendance.detail.in_time'), value: timeText(r.in_at, r.sched_start_min) },
		{ label: t('attendance.detail.place'), value: placeText(r.in_lat, r.in_distance_m, r.in_flags) },
		{ label: t('attendance.detail.accuracy'), value: r.in_accuracy_m !== null ? formatMeters(r.in_accuracy_m, i18n.locale) : '–' },
		{ label: t('attendance.detail.out_time'), value: timeText(r.out_at, r.sched_end_min) }
	];
	if (r.out_at) rows.push({ label: t('attendance.detail.place_out'), value: placeText(r.out_lat, r.out_distance_m, r.out_flags) });
	if (r.in_note) rows.push({ label: t('attendance.detail.note_in'), value: r.in_note });
	if (r.out_note) rows.push({ label: t('attendance.detail.note_out'), value: r.out_note });
	return rows;
});
</script>
