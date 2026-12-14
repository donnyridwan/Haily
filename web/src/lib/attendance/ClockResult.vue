<!-- 09.09 clock-in recorded, or 09.10 recorded with a flag (off-site, no location, low accuracy). -->
<template>
	<div class="flex min-h-full flex-col gap-3.5 px-4 pb-4 pt-12 text-center">
		<span class="grid size-14 place-items-center self-center rounded-full" :class="flagged ? 'bg-surface-amber-2 text-ink-amber-7' : 'bg-surface-gray-9 text-ink-gray-1'" aria-hidden="true">
			<Icon :name="flagged ? 'triangle' : 'check'" :size="26" />
		</span>
		<h2 class="text-3xl font-medium text-ink-gray-9">{{ title }}</h2>
		<p class="text-p-base text-ink-gray-5">{{ subtitle }}</p>

		<div class="flex items-center gap-3 rounded-6 border border-outline-gray-2 bg-surface-base p-3 text-left">
			<img v-if="photoUrl" class="size-[52px] flex-none rounded-4 object-cover" :src="photoUrl" :alt="t('clock.result.photo_alt')" />
			<span v-else class="grid size-[52px] flex-none place-items-center rounded-4 bg-surface-gray-2 text-ink-gray-5"><Icon name="cameraOff" :size="18" /></span>
			<span class="flex min-w-0 flex-1 flex-col gap-0.5">
				<span class="font-mono text-3xl tabular-nums text-ink-gray-9">{{ formatClock(at, tz) }}</span>
				<span class="text-p-sm text-ink-gray-5">{{ t('clock.result.date_line', { date: formatDate(at ? isoDate(new Date(at), tz) : today.work_date, { weekday: true }) }) }}</span>
			</span>
			<StatusBadge :tone="badge.tone" :label="t(badge.key)" />
		</div>

		<MapView
			v-if="outside && lat !== null && lng !== null && place.lat !== null && place.lng !== null"
			:lat="place.lat"
			:lng="place.lng"
			:radius="place.radius_m"
			:height="150"
			:zoom="(result.distance_m ?? 0) > 250 ? 15 : 16"
			:pins="[{ lat, lng, tone: 'red' }]"
		/>

		<dl class="divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2 bg-surface-base text-left text-base">
			<div v-for="row in rows" :key="row.label" class="flex min-h-[42px] items-center justify-between gap-3 px-3.5">
				<dt class="text-ink-gray-5">{{ row.label }}</dt>
				<dd class="text-right text-ink-gray-8">{{ row.value }}</dd>
			</div>
		</dl>

		<template v-if="flagged">
			<div v-if="savedNote" class="flex flex-col gap-2 rounded-6 border border-outline-gray-2 bg-surface-base p-3 text-left">
				<span class="text-p-sm text-ink-gray-5">{{ t('clock.note.label') }}</span>
				<span class="text-base text-ink-gray-8">{{ savedNote }}</span>
			</div>
			<form v-else class="flex flex-col gap-2 rounded-6 border border-outline-gray-2 bg-surface-base p-3 text-left" @submit.prevent="saveNote">
				<Textarea v-model="note" :label="t('clock.note.label')" :placeholder="t('clock.note.placeholder')" :maxlength="300" :rows="3" :error="error" />
				<Button type="submit" variant="subtle" :loading="busy" :disabled="!note.trim()" :label="t('clock.note.send')" />
			</form>
		</template>

		<span class="flex-1"></span>
		<Button :variant="flagged ? 'solid' : 'subtle'" size="lg" class="w-full" route="/me" :label="t('clock.result.back_home')" />
	</div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Button, Textarea } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { Icon, MapView, StatusBadge, toast, type BadgeTone } from '#lib/components/index.js';
