<!-- 04.6 Weekly shift schedule grid. Click a cell to pick a shift; every change saves at once. -->
<template>
	<PageHeader :title="t('attendance.title')">
		<Button :disabled="!data" :label="t('attendance.copy_week')" @click="copyOpen = true">
			<template #[iconSlot]><Icon name="repeat" :size="14" /></template>
		</Button>
		<Button :label="t('attendance.manage_shifts')" @click="shiftsOpen = true">
			<template #[iconSlot]><Icon name="settings" :size="14" /></template>
		</Button>
	</PageHeader>
	<ListPage>
		<template #toolbar>
			<ViewSwitch current="schedule" />
			<StepNav
				:label="start ? formatRange(start, addDays(start, 6)) : '…'"
				:prev-label="t('attendance.nav.prev_week')"
				:next-label="t('attendance.nav.next_week')"
				pick="date"
				:value="start"
				@prev="start && emit('nav', addDays(start, -7))"
				@next="start && emit('nav', addDays(start, 7))"
				@pick="(d) => emit('nav', d)"
			/>
		</template>
		<template #filters>
			<LocationChip :locations="locations" :value="location" @change="(v) => emit('location', v)" />
		</template>

		<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="load" /></div>
		<p v-else-if="!data" class="p-4 text-p-sm text-ink-gray-5 md:p-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.rows.length" icon="users" :title="t('attendance.schedule.empty')" />
		<template v-else>
			<div v-if="!shifts.length" class="px-4 pt-4 md:px-5"><Alert theme="blue" :description="t('attendance.schedule.no_shifts')" /></div>
			<div class="overflow-x-auto">
				<table class="w-full min-w-[900px] table-fixed border-collapse">
					<thead>
						<tr class="h-10 border-b border-outline-gray-1 text-sm text-ink-gray-5">
							<th class="w-[150px] pl-4 pr-1 text-left font-normal md:w-[214px] md:pl-5">{{ t('attendance.schedule.employees') }}</th>
							<th v-for="d in data.dates" :key="d" class="px-1 font-normal">
								<span :class="['block h-[26px] rounded leading-[26px]', d === todayIso && 'bg-surface-gray-2 font-medium text-ink-gray-8']">{{ t(`weekday_short.${weekday(d)}`) }} {{ Number(d.slice(8, 10)) }}</span>
							</th>
							<th class="w-4 p-0 md:w-5" aria-hidden="true"></th>
						</tr>
					</thead>
					<tbody>
						<tr v-for="row in data.rows" :key="row.employee_id" class="h-[58px] border-b border-outline-gray-1">
							<td class="pl-4 pr-1 md:pl-5">
								<span class="flex items-center gap-2">
									<Avatar :name="row.name" :src="row.has_photo ? `/api/v1/employees/${row.employee_id}/photo` : null" />
									<span class="truncate text-base text-ink-gray-8">{{ row.name }}</span>
								</span>
							</td>
							<td v-for="(plan, i) in row.days" :key="data.dates[i]" class="px-1">
								<button
									type="button"
									:class="[
										'flex h-[42px] w-full flex-col items-start justify-center overflow-hidden rounded-md px-2 py-1 text-left hover:ring-2 hover:ring-inset hover:ring-outline-gray-5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-outline-gray-5',
										swatch(plan, ids)
									]"
									:aria-label="t('attendance.schedule.cell', { name: row.name, date: formatDate(data.dates[i], { weekday: true }), value: `${planLabel(plan)} ${hours(plan.schedule, i18n.locale)}` })"
									@click="openPick(row, i)"
								>
									<span :class="['block max-w-full truncate text-sm leading-[18px]', plan.kind === 'shift' || plan.kind === 'holiday' ? 'font-medium text-ink-gray-8' : 'text-ink-gray-5']">{{ planLabel(plan) }}</span>
									<span v-if="plan.kind !== 'off' && plan.schedule" class="block font-mono text-2xs leading-[14px] text-ink-gray-7">{{ hours(plan.schedule, i18n.locale) }}</span>
								</button>
							</td>
							<td class="p-0" aria-hidden="true"></td>
						</tr>
					</tbody>
				</table>
			</div>
		</template>

		<template v-if="data" #footer>
			<div class="flex flex-wrap items-center gap-x-3.5 gap-y-1.5">
				<span v-if="saving" class="flex-1">{{ t('attendance.schedule.saving') }}</span>
				<span v-else class="flex min-w-0 flex-1 items-center gap-1.5">
					<Icon name="circleCheck" :size="14" class="flex-none text-ink-green-6" />{{ t(viewport.phone ? 'ui2_attendance.autosave_short' : 'attendance.schedule.autosave') }}
				</span>
				<span class="flex flex-wrap items-center gap-x-3.5 gap-y-1">
					<span v-for="s in shifts" :key="s.id" class="inline-flex items-center gap-1.5 text-ink-gray-7">
						<span :class="['size-2.5 flex-none rounded-sm border border-outline-gray-2', swatch({ kind: 'shift', shift_id: s.id }, ids)]"></span>{{ s.name }} {{ legendHours(s) }}
					</span>
					<span class="inline-flex items-center gap-1.5 text-ink-gray-7">
						<span class="size-2.5 flex-none rounded-sm border border-outline-gray-2 bg-surface-gray-2"></span>{{ t('attendance.schedule.off') }}
					</span>
				</span>
			</div>
		</template>
	</ListPage>

	<Modal v-model:open="pickOpen" size="sm" :title="pick && data ? t('attendance.schedule.pick', { name: pick.row.name, date: formatDate(data.dates[pick.index], { weekday: true }) }) : ''">
		<div v-if="pick" class="flex flex-col gap-1.5" role="listbox" :aria-label="t('attendance.filter.shift')">
			<button
				v-for="o in pickOptions"
				:key="String(o.value)"
				type="button"
				role="option"
				:aria-selected="o.selected"
				:class="['flex min-h-11 items-center gap-2.5 rounded-lg border bg-surface-base px-3 text-left hover:bg-surface-gray-1', o.selected ? 'border-outline-gray-5' : 'border-outline-gray-2']"
				@click="choose(o.value)"
			>
				<span :class="['size-3 flex-none rounded-sm border border-outline-gray-2', o.swatch]"></span>
				<span class="flex-1 text-base-medium text-ink-gray-8">{{ o.label }}</span>
				<span v-if="o.hours" class="font-mono text-xs text-ink-gray-7">{{ o.hours }}</span>
			</button>
		</div>
	</Modal>

	<Modal v-model:open="copyOpen" size="md" :title="t('attendance.schedule.copy_title')">
		<p class="text-p-base text-ink-gray-7">{{ t('attendance.schedule.copy_text', { range: start ? formatRange(start, addDays(start, 6)) : '' }) }}</p>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="copyOpen = false" />
				<Button variant="solid" :loading="busy" :label="t('attendance.schedule.copy_confirm')" @click="copyWeek">
					<template #prefix><Icon name="repeat" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>

	<ShiftsDialog v-model:open="shiftsOpen" :shifts="shifts" @change="load" />
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Alert, Button } from 'frappe-ui';
import { ApiError, get, post, put, qs } from '#lib/api/client.js';
import { Avatar, Empty, Icon, Modal, toast } from '#lib/components/index.js';
import { addDays, formatDate, formatRange, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { ListPage } from '#lib/layout/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';
import LocationChip from './LocationChip.vue';
import ShiftsDialog from './ShiftsDialog.vue';
import StepNav from './StepNav.vue';
import ViewSwitch from './ViewSwitch.vue';
import { hours, planLabel, swatch, weekday } from './week.js';
import type { Location, Shift, Week, WeekRow } from './types.js';

const props = defineProps<{ week: string | null; location: string; locations: Location[]; tz: string }>();
const emit = defineEmits<{ nav: [start: string]; location: [value: string] }>();

const data = ref<Week | null>(null);
const shifts = ref<Shift[]>([]);
const error = ref<string | null>(null);
const saving = ref(0);
const pick = ref<{ row: WeekRow; index: number } | null>(null);
const pickOpen = ref(false);
const copyOpen = ref(false);
const shiftsOpen = ref(false);
const busy = ref(false);
// Phone header: icon-only buttons (the label becomes the aria-label).
const iconSlot = computed(() => (viewport.phone ? 'icon' : 'prefix'));

async function load() {
	error.value = null;
	try {
		const [w, s] = await Promise.all([get<Week>(`/schedule${qs({ start: props.week, location_id: props.location })}`), get<Shift[]>('/shifts')]);
		data.value = w;
		shifts.value = s;
	} catch (e) {
		error.value = e instanceof ApiError ? e.code : 'unknown';
	}
}
watch(
	() => [props.week, props.location],
	() => {
		data.value = null;
		load();
	},
	{ immediate: true }
);

const start = computed(() => data.value?.start ?? props.week ?? '');
const todayIso = computed(() => isoDate(new Date(), props.tz));
const ids = computed(() => shifts.value.map((s) => s.id));

/** Legend shows whole hours short, as in Figma ("Pagi 08–17"). */
const pad = (m: number) => String(Math.floor(m / 60) % 24).padStart(2, '0');
const legendHours = (s: Shift) => (s.start_min % 60 === 0 && s.end_min % 60 === 0 ? `${pad(s.start_min)}–${pad(s.end_min)}` : hours(s, i18n.locale));

const pickOptions = computed(() => {
	if (!pick.value) return [];
	const cur = pick.value.row.days[pick.value.index];
	return [
		...shifts.value.map((s) => ({
			value: s.id as 'default' | 'off' | number,
			label: s.name,
			hours: hours(s, i18n.locale),
			swatch: swatch({ kind: 'shift', shift_id: s.id }, ids.value),
			selected: cur.kind === 'shift' && cur.shift_id === s.id
		})),
		{ value: 'off' as const, label: t('attendance.schedule.off'), hours: '', swatch: 'bg-surface-gray-2', selected: cur.kind === 'off' },
		{ value: 'default' as const, label: t('attendance.schedule.default_option'), hours: '', swatch: 'bg-surface-gray-1', selected: cur.kind === 'default' }
	];
});

function openPick(row: WeekRow, index: number) {
	pick.value = { row, index };
	pickOpen.value = true;
}

async function choose(value: 'default' | 'off' | number) {
	if (!pick.value || !data.value) return;
	const { row, index } = pick.value;
	const date = data.value.dates[index];
	pickOpen.value = false;
	const s = typeof value === 'number' ? shifts.value.find((x) => x.id === value) : null;
	// Show the choice at once; the reload below brings the exact hours.
	row.days[index] = s
		? { kind: 'shift', shift_id: s.id, shift_name: s.name, schedule: { start_min: s.start_min, end_min: s.end_min } }
		: { kind: value === 'off' ? 'off' : 'default', shift_id: null, shift_name: null, schedule: null };
	saving.value++;
	try {
		await put('/schedule', { cells: [{ employee_id: row.employee_id, work_date: date, value }] });
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : 'unknown'), 'error');
	} finally {
		saving.value--;
		if (!saving.value) load();
	}
}

async function copyWeek() {
	busy.value = true;
	try {
		const r = await post<{ copied: number }>('/schedule/copy', { start: start.value });
		toast.show(t('attendance.schedule.copied', { n: r.copied }), 'ok');
		copyOpen.value = false;
		load();
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : 'unknown'), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