import { formatClock, formatDate, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { formatMeters } from './clock.js';
import type { AttendanceRecord, ClockResult, Today } from './types.js';
import { hours } from './week.js';

const props = defineProps<{ result: ClockResult; today: Today; action: 'in' | 'out'; photoUrl: string | null; name: string }>();

const saved = ref<AttendanceRecord | null>(null);
const rec = computed(() => saved.value ?? props.result.record);
const savedNote = computed(() => (props.action === 'in' ? rec.value.in_note : rec.value.out_note));
const note = ref('');
const busy = ref(false);
const error = ref('');

// A flagged clock-in can carry the employee's explanation for the admin (04.2).
async function saveNote() {
	if (!note.value.trim()) return;
	busy.value = true;
	error.value = '';
	try {
		saved.value = await post<AttendanceRecord>('/me/clock/note', { record_id: rec.value.id, action: props.action, note: note.value.trim() });
		toast.show(t('clock.note.saved'));
	} catch (err) {
		error.value = tError(err instanceof ApiError ? err.code : null);
	} finally {
		busy.value = false;
	}
}

const tz = computed(() => props.today.timezone);
const at = computed(() => (props.action === 'in' ? rec.value.in_at : rec.value.out_at));
const flags = computed(() => props.result.flags);
const outside = computed(() => flags.value.includes('outside'));
const flagged = computed(() => flags.value.length > 0);
const place = computed(() => props.today.location);
const distance = computed(() => (props.result.distance_m === null ? null : formatMeters(props.result.distance_m, i18n.locale)));
const lat = computed(() => (props.action === 'in' ? rec.value.in_lat : rec.value.out_lat));
const lng = computed(() => (props.action === 'in' ? rec.value.in_lng : rec.value.out_lng));

const title = computed(() => {
	const inn = props.action === 'in';
	if (!flagged.value) return t(inn ? 'clock.result.in' : 'clock.result.out');
	if (inn) return t(outside.value ? 'clock.result.outside_title' : 'clock.result.flag_title');
	return t(outside.value ? 'clock.result.out_outside_title' : 'clock.result.out_flag_title');
});
const subtitle = computed(() => {
	const r = rec.value;
	const name = props.name;
	if (outside.value && distance.value) return t('clock.result.outside_text', { distance: distance.value, place: place.value.name });
	if (flagged.value) return t('clock.result.flag_text', { flags: flags.value.map((f) => t(`flag.${f}`)).join(', ') });
	if (props.action === 'in') return r.late_minutes > 0 ? t('clock.result.late', { n: r.late_minutes, name }) : t('clock.result.on_time', { name });
	return r.early_minutes > 0 ? t('clock.result.early', { n: r.early_minutes, name }) : t('clock.result.out_text', { name });
});
const badge = computed<{ tone: BadgeTone; key: string }>(() => {
	if (props.action === 'in') return rec.value.late_minutes > 0 ? { tone: 'amber', key: 'status.late' } : { tone: 'green', key: 'status.present' };
	return rec.value.early_minutes > 0 ? { tone: 'amber', key: 'status.early_leave' } : { tone: 'green', key: 'me_home.done' };
});
const shift = computed(() => {
	const plan = props.today.plan;
	if (plan.kind === 'shift') return `${plan.shift_name ?? ''} ${hours(plan.schedule, i18n.locale)}`;
	if (plan.kind === 'default') return `${t('me_home.work_hours')} ${hours(plan.schedule, i18n.locale)}`;
	return t('me_home.day_off');
});
const rows = computed(() => [
	{ label: t('clock.result.location'), value: place.value.name },
	...(distance.value ? [{ label: t('clock.result.distance'), value: t(outside.value ? 'clock.result.outside' : 'clock.result.inside', { distance: distance.value }) }] : []),
	{ label: t('clock.result.shift'), value: shift.value },
	{
		label: t('clock.result.photo'),
		value: t((props.action === 'in' ? rec.value.has_in_photo : rec.value.has_out_photo) ? 'clock.result.photo_saved' : 'clock.result.photo_none')
	}
]);
</script>
